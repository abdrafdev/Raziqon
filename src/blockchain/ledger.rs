use std::collections::HashMap;
use crate::crypto::transaction::Transaction;

#[derive(Clone)]
#[derive(Debug)]
pub struct Ledger {
    pub balances: HashMap<String, u64>,  // Address -> RZQ balance
    pub transaction_history: HashMap<String, Vec<Transaction>>,  // Address -> Tx history
}

impl Ledger {
    pub fn new() -> Self {
        Ledger {
            balances: HashMap::new(),
            transaction_history: HashMap::new(),
        }
    }

    pub fn update_from_transactions(&mut self, txs: &[Transaction]) {
        for tx in txs {
            // Handle balance updates
            if tx.from != "system" && tx.from != "genesis" && !tx.from.starts_with("Genesis Block") {
                let from_balance = self.balances.entry(tx.from.clone()).or_insert(0);
                if *from_balance >= tx.amount {
                    *from_balance -= tx.amount;
                }
            }
            *self.balances.entry(tx.to.clone()).or_insert(0) += tx.amount;

            // Record transaction history for both parties
            self.transaction_history.entry(tx.from.clone()).or_insert(Vec::new()).push(tx.clone());
            self.transaction_history.entry(tx.to.clone()).or_insert(Vec::new()).push(tx.clone());
        }
    }

    pub fn get_balance(&self, address: &str) -> u64 {
        *self.balances.get(address).unwrap_or(&0)
    }

    pub fn get_history(&self, address: &str) -> Vec<Transaction> {
        self.transaction_history.get(address).cloned().unwrap_or(Vec::new())
    }
}