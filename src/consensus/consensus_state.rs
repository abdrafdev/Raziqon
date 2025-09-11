use crate::blockchain::block::Block;
use crate::blockchain::chain::Blockchain;
use crate::consensus::pos::{ConsensusType, LeaderElection};
use crate::consensus::fork_resolver::{ForkResolver, ForkResolutionStrategy};
use crate::consensus::block_validator::AdvancedBlockValidator;
use anyhow::Result;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[allow(dead_code)]

/// Consensus state management for coordinating all consensus mechanisms
#[derive(Clone)]
#[derive(Debug)]
pub struct ConsensusState {
    pub consensus_type: ConsensusType,
    pub leader_election: LeaderElection,
    pub fork_resolver: ForkResolver,
    pub block_validator: AdvancedBlockValidator,
    pub current_leader: Option<String>,
    pub last_leader_change: u64,
    pub block_times: Vec<u64>, // Track block times for difficulty adjustment
    pub consensus_metrics: ConsensusMetrics,
    pub pending_blocks: HashMap<String, Block>, // block_hash -> block
    pub finalized_blocks: HashMap<u32, String>, // height -> block_hash
}

#[derive(Debug, Clone)]
pub struct ConsensusMetrics {
    pub total_blocks: u64,
    pub average_block_time: f64,
    pub fork_count: u64,
    pub finality_rate: f64,
    pub validator_rotation_count: u64,
    pub consensus_agreement_rate: f64,
}

impl ConsensusState {
    pub fn new(consensus_type: ConsensusType) -> Self {
        Self {
            consensus_type: consensus_type.clone(),
            leader_election: LeaderElection::new(consensus_type.clone()),
            fork_resolver: ForkResolver::new(match consensus_type {
                ConsensusType::ProofOfWork => ForkResolutionStrategy::LongestChain,
                ConsensusType::ProofOfStake => ForkResolutionStrategy::HeaviestChain,
                ConsensusType::ProofOfAuthority => ForkResolutionStrategy::Finality,
                ConsensusType::Hybrid => ForkResolutionStrategy::HeaviestChain,
            }),
            block_validator: AdvancedBlockValidator::new(),
            current_leader: None,
            last_leader_change: 0,
            block_times: Vec::new(),
            consensus_metrics: ConsensusMetrics::new(),
            pending_blocks: HashMap::new(),
            finalized_blocks: HashMap::new(),
        }
    }

    /// Process a new block through the consensus mechanism
    pub fn process_block(&mut self, block: &Block, blockchain: &Blockchain) -> Result<ConsensusResult> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // 1. Validate the block
        let previous_block = if block.index > 0 {
            blockchain.blocks.get((block.index - 1) as usize)
        } else {
            None
        };

        if let Err(e) = self.block_validator.validate_block(block, previous_block) {
            return Ok(ConsensusResult::Rejected(format!("Block validation failed: {}", e)));
        }

        // 2. Check leader eligibility
        if !self.is_leader_eligible(&block, blockchain) {
            return Ok(ConsensusResult::Rejected("Block creator not eligible".to_string()));
        }

        // 3. Update consensus state
        self.update_consensus_state(block, current_time)?;

        // 4. Check for finality
        let is_final = self.check_finality(block.index, blockchain.blocks.len() as u32);

