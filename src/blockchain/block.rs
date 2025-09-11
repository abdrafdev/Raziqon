use chrono::Utc;
use serde::{Deserialize, Serialize};
use crate::utils::hashing::hash;
use crate::crypto::transaction::Transaction;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Block {
    pub index: u32,
    pub previous_hash: String,
    pub hash: String,
    pub transactions: Vec<Transaction>,
    pub timestamp: u64,
    pub difficulty: u32,
    pub nonce: u64, // <-- Add this line
}

impl Block {
    pub fn new(index: u32, previous_hash: String, transactions: Vec<Transaction>) -> Self {
        let mut block = Block {
            index,
            previous_hash,
            hash: String::new(),
            transactions,
            timestamp: Utc::now().timestamp() as u64,
            difficulty: 0,
            nonce: 0, // <-- Initialize nonce
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let data = format!("{}{}{}{}{:?}", self.index, self.timestamp, self.previous_hash, self.nonce, self.transactions);
        hash(&data)
    }
}


