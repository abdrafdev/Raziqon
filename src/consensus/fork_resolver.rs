use crate::blockchain::chain::Blockchain;
use anyhow::{Result, anyhow};

#[allow(dead_code)]

/// Advanced fork resolution with multiple consensus strategies
#[derive(Clone)]
#[derive(Debug)]
pub struct ForkResolver {
    pub strategy: ForkResolutionStrategy,
    pub min_confirmations: u32,
    pub max_fork_depth: u32,
}

#[derive(Debug, Clone)]
pub enum ForkResolutionStrategy {
    LongestChain,      // Bitcoin-style: longest valid chain wins
    HeaviestChain,     // Ethereum-style: chain with most work wins
    GHOST,            // Ghost protocol: consider uncle blocks
    Finality,         // Finality-based: blocks become final after N confirmations
}

impl ForkResolver {
    pub fn new(strategy: ForkResolutionStrategy) -> Self {
        Self {
            strategy,
            min_confirmations: 6, // Default 6 confirmations
            max_fork_depth: 100,  // Maximum fork depth to consider
        }
    }

    /// Resolve forks using the configured strategy
    pub fn resolve_fork(&self, current_chain: &mut Blockchain, candidate_chains: &[Blockchain]) -> Result<()> {
        if candidate_chains.is_empty() {
            return Ok(());
        }

        let best_chain = match self.strategy {
            ForkResolutionStrategy::LongestChain => {
                self.resolve_longest_chain(current_chain, candidate_chains)?
            }
            ForkResolutionStrategy::HeaviestChain => {
                self.resolve_heaviest_chain(current_chain, candidate_chains)?
            }
            ForkResolutionStrategy::GHOST => {
                self.resolve_ghost(current_chain, candidate_chains)?
            }
            ForkResolutionStrategy::Finality => {
                self.resolve_finality(current_chain, candidate_chains)?
            }
        };

        if let Some(best) = best_chain {
            self.adopt_chain(current_chain, &best)?;
        }

        Ok(())
    }

    fn resolve_longest_chain<'a>(&self, current: &Blockchain, candidates: &'a [Blockchain]) -> Result<Option<&'a Blockchain>> {
        let mut best_chain = None;
        let mut best_length = current.blocks.len();

        for chain in candidates {
            if chain.blocks.len() > best_length && chain.is_valid() {
                best_length = chain.blocks.len();
                best_chain = Some(chain);
            }
        }

        Ok(best_chain)
    }

    fn resolve_heaviest_chain<'a>(&self, current: &Blockchain, candidates: &'a [Blockchain]) -> Result<Option<&'a Blockchain>> {
        let mut best_chain = None;
        let mut best_work = current.total_work();

        for chain in candidates {
            let chain_work = chain.total_work();
            if chain_work > best_work && chain.is_valid() {
                best_work = chain_work;
                best_chain = Some(chain);
            }
        }

        Ok(best_chain)
    }

    fn resolve_ghost<'a>(&self, current: &Blockchain, candidates: &'a [Blockchain]) -> Result<Option<&'a Blockchain>> {
        // GHOST (Greedy Heaviest Observed Subtree) implementation
        // This is a simplified version - a full implementation would consider uncle blocks
        
        let mut best_chain = None;
        let mut best_score = self.calculate_ghost_score(current);

        for chain in candidates {
            if !chain.is_valid() {
                continue;
            }

            let score = self.calculate_ghost_score(chain);
            if score > best_score {
                best_score = score;
                best_chain = Some(chain);
            }
        }

        Ok(best_chain)
    }

    fn calculate_ghost_score(&self, chain: &Blockchain) -> u64 {
        // Simplified GHOST score calculation
        // In a full implementation, this would consider uncle blocks and their rewards
        let mut score = 0u64;
        
        for (i, block) in chain.blocks.iter().enumerate() {
            let weight = if i == 0 { 1 } else { 2 }; // Genesis block gets weight 1, others get weight 2
            score += block.difficulty as u64 * weight;
        }
        
        score
    }

    fn resolve_finality<'a>(&self, current: &Blockchain, candidates: &'a [Blockchain]) -> Result<Option<&'a Blockchain>> {
        // Finality-based resolution: only switch if the new chain has enough confirmations
        // and is significantly better than the current chain
        
        let current_height = current.blocks.len() as u32;
        let mut best_chain = None;
        let mut best_score = 0u64;

        for chain in candidates {
            if !chain.is_valid() {
                continue;
            }

            let chain_height = chain.blocks.len() as u32;
            
            // Only consider chains that are significantly longer
            if chain_height <= current_height + self.min_confirmations {
                continue;
            }

            // Calculate score based on work and confirmations
            let work_score = chain.total_work();
            let confirmation_bonus = (chain_height - current_height) as u64 * 1000;
            let total_score = work_score + confirmation_bonus;

            if total_score > best_score {
                best_score = total_score;
                best_chain = Some(chain);
            }
        }

        Ok(best_chain)
    }

    fn adopt_chain(&self, current: &mut Blockchain, new_chain: &Blockchain) -> Result<()> {
        // Validate the new chain before adopting
        if !new_chain.is_valid() {
            return Err(anyhow!("Cannot adopt invalid chain"));
        }

        // Check if the new chain is actually better
        if new_chain.blocks.len() <= current.blocks.len() {
            return Err(anyhow!("New chain is not longer than current chain"));
        }

        // Adopt the new chain
        current.blocks = new_chain.blocks.clone();
        current.ledger = new_chain.ledger.clone();
        current.transaction_pool = new_chain.transaction_pool.clone();

        Ok(())
    }

    /// Check if a block is final (irreversible)
    pub fn is_final(&self, block_height: u32, current_height: u32) -> bool {
        current_height >= block_height + self.min_confirmations
    }

    /// Get the confirmation count for a block
    pub fn get_confirmations(&self, block_height: u32, current_height: u32) -> u32 {
        if current_height > block_height {
            current_height - block_height
        } else {
            0
        }
    }

    /// Analyze fork statistics
    pub fn analyze_forks(&self, chains: &[Blockchain]) -> ForkAnalysis {
        let mut analysis = ForkAnalysis::new();
        
        for chain in chains {
            analysis.total_chains += 1;
            analysis.total_blocks += chain.blocks.len();
            analysis.total_work += chain.total_work();
            
            if chain.is_valid() {
                analysis.valid_chains += 1;
            }
        }

        if !chains.is_empty() {
            analysis.average_chain_length = analysis.total_blocks as f64 / analysis.total_chains as f64;
            analysis.average_work = analysis.total_work as f64 / analysis.total_chains as f64;
        }

        analysis
    }
}

#[derive(Debug)]
pub struct ForkAnalysis {
    pub total_chains: usize,
    pub valid_chains: usize,
    pub total_blocks: usize,
    pub total_work: u64,
    pub average_chain_length: f64,
    pub average_work: f64,
}

impl ForkAnalysis {
    fn new() -> Self {
        Self {
            total_chains: 0,
            valid_chains: 0,
            total_blocks: 0,
            total_work: 0,
            average_chain_length: 0.0,
            average_work: 0.0,
        }
    }
}

impl Default for ForkResolver {
    fn default() -> Self {
        Self::new(ForkResolutionStrategy::LongestChain)
    }
}
