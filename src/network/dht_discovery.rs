use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{SocketAddr, IpAddr};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};
use rand::Rng;
use sha2::{Sha256, Digest};

#[allow(dead_code)]

/// DHT node ID (160-bit identifier)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId([u8; 20]);

/// DHT key-value pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DHTEntry {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
    pub timestamp: u64,
    pub ttl: u64, // Time to live in seconds
}

/// DHT peer information
#[derive(Debug, Clone)]
pub struct DHTPeer {
    pub node_id: NodeId,
    pub address: SocketAddr,
    pub last_seen: Instant,
    pub distance: u32, // XOR distance from our node
    pub reputation: f64, // 0.0 to 1.0
    pub is_bootstrap: bool,
}

/// DHT bucket for storing peers
#[derive(Debug, Clone)]
pub struct DHTBucket {
    pub peers: Vec<DHTPeer>,
    pub last_updated: Instant,
    pub max_size: usize,
}

/// DHT discovery manager
pub struct DHTDiscovery {
    pub node_id: NodeId,
    pub buckets: Vec<DHTBucket>,
    pub data_store: HashMap<Vec<u8>, DHTEntry>,
    pub bootstrap_peers: Vec<DHTPeer>,
    pub max_buckets: usize,
    pub bucket_size: usize,
    pub refresh_interval: Duration,
    pub last_refresh: Option<Instant>,
}

/// DHT message types
#[derive(Debug, Clone)]
pub enum DHTMessage {
    Ping { node_id: NodeId, sender: SocketAddr },
    Pong { node_id: NodeId, sender: SocketAddr },
    FindNode { 
        target: NodeId, 
        sender: SocketAddr,
        transaction_id: u32,
    },
    FindNodeResponse {
        target: NodeId,
        peers: Vec<DHTPeer>,
        sender: SocketAddr,
        transaction_id: u32,
    },
    Store {
        key: Vec<u8>,
        value: Vec<u8>,
        sender: SocketAddr,
        transaction_id: u32,
    },
    StoreResponse {
        success: bool,
        sender: SocketAddr,
        transaction_id: u32,
    },
    GetValue {
        key: Vec<u8>,
        sender: SocketAddr,
        transaction_id: u32,
    },
    GetValueResponse {
        key: Vec<u8>,
        value: Option<Vec<u8>>,
        peers: Option<Vec<DHTPeer>>, // If value not found, return closest peers
        sender: SocketAddr,
        transaction_id: u32,
    },
}

impl NodeId {
    /// Generate a random node ID
    pub fn random() -> Self {
        let mut id = [0u8; 20];
        rand::thread_rng().fill(&mut id);
        Self(id)
    }

    /// Generate node ID from address (for deterministic testing)
    pub fn from_address(addr: &SocketAddr) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}", addr));
        let hash = hasher.finalize();
        let mut id = [0u8; 20];
        id.copy_from_slice(&hash[..20]);
        Self(id)
    }

    /// Calculate XOR distance between two node IDs
    pub fn distance(&self, other: &NodeId) -> u32 {
        let mut distance = 0u32;
        for i in 0..20 {
            let xor = self.0[i] ^ other.0[i];
            distance = (distance << 8) | (xor as u32);
        }
        distance
    }

    /// Get the bucket index for a given node ID
    pub fn bucket_index(&self, other: &NodeId) -> usize {
        let distance = self.distance(other);
        if distance == 0 {
            return 0;
        }
        (distance.leading_zeros() as usize).min(159)
    }
}

impl DHTDiscovery {
    pub fn new() -> Self {
        let node_id = NodeId::random();
        Self {
            node_id: node_id.clone(),
            buckets: vec![DHTBucket {
                peers: Vec::new(),
                last_updated: Instant::now(),
                max_size: 8, // Kademlia k=8
            }; 160], // 160 buckets for 160-bit IDs
            data_store: HashMap::new(),
            bootstrap_peers: Vec::new(),
            max_buckets: 160,
            bucket_size: 8,
            refresh_interval: Duration::from_secs(3600), // 1 hour
            last_refresh: None,
        }
    }

    /// Add bootstrap peers
    pub fn add_bootstrap_peers(&mut self, addresses: Vec<SocketAddr>) {
        for addr in addresses {
            let peer = DHTPeer {
                node_id: NodeId::from_address(&addr),
                address: addr,
                last_seen: Instant::now(),
                distance: self.node_id.distance(&NodeId::from_address(&addr)),
                reputation: 1.0, // Bootstrap peers start with max reputation
                is_bootstrap: true,
            };
            self.bootstrap_peers.push(peer);
        }
    }