        if is_final {
            self.finalized_blocks.insert(block.index, block.hash.clone());
            Ok(ConsensusResult::AcceptedAndFinalized)
        } else {
            Ok(ConsensusResult::Accepted)
        }
    }

    /// Resolve forks using the configured strategy
    pub fn resolve_forks(&mut self, current_chain: &mut Blockchain, candidate_chains: &[Blockchain]) -> Result<()> {
        self.fork_resolver.resolve_fork(current_chain, candidate_chains)?;
        self.consensus_metrics.fork_count += 1;
        Ok(())
    }

    /// Select the next leader/validator
    pub fn select_next_leader(&mut self, blockchain: &Blockchain) -> Result<String> {
        let current_block = blockchain.blocks.last();
        let leader = self.leader_election.select_leader(&blockchain.ledger, current_block)?;
        
        if self.current_leader != Some(leader.clone()) {
            self.current_leader = Some(leader.clone());
            self.last_leader_change = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            self.consensus_metrics.validator_rotation_count += 1;
        }

        Ok(leader)
    }

    /// Check if a block creator is eligible to create a block
    fn is_leader_eligible(&self, block: &Block, blockchain: &Blockchain) -> bool {
        // For now, we'll check if the miner address is eligible
        // In a real implementation, this would check the block's signature/validator
        let miner_address = self.extract_miner_from_block(block);
        self.leader_election.is_eligible(&miner_address, &blockchain.ledger)
    }

    /// Extract miner/validator address from block
    fn extract_miner_from_block(&self, block: &Block) -> String {
        // Look for mining reward transaction
        for tx in &block.transactions {
            if tx.from == "system" {
                return tx.to.clone();
            }
        }
        "unknown".to_string()
    }

    /// Update consensus state after processing a block
    fn update_consensus_state(&mut self, _block: &Block, current_time: u64) -> Result<()> {
        // Update block times for difficulty adjustment
        if !self.block_times.is_empty() {
            let _time_diff = current_time - self.block_times.last().unwrap();
            self.block_times.push(current_time);
            
            // Keep only last 100 block times for efficiency
            if self.block_times.len() > 100 {
                self.block_times.remove(0);
            }
        } else {
            self.block_times.push(current_time);
        }

        // Update metrics
        self.consensus_metrics.total_blocks += 1;
        self.update_average_block_time();

        Ok(())
    }

    /// Check if a block is final (irreversible)
    fn check_finality(&self, block_height: u32, current_height: u32) -> bool {
        self.fork_resolver.is_final(block_height, current_height)
    }

    /// Update average block time metric
    fn update_average_block_time(&mut self) {
        if self.block_times.len() < 2 {
            return;
        }

        let mut total_time = 0u64;
        for i in 1..self.block_times.len() {
            total_time += self.block_times[i] - self.block_times[i - 1];
        }

        self.consensus_metrics.average_block_time = 
            total_time as f64 / (self.block_times.len() - 1) as f64;
    }

    /// Get consensus statistics
    pub fn get_metrics(&self) -> &ConsensusMetrics {
        &self.consensus_metrics
    }

    /// Get finalized blocks
    pub fn get_finalized_blocks(&self) -> &HashMap<u32, String> {
        &self.finalized_blocks
    }

    /// Check if a block is finalized
    pub fn is_block_finalized(&self, block_height: u32) -> bool {
        self.finalized_blocks.contains_key(&block_height)
    }

    /// Get the current leader
    pub fn get_current_leader(&self) -> Option<&String> {
        self.current_leader.as_ref()
    }

    /// Get consensus configuration
    pub fn get_consensus_config(&self) -> ConsensusConfig {
        ConsensusConfig {
            consensus_type: self.consensus_type.clone(),
            min_confirmations: self.fork_resolver.min_confirmations,
            max_fork_depth: self.fork_resolver.max_fork_depth,
            min_stake: self.leader_election.min_stake,
            cooldown_period: self.leader_election.cooldown_period,
        }
    }

    /// Update consensus configuration
    pub fn update_config(&mut self, config: ConsensusConfig) {
        self.consensus_type = config.consensus_type.clone();
        self.leader_election.consensus_type = config.consensus_type;
        self.fork_resolver.min_confirmations = config.min_confirmations;
        self.fork_resolver.max_fork_depth = config.max_fork_depth;
        self.leader_election.min_stake = config.min_stake;
        self.leader_election.cooldown_period = config.cooldown_period;
    }
}

#[derive(Debug, Clone)]
pub struct ConsensusConfig {
    pub consensus_type: ConsensusType,
    pub min_confirmations: u32,
    pub max_fork_depth: u32,
    pub min_stake: u64,
    pub cooldown_period: u64,
}

#[derive(Debug, PartialEq)]
pub enum ConsensusResult {
    Accepted,
    AcceptedAndFinalized,
    Rejected(String),
}

impl ConsensusMetrics {
    fn new() -> Self {
        Self {
            total_blocks: 0,
            average_block_time: 0.0,
            fork_count: 0,
            finality_rate: 0.0,
            validator_rotation_count: 0,
            consensus_agreement_rate: 0.0,
        }
    }

    /// Calculate finality rate (percentage of blocks that are finalized)
    pub fn calculate_finality_rate(&mut self, total_blocks: u64, finalized_blocks: u64) {
        if total_blocks > 0 {
            self.finality_rate = (finalized_blocks as f64 / total_blocks as f64) * 100.0;
        }
    }

    /// Calculate consensus agreement rate
    pub fn calculate_agreement_rate(&mut self, total_proposals: u64, accepted_proposals: u64) {
        if total_proposals > 0 {
            self.consensus_agreement_rate = (accepted_proposals as f64 / total_proposals as f64) * 100.0;
        }
    }
}

impl Default for ConsensusState {
    fn default() -> Self {
        Self::new(ConsensusType::ProofOfStake)
    }
}
