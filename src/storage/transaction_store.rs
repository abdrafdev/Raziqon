use crate::crypto::transaction::Transaction;
use crate::storage::Database;

#[allow(dead_code)]
use anyhow::Result;
use bincode;

/// Transaction storage and retrieval operations
pub struct TransactionStore {
    db: Database,
}

impl TransactionStore {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Store a transaction in the database
    pub fn store_transaction(&self, tx: &Transaction) -> Result<()> {
        // Use transaction hash as key (we'll need to add hash to Transaction struct)
        let tx_hash = self.calculate_tx_hash(tx);
        let key = tx_hash.as_bytes();
        let value = bincode::serialize(tx)?;
        self.db.transactions.insert(key, value)?;
        Ok(())
    }

    /// Get a transaction by hash
    pub fn get_transaction(&self, tx_hash: &str) -> Result<Option<Transaction>> {
        let key = tx_hash.as_bytes();
        if let Some(data) = self.db.transactions.get(key)? {
            let tx = bincode::deserialize(&data)?;
            Ok(Some(tx))
        } else {
            Ok(None)
        }
    }

    /// Get all transactions
    pub fn get_all_transactions(&self) -> Result<Vec<Transaction>> {
        let mut transactions = Vec::new();
        
        for result in self.db.transactions.iter() {
            let (_, value) = result?;
            if let Ok(tx) = bincode::deserialize::<Transaction>(&value) {
                transactions.push(tx);
            }
        }
        
        Ok(transactions)
    }

    /// Get transactions by address (sender or receiver)
    pub fn get_transactions_by_address(&self, address: &str) -> Result<Vec<Transaction>> {
        let all_txs = self.get_all_transactions()?;
        Ok(all_txs
            .into_iter()
            .filter(|tx| tx.from == address || tx.to == address)
            .collect())
    }

    /// Get transactions by sender
    pub fn get_transactions_by_sender(&self, sender: &str) -> Result<Vec<Transaction>> {
        let all_txs = self.get_all_transactions()?;
        Ok(all_txs
            .into_iter()
            .filter(|tx| tx.from == sender)
            .collect())
    }

    /// Get transactions by receiver
    pub fn get_transactions_by_receiver(&self, receiver: &str) -> Result<Vec<Transaction>> {
        let all_txs = self.get_all_transactions()?;
        Ok(all_txs
            .into_iter()
            .filter(|tx| tx.to == receiver)
            .collect())
    }

    /// Check if a transaction exists
    pub fn has_transaction(&self, tx_hash: &str) -> Result<bool> {
        let key = tx_hash.as_bytes();
        Ok(self.db.transactions.contains_key(key)?)
    }

    /// Store multiple transactions in a batch
    pub fn store_transactions_batch(&self, transactions: &[Transaction]) -> Result<()> {
        let mut batch = sled::Batch::default();
        
        for tx in transactions {
            let tx_hash = self.calculate_tx_hash(tx);
            let key = tx_hash.as_bytes();
            let value = bincode::serialize(tx)?;
            batch.insert(key, value);
        }
        
        self.db.transactions.apply_batch(batch)?;
        Ok(())
    }

    /// Get transaction count
    pub fn transaction_count(&self) -> Result<u32> {
        self.db.transaction_count()
    }

    /// Get transaction statistics
    pub fn get_stats(&self) -> Result<TransactionStats> {
        let count = self.transaction_count()?;
        let all_txs = self.get_all_transactions()?;
        
        let total_volume: u64 = all_txs.iter().map(|tx| tx.amount).sum();
        let unique_addresses: std::collections::HashSet<String> = all_txs
            .iter()
            .flat_map(|tx| vec![tx.from.clone(), tx.to.clone()])
            .collect();
        
        Ok(TransactionStats {
            total_transactions: count,
            total_volume,
            unique_addresses: unique_addresses.len(),
        })
    }

    /// Calculate transaction hash (simple implementation)
    fn calculate_tx_hash(&self, tx: &Transaction) -> String {
        use crate::utils::hashing::hash;
        let data = format!("{}{}{}{:?}", tx.from, tx.to, tx.amount, tx.signature);
        hash(&data)
    }
}

#[derive(Debug, Clone)]
pub struct TransactionStats {
    pub total_transactions: u32,
    pub total_volume: u64,
    pub unique_addresses: usize,
}

impl std::fmt::Display for TransactionStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Transaction Stats: {} txs, {} RZQ volume, {} unique addresses",
            self.total_transactions, self.total_volume, self.unique_addresses
        )
    }
}