    /// Start DHT discovery process
    pub async fn start_discovery(&mut self) -> Result<()> {
        println!("[DHT] Starting DHT discovery with node ID: {:?}", self.node_id.0);
        
        // First, try to find our own node in the network
        let node_id = self.node_id.clone();
        let _ = self.find_node(&node_id).await;
        
        // Then, perform a lookup for random nodes to populate our buckets
        for _ in 0..10 {
            let random_id = NodeId::random();
            let _ = self.find_node(&random_id).await;
        }

        self.last_refresh = Some(Instant::now());
        Ok(())
    }

    /// Find nodes closest to a target node ID
    pub async fn find_node(&mut self, target: &NodeId) -> Result<Vec<DHTPeer>> {
        let mut closest_peers = Vec::new();
        let mut queried_peers = HashSet::new();
        let mut pending_queries = VecDeque::new();

        // Start with known peers
        for peer in self.get_closest_peers(target, 8) {
            pending_queries.push_back(peer);
        }

        // If no known peers, use bootstrap peers
        if pending_queries.is_empty() {
            for bootstrap in &self.bootstrap_peers {
                pending_queries.push_back(bootstrap.clone());
            }
        }

        // Perform iterative lookup
        while let Some(peer) = pending_queries.pop_front() {
            if queried_peers.contains(&peer.node_id) {
                continue;
            }
            queried_peers.insert(peer.node_id.clone());

            // Send FIND_NODE request (simulated)
            if let Ok(response_peers) = self.send_find_node_request(&peer, target).await {
                for new_peer in response_peers {
                    if !queried_peers.contains(&new_peer.node_id) {
                        self.add_peer(new_peer.clone());
                        closest_peers.push(new_peer.clone());
                        
                        // Add to pending queries if we haven't queried enough peers
                        if pending_queries.len() < 8 {
                            pending_queries.push_back(new_peer);
                        }
                    }
                }
            }
        }

        // Sort by distance and return closest peers
        closest_peers.sort_by_key(|p| p.distance);
        closest_peers.truncate(8);
        Ok(closest_peers)
    }

    /// Send FIND_NODE request to a peer
    async fn send_find_node_request(&self, _peer: &DHTPeer, target: &NodeId) -> Result<Vec<DHTPeer>> {
        // In a real implementation, this would send a UDP packet
        // For now, we'll simulate the response
        
        // Simulate network delay
        tokio::time::sleep(Duration::from_millis(10)).await;
        
        // Simulate finding some peers
        let mut response_peers = Vec::new();
        
        // Add some random peers (in reality, the peer would return its known peers)
        for _ in 0..3 {
            let random_addr = SocketAddr::new(
                IpAddr::V4(std::net::Ipv4Addr::new(
                    rand::thread_rng().gen_range(192, 255),
                    rand::thread_rng().gen_range(168, 255),
                    rand::thread_rng().gen_range(1, 255),
                    rand::thread_rng().gen_range(1, 255),
                )),
                rand::thread_rng().gen_range(4000, 5000),
            );
            
            let peer = DHTPeer {
                node_id: NodeId::from_address(&random_addr),
                address: random_addr,
                last_seen: Instant::now(),
                distance: target.distance(&NodeId::from_address(&random_addr)),
                reputation: 0.5,
                is_bootstrap: false,
            };
            response_peers.push(peer);
        }
        
        Ok(response_peers)
    }

    /// Add a peer to the appropriate bucket
    pub fn add_peer(&mut self, peer: DHTPeer) {
        let bucket_index = self.node_id.bucket_index(&peer.node_id);
        
        if bucket_index >= self.buckets.len() {
            return;
        }

        let bucket = &mut self.buckets[bucket_index];
        
        // Check if peer already exists
        if let Some(existing_peer) = bucket.peers.iter_mut().find(|p| p.node_id == peer.node_id) {
            existing_peer.last_seen = peer.last_seen;
            existing_peer.reputation = (existing_peer.reputation + peer.reputation) / 2.0;
            return;
        }

        // Add new peer
        if bucket.peers.len() < bucket.max_size {
            bucket.peers.push(peer);
        } else {
            // Replace least recently seen peer
            if let Some(oldest_index) = bucket.peers.iter()
                .enumerate()
                .min_by_key(|(_, p)| p.last_seen)
                .map(|(i, _)| i) {
                bucket.peers[oldest_index] = peer;
            }
        }
        
        bucket.last_updated = Instant::now();
    }

    /// Get closest peers to a target node ID
    pub fn get_closest_peers(&self, _target: &NodeId, count: usize) -> Vec<DHTPeer> {
        let mut all_peers = Vec::new();
        
        for bucket in &self.buckets {
            for peer in &bucket.peers {
                all_peers.push(peer.clone());
            }
        }
        
        // Sort by distance to target
        all_peers.sort_by_key(|p| p.distance);
        all_peers.truncate(count);
        all_peers
    }

