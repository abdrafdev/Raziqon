use chrono::Utc;
use serde::{Deserialize, Serialize};
use crate::utils::hashing::hash;
use crate::crypto::transaction::Transaction;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Block {
    pub index: u32,
    pub timestamp: i64,
    pub previous_hash: String,
    pub nonce: u64,
    pub transactions: Vec<Transaction>,
    pub hash: String,
}

impl Block {
    pub fn new(index: u32, previous_hash: String, transactions: Vec<Transaction>) -> Self {
        let mut block = Block {
            index,
            timestamp: Utc::now().timestamp(),
            previous_hash,
            nonce: 0,
            transactions,
            hash: String::new(),
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let data = format!("{}{}{}{}{:?}", self.index, self.timestamp, self.previous_hash, self.nonce, self.transactions);
        hash(&data)
    }
}


