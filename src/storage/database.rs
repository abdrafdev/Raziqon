use anyhow::Result;
use sled::{Db, Tree};
use std::path::Path;

#[allow(dead_code)]

/// Database abstraction layer for Raziqon blockchain
/// Provides access to different data trees for organized storage
#[derive(Clone)]
pub struct Database {
    pub db: Db,
    pub blocks: Tree,
    pub transactions: Tree,
    pub peers: Tree,
    pub utxos: Tree,
    pub state: Tree,
    pub config: Tree,
}

impl Database {
    /// Create a new database at the specified path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let db = sled::open(path)?;
        
        Ok(Database {
            blocks: db.open_tree("blocks")?,
            transactions: db.open_tree("transactions")?,
            peers: db.open_tree("peers")?,
            utxos: db.open_tree("utxos")?,
            state: db.open_tree("state")?,
            config: db.open_tree("config")?,
            db,
        })
    }

    /// Create an in-memory database for testing
    pub fn memory() -> Result<Self> {
        let db = sled::Config::new().temporary(true).open()?;
        
        Ok(Database {
            blocks: db.open_tree("blocks")?,
            transactions: db.open_tree("transactions")?,
            peers: db.open_tree("peers")?,
            utxos: db.open_tree("utxos")?,
            state: db.open_tree("state")?,
            config: db.open_tree("config")?,
            db,
        })
    }

    /// Get the total number of blocks stored
    pub fn block_count(&self) -> Result<u32> {
        Ok(self.blocks.len() as u32)
    }

    /// Get the total number of transactions stored
    pub fn transaction_count(&self) -> Result<u32> {
        Ok(self.transactions.len() as u32)
    }

    /// Get the total number of peers stored
    pub fn peer_count(&self) -> Result<u32> {
        Ok(self.peers.len() as u32)
    }

    /// Get the total number of UTXOs stored
    pub fn utxo_count(&self) -> Result<u32> {
        Ok(self.utxos.len() as u32)
    }

    /// Flush all pending writes to disk
    pub fn flush(&self) -> Result<()> {
        self.db.flush()?;
        Ok(())
    }

    /// Get database statistics
    pub fn stats(&self) -> Result<DatabaseStats> {
        Ok(DatabaseStats {
            blocks: self.block_count()?,
            transactions: self.transaction_count()?,
            peers: self.peer_count()?,
            utxos: self.utxo_count()?,
            size_bytes: self.db.size_on_disk()?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct DatabaseStats {
    pub blocks: u32,
    pub transactions: u32,
    pub peers: u32,
    pub utxos: u32,
    pub size_bytes: u64,
}

impl std::fmt::Display for DatabaseStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Database Stats: {} blocks, {} transactions, {} peers, {} UTXOs, {:.2} MB",
            self.blocks,
            self.transactions,
            self.peers,
            self.utxos,
            self.size_bytes as f64 / 1_048_576.0
        )
    }
}