    /// Store a key-value pair in the DHT
    pub async fn store(&mut self, key: Vec<u8>, value: Vec<u8>, ttl: u64) -> Result<()> {
        let entry = DHTEntry {
            key: key.clone(),
            value: value.clone(),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            ttl,
        };

        // Store locally
        self.data_store.insert(key.clone(), entry);

        // Find closest peers to store the data
        let target_id = NodeId::from_bytes(&key)?;
        let closest_peers = self.find_node(&target_id).await?;

        // Send STORE requests to closest peers
        for peer in closest_peers.iter().take(3) { // Store on 3 closest peers
            self.send_store_request(peer, &key, &value).await?;
        }

        Ok(())
    }

    /// Retrieve a value from the DHT
    pub async fn get_value(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        // Check local store first
        if let Some(entry) = self.data_store.get(key) {
            if self.is_entry_valid(entry) {
                return Ok(Some(entry.value.clone()));
            }
        }

        // Find closest peers and query them
        let target_id = NodeId::from_bytes(key)?;
        let closest_peers = self.find_node(&target_id).await?;

        for peer in closest_peers {
            if let Ok(Some(value)) = self.send_get_value_request(&peer, key).await {
                return Ok(Some(value));
            }
        }

        Ok(None)
    }

    /// Send STORE request to a peer
    async fn send_store_request(&self, peer: &DHTPeer, _key: &[u8], _value: &[u8]) -> Result<()> {
        // Simulate sending STORE request
        println!("[DHT] Storing key-value pair at peer {:?}", peer.address);
        tokio::time::sleep(Duration::from_millis(5)).await;
        Ok(())
    }

    /// Send GET_VALUE request to a peer
    async fn send_get_value_request(&self, peer: &DHTPeer, _key: &[u8]) -> Result<Option<Vec<u8>>> {
        // Simulate sending GET_VALUE request
        println!("[DHT] Querying peer {:?} for key", peer.address);
        tokio::time::sleep(Duration::from_millis(5)).await;
        
        // Simulate response (in reality, peer would return the value)
        Ok(None)
    }

    /// Check if a DHT entry is still valid
    fn is_entry_valid(&self, entry: &DHTEntry) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        now - entry.timestamp < entry.ttl
    }

    /// Clean up expired entries
    pub fn cleanup_expired_entries(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        self.data_store.retain(|_, entry| {
            now - entry.timestamp < entry.ttl
        });
    }

    /// Get DHT statistics
    pub fn get_stats(&self) -> DHTStats {
        let total_peers: usize = self.buckets.iter().map(|b| b.peers.len()).sum();
        let active_buckets = self.buckets.iter().filter(|b| !b.peers.is_empty()).count();
        let total_entries = self.data_store.len();

        DHTStats {
            node_id: self.node_id.clone(),
            total_peers,
            active_buckets,
            total_entries,
            bootstrap_peers: self.bootstrap_peers.len(),
        }
    }

    /// Refresh buckets (should be called periodically)
    pub async fn refresh_buckets(&mut self) -> Result<()> {
        if let Some(last_refresh) = self.last_refresh {
            if last_refresh.elapsed() < self.refresh_interval {
                return Ok(());
            }
        }

        println!("[DHT] Refreshing buckets...");
        
        // Refresh each bucket by looking up random nodes in that bucket's range
        let empty_buckets: Vec<usize> = self.buckets.iter()
            .enumerate()
            .filter(|(_, bucket)| !bucket.peers.is_empty())
            .map(|(i, _)| i)
            .collect();

        for i in empty_buckets {
            // Generate a random node ID in this bucket's range
            let random_id = self.generate_random_id_in_bucket(i);
            let _ = self.find_node(&random_id).await;
        }

        self.last_refresh = Some(Instant::now());
        Ok(())
    }

    /// Generate a random node ID in a specific bucket's range
    fn generate_random_id_in_bucket(&self, bucket_index: usize) -> NodeId {
        let mut id = self.node_id.0;
        
        // Set the appropriate bit for this bucket
        if bucket_index < 160 {
            let byte_index = bucket_index / 8;
            let bit_index = bucket_index % 8;
            id[byte_index] |= 1 << (7 - bit_index);
        }

        // Randomize the remaining bits
        for i in (bucket_index / 8 + 1)..20 {
            id[i] = rand::thread_rng().gen();
        }

        NodeId(id)
    }
}

impl NodeId {
    /// Create NodeId from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 20 {
            return Err(anyhow!("NodeId must be 20 bytes"));
        }
        let mut id = [0u8; 20];
        id.copy_from_slice(bytes);
        Ok(NodeId(id))
    }
}

#[derive(Debug, Clone)]
pub struct DHTStats {
    pub node_id: NodeId,
    pub total_peers: usize,
    pub active_buckets: usize,
    pub total_entries: usize,
    pub bootstrap_peers: usize,
}

impl Default for DHTDiscovery {
    fn default() -> Self {
        Self::new()
    }
}
