use crate::blockchain::block::Block;
use crate::crypto::transaction::Transaction;
use anyhow::{Result, anyhow};
use std::time::{SystemTime, UNIX_EPOCH};

/// Advanced block validation with comprehensive rules
#[derive(Clone)]
#[derive(Debug)]
pub struct AdvancedBlockValidator {
    pub max_block_size: usize,
    pub max_transactions_per_block: usize,
    pub max_timestamp_drift: u64, // seconds
    pub min_difficulty: u32,
    pub max_difficulty: u32,
}

impl AdvancedBlockValidator {
    pub fn new() -> Self {
        Self {
            max_block_size: 1_000_000, // 1MB
            max_transactions_per_block: 1000,
            max_timestamp_drift: 3600, // 1 hour
            min_difficulty: 1,
            max_difficulty: 32,
        }
    }

    /// Validate a block with comprehensive rules
    pub fn validate_block(&self, block: &Block, previous_block: Option<&Block>) -> Result<()> {
        // 1. Structural validation
        self.validate_structure(block)?;
        
        // 2. Hash validation
        self.validate_hash(block)?;
        
        // 3. Timestamp validation
        self.validate_timestamp(block, previous_block)?;
        
        // 4. Difficulty validation
        self.validate_difficulty(block)?;
        
        // 5. Transaction validation
        self.validate_transactions(block)?;
        
        // 6. Size validation
        self.validate_size(block)?;
        
        // 7. Chain continuity validation
        self.validate_chain_continuity(block, previous_block)?;

        Ok(())
    }

    fn validate_structure(&self, block: &Block) -> Result<()> {
        if block.index == 0 {
            // Genesis block special validation
            if !block.previous_hash.is_empty() {
                return Err(anyhow!("Genesis block must have empty previous hash"));
            }
        } else {
            // Regular block validation
            if block.previous_hash.is_empty() {
                return Err(anyhow!("Non-genesis block must have previous hash"));
            }
        }

        if block.transactions.is_empty() {
            return Err(anyhow!("Block must contain at least one transaction"));
        }

        Ok(())
    }

    fn validate_hash(&self, block: &Block) -> Result<()> {
        let calculated_hash = block.calculate_hash();
        if block.hash != calculated_hash {
            return Err(anyhow!("Block hash does not match calculated hash"));
        }
        Ok(())
    }

    fn validate_timestamp(&self, block: &Block, previous_block: Option<&Block>) -> Result<()> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Check if timestamp is too far in the future
        if block.timestamp > current_time + self.max_timestamp_drift {
            return Err(anyhow!("Block timestamp is too far in the future"));
        }

        // Check if timestamp is not too far in the past (for non-genesis blocks)
        if let Some(prev_block) = previous_block {
            if block.timestamp < prev_block.timestamp {
                return Err(anyhow!("Block timestamp is before previous block"));
            }
        }

        Ok(())
    }

    fn validate_difficulty(&self, block: &Block) -> Result<()> {
        if block.difficulty < self.min_difficulty {
            return Err(anyhow!("Block difficulty too low"));
        }
        
        if block.difficulty > self.max_difficulty {
            return Err(anyhow!("Block difficulty too high"));
        }

        // Validate proof of work
        let target = "0".repeat(block.difficulty as usize);
        if !block.hash.starts_with(&target) {
            return Err(anyhow!("Block does not meet difficulty requirement"));
        }

        Ok(())
    }

    fn validate_transactions(&self, block: &Block) -> Result<()> {
        if block.transactions.len() > self.max_transactions_per_block {
            return Err(anyhow!("Too many transactions in block"));
        }

        // Validate each transaction
        for (i, tx) in block.transactions.iter().enumerate() {
            self.validate_transaction(tx, i)?;
        }

        Ok(())
    }

    fn validate_transaction(&self, tx: &Transaction, index: usize) -> Result<()> {
        if tx.amount == 0 {
            return Err(anyhow!("Transaction {} has zero amount", index));
        }

        if tx.from.is_empty() || tx.to.is_empty() {
            return Err(anyhow!("Transaction {} has empty addresses", index));
        }

        // For non-system transactions, validate signature
        if tx.from != "system" && tx.from != "genesis" && !tx.from.starts_with("Genesis Block") {
            if !tx.verify() {
                return Err(anyhow!("Transaction {} has invalid signature", index));
            }
        }

        Ok(())
    }

    fn validate_size(&self, block: &Block) -> Result<()> {
        // Serialize block to estimate size
        let serialized = bincode::serialize(block)
            .map_err(|e| anyhow!("Failed to serialize block: {}", e))?;
        
        if serialized.len() > self.max_block_size {
            return Err(anyhow!("Block size exceeds maximum allowed size"));
        }

        Ok(())
    }

    fn validate_chain_continuity(&self, block: &Block, previous_block: Option<&Block>) -> Result<()> {
        if let Some(prev_block) = previous_block {
            if block.index != prev_block.index + 1 {
                return Err(anyhow!("Block index is not sequential"));
            }
            
            if block.previous_hash != prev_block.hash {
                return Err(anyhow!("Block previous hash does not match previous block hash"));
            }
        } else if block.index != 0 {
            return Err(anyhow!("Non-genesis block without previous block"));
        }

        Ok(())
    }
}

impl Default for AdvancedBlockValidator {
    fn default() -> Self {
        Self::new()
    }
}
