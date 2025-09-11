use crate::blockchain::block::Block;
use crate::blockchain::ledger::Ledger;
use crate::consensus::pow::mine_block;
use crate::consensus::consensus_state::ConsensusState;
use crate::consensus::pos::ConsensusType;
use crate::consensus::fork_resolver::{ForkResolver, ForkResolutionStrategy};
use crate::consensus::block_validator::AdvancedBlockValidator;
use crate::config::{GENESIS_REWARD, GENESIS_COINBASE};
use crate::crypto::transaction::Transaction;

#[derive(Debug, Clone)]
pub struct Blockchain {
    pub blocks: Vec<Block>,
    pub ledger: Ledger,
    pub transaction_pool: Vec<Transaction>,
    pub consensus_state: ConsensusState,
    pub fork_resolver: ForkResolver,
    pub block_validator: AdvancedBlockValidator,
}

impl Blockchain {
    pub fn new() -> Self {
        let mut ledger = Ledger::new();
        // Use GENESIS_COINBASE as the genesis transaction data
        let genesis_tx = Transaction::new("genesis".to_string(), GENESIS_COINBASE.to_string(), GENESIS_REWARD, None);  // Mint initial supply
        let mut genesis_block = Block::new(0, "0".to_string(), vec![genesis_tx.clone()]);
        genesis_block.hash = genesis_block.calculate_hash();
        ledger.update_from_transactions(&[genesis_tx]);

        Blockchain {
            blocks: vec![genesis_block],
            ledger,
            transaction_pool: Vec::new(),
            consensus_state: ConsensusState::new(ConsensusType::ProofOfWork),
            fork_resolver: ForkResolver::new(ForkResolutionStrategy::LongestChain),
            block_validator: AdvancedBlockValidator::new(),
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction) {
        // Allow system/genesis transactions or verified signed transactions
        if tx.from == "system" || tx.from == "genesis" || tx.from.starts_with("Genesis Block") || tx.verify() {
            self.transaction_pool.push(tx);
        }
    }

    pub fn mine_pending_transactions(&mut self, miner_address: String) {
        // Check if miner is eligible based on consensus mechanism
        if !self.consensus_state.leader_election.is_eligible(&miner_address, &self.ledger) {
            println!("Miner {} is not eligible to create blocks", miner_address);
            return;
        }

        let mut transactions = self.transaction_pool.clone();
        let reward_tx = Transaction::new("system".to_string(), miner_address, crate::config::BLOCK_REWARD, None);
        transactions.insert(0, reward_tx.clone());

        let previous_hash = self.blocks.last().unwrap().hash.clone();
        let mut new_block = Block::new(self.blocks.len() as u32, previous_hash, transactions.clone());

        // Mine with PoW
        mine_block(&mut new_block, crate::config::DIFFICULTY);

        // Use advanced block validation
        if let Err(e) = self.block_validator.validate_block(&new_block, self.blocks.last()) {
            println!("Block validation failed: {}", e);
            return;
        }

        // Process block through consensus
        let consensus_result = self.process_block_consensus(&new_block, &transactions);
        match consensus_result {
            Ok(result) => {
                match result {
                    crate::consensus::consensus_state::ConsensusResult::Accepted => {
                        self.blocks.push(new_block.clone());
                        self.ledger.update_from_transactions(&transactions);
                        self.transaction_pool.clear();
                        println!("Block accepted: {}", new_block.hash);
                    }
                    crate::consensus::consensus_state::ConsensusResult::AcceptedAndFinalized => {
                        self.blocks.push(new_block.clone());
                        self.ledger.update_from_transactions(&transactions);
                        self.transaction_pool.clear();
                        println!("Block accepted and finalized: {}", new_block.hash);
                    }
                    crate::consensus::consensus_state::ConsensusResult::Rejected(reason) => {
                        println!("Block rejected: {}", reason);
                    }
                }
            }
            Err(e) => {
                println!("Consensus processing failed: {}", e);
            }
        }
    }

    /// Helper method to process block through consensus without borrowing issues
    fn process_block_consensus(&mut self, block: &Block, _transactions: &[Transaction]) -> Result<crate::consensus::consensus_state::ConsensusResult, anyhow::Error> {
        // Create a temporary blockchain reference for consensus processing
        let temp_blockchain = Blockchain {
            blocks: self.blocks.clone(),
            ledger: self.ledger.clone(),
            transaction_pool: self.transaction_pool.clone(),
            consensus_state: self.consensus_state.clone(),
            fork_resolver: self.fork_resolver.clone(),
            block_validator: self.block_validator.clone(),
        };
        
        self.consensus_state.process_block(block, &temp_blockchain)
    }

    pub fn validate_block(&self, block: &Block) -> bool {
        let expected_hash = block.calculate_hash();
        
        // For genesis block or if it's the current last block
        if block.index == 0 || self.blocks.last().map(|b| b.hash.clone()) == Some(block.hash.clone()) {
            return block.hash == expected_hash;
        }
        
        // For new blocks, check previous hash matches
        if block.index > 0 && block.index as usize == self.blocks.len() {
            let prev_block = &self.blocks[block.index as usize - 1];
            return block.hash == expected_hash && block.previous_hash == prev_block.hash;
        }
        
        // Default validation
        block.hash == expected_hash
    }

    // Enhanced fork resolution using consensus state
    pub fn resolve_fork(&mut self, candidate_chains: &[Self]) {
        // Create a temporary blockchain for fork resolution
        let mut temp_blockchain = Blockchain {
            blocks: self.blocks.clone(),
            ledger: self.ledger.clone(),
            transaction_pool: self.transaction_pool.clone(),
            consensus_state: self.consensus_state.clone(),
            fork_resolver: self.fork_resolver.clone(),
            block_validator: self.block_validator.clone(),
        };
        
        if let Err(e) = self.consensus_state.resolve_forks(&mut temp_blockchain, candidate_chains) {
            println!("Fork resolution failed: {}", e);
        } else {
            // Update self with the resolved state
            self.blocks = temp_blockchain.blocks;
            self.ledger = temp_blockchain.ledger;
            self.transaction_pool = temp_blockchain.transaction_pool;
        }
    }

    pub fn print_chain(&self) {
        for block in &self.blocks {
            println!("Block {}: Hash {}", block.index, block.hash);
            for tx in &block.transactions {
                println!("  Tx: {} -> {}: {} {}", tx.from, tx.to, tx.amount, crate::config::TOKEN_SYMBOL);
            }
        }
    }

    pub fn is_final(block_height: u32, current_height: u32, confirmations: u32) -> bool {
        current_height >= block_height + confirmations
    }

    pub fn total_work(&self) -> u64 {
        // Example: total work = sum of difficulty for all blocks
        self.blocks.iter().map(|b| b.difficulty as u64).sum()
    }

    pub fn is_valid(&self) -> bool {
        // Example: check all blocks are valid
        for i in 1..self.blocks.len() {
            let prev = &self.blocks[i - 1];
            let curr = &self.blocks[i];
            if curr.previous_hash != prev.hash || curr.hash != curr.calculate_hash() {
                return false;
            }
        }
        true
    }
}