use crate::consensus::validation::{UTXO, UTXOSet};
use crate::storage::Database;

#[allow(dead_code)]
use anyhow::Result;
use bincode;
use std::collections::{HashMap, HashSet};

/// UTXO storage and management operations
pub struct UTXOStore {
    db: Database,
}

impl UTXOStore {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Store a UTXO
    pub fn store_utxo(&self, utxo: &UTXO) -> Result<()> {
        let utxo_id = utxo.id();
        let key = utxo_id.as_bytes();
        let value = bincode::serialize(utxo)?;
        self.db.utxos.insert(key, value)?;
        Ok(())
    }

    /// Get a UTXO by ID
    pub fn get_utxo(&self, utxo_id: &str) -> Result<Option<UTXO>> {
        let key = utxo_id.as_bytes();
        if let Some(data) = self.db.utxos.get(key)? {
            let utxo = bincode::deserialize(&data)?;
            Ok(Some(utxo))
        } else {
            Ok(None)
        }
    }

    /// Remove a UTXO (mark as spent)
    pub fn remove_utxo(&self, utxo_id: &str) -> Result<()> {
        let key = utxo_id.as_bytes();
        self.db.utxos.remove(key)?;
        Ok(())
    }

    /// Store multiple UTXOs in a batch
    pub fn store_utxos_batch(&self, utxos: &[UTXO]) -> Result<()> {
        let mut batch = sled::Batch::default();
        
        for utxo in utxos {
            let utxo_id = utxo.id();
            let key = utxo_id.as_bytes();
            let value = bincode::serialize(utxo)?;
            batch.insert(key, value);
        }
        
        self.db.utxos.apply_batch(batch)?;
        Ok(())
    }

    /// Remove multiple UTXOs in a batch
    pub fn remove_utxos_batch(&self, utxo_ids: &[String]) -> Result<()> {
        let mut batch = sled::Batch::default();
        
        for utxo_id in utxo_ids {
            let key = utxo_id.as_bytes();
            batch.remove(key);
        }
        
        self.db.utxos.apply_batch(batch)?;
        Ok(())
    }

    /// Load entire UTXO set from storage
    pub fn load_utxo_set(&self) -> Result<UTXOSet> {
        let mut utxos = HashMap::new();
        let spent_outputs = HashSet::new(); // We don't store spent outputs, they're just removed
        
        for result in self.db.utxos.iter() {
            let (_, value) = result?;
            if let Ok(utxo) = bincode::deserialize::<UTXO>(&value) {
                utxos.insert(utxo.id(), utxo);
            }
        }
        
        Ok(UTXOSet {
            utxos,
            spent_outputs,
        })
    }

    /// Save entire UTXO set to storage
    pub fn save_utxo_set(&self, utxo_set: &UTXOSet) -> Result<()> {
        // Clear existing UTXOs
        self.db.utxos.clear()?;
        
        // Store all current UTXOs
        let utxos: Vec<UTXO> = utxo_set.utxos.values().cloned().collect();
        self.store_utxos_batch(&utxos)?;
        
        Ok(())
    }

    /// Get all UTXOs for an address
    pub fn get_utxos_for_address(&self, address: &str) -> Result<Vec<UTXO>> {
        let mut utxos = Vec::new();
        
        for result in self.db.utxos.iter() {
            let (_, value) = result?;
            if let Ok(utxo) = bincode::deserialize::<UTXO>(&value) {
                if utxo.address == address {
                    utxos.push(utxo);
                }
            }
        }
        
        Ok(utxos)
    }

    /// Get balance for an address
    pub fn get_balance(&self, address: &str) -> Result<u64> {
        let utxos = self.get_utxos_for_address(address)?;
        Ok(utxos.iter().map(|utxo| utxo.amount).sum())
    }

    /// Get UTXO count
    pub fn utxo_count(&self) -> Result<u32> {
        Ok(self.db.utxos.len() as u32)
    }

    /// Get UTXO statistics
    pub fn get_stats(&self) -> Result<UTXOStats> {
        let count = self.utxo_count()?;
        let mut total_value = 0u64;
        let mut address_count = HashSet::new();
        
        for result in self.db.utxos.iter() {
            let (_, value) = result?;
            if let Ok(utxo) = bincode::deserialize::<UTXO>(&value) {
                total_value += utxo.amount;
                address_count.insert(utxo.address);
            }
        }
        
        Ok(UTXOStats {
            total_utxos: count,
            total_value,
            unique_addresses: address_count.len(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct UTXOStats {
    pub total_utxos: u32,
    pub total_value: u64,
    pub unique_addresses: usize,
}

impl std::fmt::Display for UTXOStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "UTXO Stats: {} UTXOs, {} RZQ total value, {} unique addresses",
            self.total_utxos, self.total_value, self.unique_addresses
        )
    }
}
