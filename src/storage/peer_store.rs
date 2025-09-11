use crate::storage::Database;

#[allow(dead_code)]
use anyhow::Result;
use bincode;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Peer information stored in database
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PeerInfo {
    pub address: String,
    pub last_seen: u64,
    pub connection_count: u32,
    pub is_bootstrap: bool,
}

impl PeerInfo {
    pub fn new(address: String) -> Self {
        Self {
            address,
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            connection_count: 0,
            is_bootstrap: false,
        }
    }

    pub fn new_bootstrap(address: String) -> Self {
        Self {
            address,
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            connection_count: 0,
            is_bootstrap: true,
        }
    }

    pub fn update_last_seen(&mut self) {
        self.last_seen = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.connection_count += 1;
    }
}

/// Peer storage and management operations
pub struct PeerStore {
    db: Database,
}

impl PeerStore {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Store a peer in the database
    pub fn store_peer(&self, peer: &PeerInfo) -> Result<()> {
        let key = peer.address.as_bytes();
        let value = bincode::serialize(peer)?;
        self.db.peers.insert(key, value)?;
        Ok(())
    }

    /// Get a peer by address
    pub fn get_peer(&self, address: &str) -> Result<Option<PeerInfo>> {
        let key = address.as_bytes();
        if let Some(data) = self.db.peers.get(key)? {
            let peer = bincode::deserialize(&data)?;
            Ok(Some(peer))
        } else {
            Ok(None)
        }
    }

    /// Get all stored peers
    pub fn get_all_peers(&self) -> Result<Vec<PeerInfo>> {
        let mut peers = Vec::new();
        
        for result in self.db.peers.iter() {
            let (_, value) = result?;
            if let Ok(peer) = bincode::deserialize::<PeerInfo>(&value) {
                peers.push(peer);
            }
        }
        
        Ok(peers)
    }

    /// Get peers as a HashSet for easy lookup
    pub fn get_peers_set(&self) -> Result<HashSet<String>> {
        let peers = self.get_all_peers()?;
        Ok(peers.into_iter().map(|p| p.address).collect())
    }

    /// Update peer last seen timestamp
    pub fn update_peer_last_seen(&self, address: &str) -> Result<()> {
        if let Some(mut peer) = self.get_peer(address)? {
            peer.update_last_seen();
            self.store_peer(&peer)?;
        }
        Ok(())
    }

    /// Add a new peer
    pub fn add_peer(&self, address: String) -> Result<()> {
        let peer = PeerInfo::new(address);
        self.store_peer(&peer)?;
        Ok(())
    }

    /// Add a bootstrap peer
    pub fn add_bootstrap_peer(&self, address: String) -> Result<()> {
        let peer = PeerInfo::new_bootstrap(address);
        self.store_peer(&peer)?;
        Ok(())
    }

    /// Remove a peer
    pub fn remove_peer(&self, address: &str) -> Result<()> {
        let key = address.as_bytes();
        self.db.peers.remove(key)?;
        Ok(())
    }

    /// Check if a peer exists
    pub fn has_peer(&self, address: &str) -> Result<bool> {
        let key = address.as_bytes();
        Ok(self.db.peers.contains_key(key)?)
    }

    /// Get bootstrap peers only
    pub fn get_bootstrap_peers(&self) -> Result<Vec<PeerInfo>> {
        let all_peers = self.get_all_peers()?;
        Ok(all_peers.into_iter().filter(|p| p.is_bootstrap).collect())
    }

    /// Get active peers (seen recently)
    pub fn get_active_peers(&self, max_age_seconds: u64) -> Result<Vec<PeerInfo>> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        let all_peers = self.get_all_peers()?;
        Ok(all_peers
            .into_iter()
            .filter(|p| now - p.last_seen <= max_age_seconds)
            .collect())
    }

    /// Store multiple peers in a batch
    pub fn store_peers_batch(&self, peers: &[PeerInfo]) -> Result<()> {
        let mut batch = sled::Batch::default();
        
        for peer in peers {
            let key = peer.address.as_bytes();
            let value = bincode::serialize(peer)?;
            batch.insert(key, value);
        }
        
        self.db.peers.apply_batch(batch)?;
        Ok(())
    }

    /// Get peer statistics
    pub fn get_stats(&self) -> Result<PeerStats> {
        let all_peers = self.get_all_peers()?;
        let bootstrap_count = all_peers.iter().filter(|p| p.is_bootstrap).count();
        let active_count = self.get_active_peers(3600)?.len(); // Active in last hour
        
        Ok(PeerStats {
            total_peers: all_peers.len(),
            bootstrap_peers: bootstrap_count,
            active_peers: active_count,
        })
    }
}

#[derive(Debug, Clone)]
pub struct PeerStats {
    pub total_peers: usize,
    pub bootstrap_peers: usize,
    pub active_peers: usize,
}

impl std::fmt::Display for PeerStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Peer Stats: {} total, {} bootstrap, {} active",
            self.total_peers, self.bootstrap_peers, self.active_peers
        )
    }
}
