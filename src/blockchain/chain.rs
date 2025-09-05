use crate::blockchain::block::Block;
use crate::blockchain::ledger::Ledger;
use crate::consensus::pow::mine_block;
use crate::config::{GENESIS_REWARD, GENESIS_COINBASE};
use crate::crypto::transaction::Transaction;

#[derive(Clone)]
pub struct Blockchain {
    pub blocks: Vec<Block>,
    pub ledger: Ledger,
    pub transaction_pool: Vec<Transaction>,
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
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction) {
        // Allow system/genesis transactions or verified signed transactions
        if tx.from == "system" || tx.from == "genesis" || tx.verify() {
            self.transaction_pool.push(tx);
        }
    }

    pub fn mine_pending_transactions(&mut self, miner_address: String) {
        let mut transactions = self.transaction_pool.clone();
        let reward_tx = Transaction::new("system".to_string(), miner_address, crate::config::BLOCK_REWARD, None);
        transactions.insert(0, reward_tx.clone());

        let previous_hash = self.blocks.last().unwrap().hash.clone();
        let mut new_block = Block::new(self.blocks.len() as u32, previous_hash, transactions.clone());

        // Mine with PoW
        mine_block(&mut new_block, crate::config::DIFFICULTY);

        if self.validate_block(&new_block) {
            self.blocks.push(new_block.clone());
            self.ledger.update_from_transactions(&transactions);
            self.transaction_pool.clear();
            println!("Block mined: {}", new_block.hash);
        }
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

    // Optional: Fork resolution (longest chain)
    pub fn resolve_fork(&mut self, other_chain: &Blockchain) {
        if other_chain.blocks.len() > self.blocks.len() {
            self.blocks = other_chain.blocks.clone();
            self.ledger = other_chain.ledger.clone();  // Recompute ledger if needed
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
}