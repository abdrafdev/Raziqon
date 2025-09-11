use crate::blockchain::chain::Blockchain;
use crate::crypto::transaction::Transaction;
// Removed unused import

pub struct PersistentBlockchain {
    pub blockchain: Blockchain,
    pub db_path: String,
}

impl PersistentBlockchain {
    pub fn memory() -> anyhow::Result<Self> {
        Ok(PersistentBlockchain {
            blockchain: Blockchain::new(),
            db_path: String::new(),
        })
    }

    pub fn new(db_path: &str) -> anyhow::Result<Self> {
        Ok(PersistentBlockchain {
            blockchain: Blockchain::new(),
            db_path: db_path.to_string(),
        })
    }

    pub fn get_height(&self) -> anyhow::Result<u64> {
        Ok(self.blockchain.blocks.len() as u64)
    }

    pub fn add_transaction(&mut self, tx: Transaction) -> anyhow::Result<()> {
        self.blockchain.add_transaction(tx);
        Ok(())
    }

    pub fn mine_pending_transactions(&mut self, miner_address: String) -> anyhow::Result<()> {
        self.blockchain.mine_pending_transactions(miner_address);
        Ok(())
    }

    pub fn print_chain(&self) -> anyhow::Result<()> {
        self.blockchain.print_chain();
        Ok(())
    }

    pub fn get_balance(&self, address: &str) -> anyhow::Result<u64> {
        Ok(self.blockchain.ledger.get_balance(address))
    }

    pub fn get_transaction_history(&self, _address: &str) -> anyhow::Result<Vec<Transaction>> {
        Ok(vec![]) // Stub: return empty history
    }

    pub fn get_stats(&self) -> anyhow::Result<String> {
        Ok(format!("Blocks: {}", self.blockchain.blocks.len()))
    }

    pub fn flush(&self) -> anyhow::Result<()> {
        // Simulate flush
        Ok(())
    }
}
