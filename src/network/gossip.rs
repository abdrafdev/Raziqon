use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, RwLock};
use tokio::time::interval;
use rand::Rng;

/// Gossip protocol for efficient message propagation
#[derive(Debug, Clone)]
pub struct GossipProtocol {
    /// Local node information
    pub local_node: NodeInfo,
    /// Known peers and their information
    pub peers: Arc<RwLock<HashMap<SocketAddr, PeerInfo>>>,
    /// Message cache to prevent duplicate processing
    pub message_cache: Arc<RwLock<HashMap<String, CachedMessage>>>,
    /// Gossip configuration
    pub config: GossipConfig,
    /// Message channels
    pub message_tx: mpsc::UnboundedSender<GossipMessage>,
    pub message_rx: Arc<RwLock<mpsc::UnboundedReceiver<GossipMessage>>>,
    /// Peer discovery
    pub discovery: Arc<RwLock<PeerDiscovery>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub address: SocketAddr,
    pub node_id: String,
    pub public_key: String,
    pub version: String,
    pub capabilities: Vec<String>,
    pub last_seen: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub node_info: NodeInfo,
    pub connection_state: ConnectionState,
    pub reputation: f64,
    pub last_message_time: u64,
    pub message_count: u64,
    pub latency: Option<Duration>,
    pub bandwidth: Option<u64>, // bytes per second
    pub failure_count: u64,
    pub last_failure: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConnectionState {
    Connected,
    Connecting,
    Disconnected,
    Failed,
    Banned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GossipMessage {
    pub id: String,
    pub message_type: MessageType,
    pub sender: SocketAddr,
    pub data: Vec<u8>,
    pub timestamp: u64,
    pub ttl: u8, // Time to live (hop count)
    pub signature: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    Block,
    Transaction,
    PeerDiscovery,
    Heartbeat,
    Custom(String),
}

#[derive(Debug, Clone)]
pub struct CachedMessage {
    pub message: GossipMessage,
    pub received_time: Instant,
    pub seen_by: HashSet<SocketAddr>,
}

#[derive(Debug, Clone)]
pub struct GossipConfig {
    pub fanout: usize, // Number of peers to send message to
    pub cache_size: usize,
    pub message_ttl: u8,
    pub heartbeat_interval: Duration,
    pub peer_timeout: Duration,
    pub max_peers: usize,
    pub min_peers: usize,
    pub discovery_interval: Duration,
    pub reputation_threshold: f64,
}

impl Default for GossipConfig {
    fn default() -> Self {
        Self {
            fanout: 6,
            cache_size: 10000,
            message_ttl: 7,
            heartbeat_interval: Duration::from_secs(30),
            peer_timeout: Duration::from_secs(120),
            max_peers: 50,
            min_peers: 5,
            discovery_interval: Duration::from_secs(60),
            reputation_threshold: 0.5,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PeerDiscovery {
    pub bootstrap_peers: Vec<SocketAddr>,
    pub discovered_peers: HashMap<SocketAddr, NodeInfo>,
    pub peer_requests: HashMap<String, Instant>,
    pub last_discovery: Instant,
}

impl GossipProtocol {
    pub fn new(
        local_address: SocketAddr,
        node_id: String,
        public_key: String,
        config: GossipConfig,
    ) -> Self {
        let (message_tx, message_rx) = mpsc::unbounded_channel();
        
        let local_node = NodeInfo {
            address: local_address,
            node_id,
            public_key,
            version: "1.0.0".to_string(),
            capabilities: vec!["gossip".to_string(), "blockchain".to_string()],
            last_seen: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        Self {
            local_node,
            peers: Arc::new(RwLock::new(HashMap::new())),
            message_cache: Arc::new(RwLock::new(HashMap::new())),
            config,
            message_tx,
            message_rx: Arc::new(RwLock::new(message_rx)),
            discovery: Arc::new(RwLock::new(PeerDiscovery {
                bootstrap_peers: Vec::new(),
                discovered_peers: HashMap::new(),
                peer_requests: HashMap::new(),
                last_discovery: Instant::now(),
            })),
        }
    }

    /// Start the gossip protocol
    pub async fn start(&self) -> Result<()> {
        println!("🌐 Starting gossip protocol on {}", self.local_node.address);
        
        // Start background tasks
        let gossip = self.clone();
        tokio::spawn(async move {
            if let Err(e) = gossip.heartbeat_task().await {
                eprintln!("❌ Heartbeat task error: {}", e);
            }
        });

        let gossip = self.clone();
        // Start peer discovery task in a separate thread to avoid Send issues
        let gossip_clone = gossip.clone();
        tokio::spawn(async move {
            if let Err(e) = gossip_clone.peer_discovery_task().await {
                eprintln!("❌ Peer discovery task error: {}", e);
            }
        });

        let gossip = self.clone();
        tokio::spawn(async move {
            if let Err(e) = gossip.message_processing_task().await {
                eprintln!("❌ Message processing task error: {}", e);
            }
        });

        let gossip = self.clone();
        tokio::spawn(async move {
            if let Err(e) = gossip.cleanup_task().await {
                eprintln!("❌ Cleanup task error: {}", e);
            }
        });

        Ok(())
    }

    /// Add bootstrap peers
    pub async fn add_bootstrap_peers(&self, peers: Vec<SocketAddr>) -> Result<()> {
        let mut discovery = self.discovery.write().await;
        discovery.bootstrap_peers.extend(peers);
        Ok(())
    }

    /// Broadcast a message to the network
    pub async fn broadcast(&self, message_type: MessageType, data: Vec<u8>) -> Result<()> {
        let message = GossipMessage {
            id: self.generate_message_id(),
            message_type,
            sender: self.local_node.address,
            data,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            ttl: self.config.message_ttl,
            signature: None, // TODO: Add signature
        };

        // Add to cache
        let cached_message = CachedMessage {
            message: message.clone(),
            received_time: Instant::now(),
            seen_by: HashSet::new(),
        };
        
        {
            let mut cache = self.message_cache.write().await;
            cache.insert(message.id.clone(), cached_message);
        }

        // Send to selected peers
        self.send_to_peers(message).await?;
        Ok(())
    }

    /// Send message to selected peers
    async fn send_to_peers(&self, message: GossipMessage) -> Result<()> {
        let peers = self.select_peers_for_gossip().await;
        
        for peer_addr in peers {
            if let Err(e) = self.send_to_peer(peer_addr, message.clone()).await {
                eprintln!("❌ Failed to send message to {}: {}", peer_addr, e);
                self.update_peer_reputation(peer_addr, -0.1).await;
            }
        }
        
        Ok(())
    }

    /// Select peers for gossip based on reputation and connectivity
    async fn select_peers_for_gossip(&self) -> Vec<SocketAddr> {
        let peers = self.peers.read().await;
        let mut eligible_peers: Vec<(SocketAddr, f64)> = peers
            .iter()
            .filter(|(_, peer)| {
                peer.connection_state == ConnectionState::Connected &&
                peer.reputation >= self.config.reputation_threshold
            })
            .map(|(addr, peer)| (*addr, peer.reputation))
            .collect();

        // Sort by reputation (highest first)
        eligible_peers.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        // Select top peers up to fanout
        eligible_peers
            .into_iter()
            .take(self.config.fanout)
            .map(|(addr, _)| addr)
            .collect()
    }

    /// Send message to a specific peer
    async fn send_to_peer(&self, peer_addr: SocketAddr, message: GossipMessage) -> Result<()> {
        // TODO: Implement actual network sending
        // This would use your existing network layer
        println!("📤 Sending message {} to {}", message.id, peer_addr);
        
        // Update peer statistics
        self.update_peer_stats(peer_addr, true).await;
        Ok(())
    }

    /// Process incoming message
    pub async fn process_message(&self, message: GossipMessage) -> Result<()> {
        // Check if message is already processed
        {
            let cache = self.message_cache.read().await;
            if cache.contains_key(&message.id) {
                return Ok(()); // Already processed
            }
        }

        // Validate message
        self.validate_message(&message).await?;

        // Add to cache
        let cached_message = CachedMessage {
            message: message.clone(),
            received_time: Instant::now(),
            seen_by: HashSet::new(),
        };
        
        {
            let mut cache = self.message_cache.write().await;
            cache.insert(message.id.clone(), cached_message);
        }

        // Process message based on type
        match message.message_type {
            MessageType::Block => {
                self.process_block_message(message.clone()).await?;
            }
            MessageType::Transaction => {
                self.process_transaction_message(message.clone()).await?;
            }
            MessageType::PeerDiscovery => {
                self.process_peer_discovery_message(message.clone()).await?;
            }
            MessageType::Heartbeat => {
                self.process_heartbeat_message(message.clone()).await?;
            }
            MessageType::Custom(_) => {
                // Handle custom message types
            }
        }

        // Forward message if TTL > 0
        if message.ttl > 0 {
            let mut forward_message = message.clone();
            forward_message.ttl -= 1;
            self.send_to_peers(forward_message).await?;
        }

        Ok(())
    }

    /// Process block message
    async fn process_block_message(&self, message: GossipMessage) -> Result<()> {
        println!("📦 Processing block message: {}", message.id);
        
        // TODO: Validate and process the block
        // This would integrate with your blockchain validation
        
        Ok(())
    }

    /// Process transaction message
    async fn process_transaction_message(&self, message: GossipMessage) -> Result<()> {
        println!("💸 Processing transaction message: {}", message.id);
        
        // TODO: Validate and process the transaction
        // This would integrate with your transaction pool
        
        Ok(())
    }

    /// Process peer discovery message
    async fn process_peer_discovery_message(&self, message: GossipMessage) -> Result<()> {
        println!("🔍 Processing peer discovery message: {}", message.id);
        
        // TODO: Parse peer information and update discovery
        // This would add new peers to the discovery list
        
        Ok(())
    }

    /// Process heartbeat message
    async fn process_heartbeat_message(&self, message: GossipMessage) -> Result<()> {
        // Update peer last seen time
        self.update_peer_stats(message.sender, true).await;
        Ok(())
    }

    /// Validate incoming message
    async fn validate_message(&self, message: &GossipMessage) -> Result<()> {
        // Check TTL
        if message.ttl == 0 {
            return Err(anyhow!("Message TTL expired"));
        }

        // Check timestamp (prevent old message replay)
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        if current_time - message.timestamp > 3600 { // 1 hour
            return Err(anyhow!("Message too old"));
        }

        // TODO: Verify signature if present
        // TODO: Check message size limits

        Ok(())
    }

    /// Heartbeat task to maintain peer connections
    async fn heartbeat_task(&self) -> Result<()> {
        let mut interval = interval(self.config.heartbeat_interval);
        
        loop {
            interval.tick().await;
            
            let heartbeat_message = GossipMessage {
                id: self.generate_message_id(),
                message_type: MessageType::Heartbeat,
                sender: self.local_node.address,
                data: Vec::new(),
                timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                ttl: 1,
                signature: None,
            };

            // Send heartbeat to all connected peers
            let peers = self.peers.read().await;
            for (peer_addr, peer) in peers.iter() {
                if peer.connection_state == ConnectionState::Connected {
                    if let Err(e) = self.send_to_peer(*peer_addr, heartbeat_message.clone()).await {
                        eprintln!("❌ Failed to send heartbeat to {}: {}", peer_addr, e);
                    }
                }
            }
        }
    }

    /// Peer discovery task
    async fn peer_discovery_task(&self) -> Result<()> {
        let mut interval = interval(self.config.discovery_interval);
        
        loop {
            interval.tick().await;
            
            // Check if we need more peers
            let peer_count = {
                let peers = self.peers.read().await;
                peers.len()
            };

            if peer_count < self.config.min_peers {
                self.discover_new_peers().await?;
            }
        }
    }

    /// Discover new peers
    async fn discover_new_peers(&self) -> Result<()> {
        let discovery = self.discovery.read().await;
        
        // Query bootstrap peers for new peers
        for bootstrap_peer in &discovery.bootstrap_peers {
            self.query_peers_from_peer(*bootstrap_peer).await?;
        }

        // Query random known peers
        let peers = self.peers.read().await;
        let connected_peers: Vec<SocketAddr> = peers
            .iter()
            .filter(|(_, peer)| peer.connection_state == ConnectionState::Connected)
            .map(|(addr, _)| *addr)
            .collect();

        if !connected_peers.is_empty() {
            let random_peer = connected_peers[rand::random::<usize>() % connected_peers.len()];
            self.query_peers_from_peer(random_peer).await?;
        }

        Ok(())
    }

    /// Query peers from a specific peer
    async fn query_peers_from_peer(&self, peer_addr: SocketAddr) -> Result<()> {
        let discovery_message = GossipMessage {
            id: self.generate_message_id(),
            message_type: MessageType::PeerDiscovery,
            sender: self.local_node.address,
            data: serde_json::to_vec(&self.local_node)?,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            ttl: 3,
            signature: None,
        };

        self.send_to_peer(peer_addr, discovery_message).await?;
        Ok(())
    }

    /// Message processing task
    async fn message_processing_task(&self) -> Result<()> {
        let mut message_rx = self.message_rx.write().await;
        
        while let Some(message) = message_rx.recv().await {
            if let Err(e) = self.process_message(message).await {
                eprintln!("❌ Failed to process message: {}", e);
            }
        }
        
        Ok(())
    }

    /// Cleanup task for expired messages and peers
    async fn cleanup_task(&self) -> Result<()> {
        let mut interval = interval(Duration::from_secs(300)); // 5 minutes
        
        loop {
            interval.tick().await;
            
            // Cleanup expired messages
            self.cleanup_expired_messages().await?;
            
            // Cleanup failed peers
            self.cleanup_failed_peers().await?;
        }
    }

    /// Cleanup expired messages from cache
    async fn cleanup_expired_messages(&self) -> Result<()> {
        let mut cache = self.message_cache.write().await;
        let now = Instant::now();
        let mut to_remove = Vec::new();

        for (id, cached_message) in cache.iter() {
            if now.duration_since(cached_message.received_time) > Duration::from_secs(3600) {
                to_remove.push(id.clone());
            }
        }

        for id in to_remove {
            cache.remove(&id);
        }

        // Limit cache size
        if cache.len() > self.config.cache_size {
            let mut entries: Vec<_> = cache.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            entries.sort_by(|a, b| a.1.received_time.cmp(&b.1.received_time));
            
            let to_remove = entries.len() - self.config.cache_size;
            for (id, _) in entries.iter().take(to_remove) {
                cache.remove(id);
            }
        }

        Ok(())
    }

    /// Cleanup failed peers
    async fn cleanup_failed_peers(&self) -> Result<()> {
        let mut peers = self.peers.write().await;
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut to_remove = Vec::new();
        
        for (addr, peer) in peers.iter() {
            if peer.connection_state == ConnectionState::Failed ||
               (current_time - peer.last_message_time) > self.config.peer_timeout.as_secs() {
                to_remove.push(*addr);
            }
        }

        for addr in to_remove {
            peers.remove(&addr);
        }

        Ok(())
    }

    /// Update peer statistics
    async fn update_peer_stats(&self, peer_addr: SocketAddr, message_received: bool) {
        let mut peers = self.peers.write().await;
        if let Some(peer) = peers.get_mut(&peer_addr) {
            peer.last_message_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            
            if message_received {
                peer.message_count += 1;
                self.update_peer_reputation(peer_addr, 0.01).await;
            }
        }
    }

    /// Update peer reputation
    async fn update_peer_reputation(&self, peer_addr: SocketAddr, delta: f64) {
        let mut peers = self.peers.write().await;
        if let Some(peer) = peers.get_mut(&peer_addr) {
            peer.reputation = (peer.reputation + delta).clamp(0.0, 1.0);
            
            if delta < 0.0 {
                peer.failure_count += 1;
                peer.last_failure = Some(SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs());
            }
        }
    }

    /// Generate unique message ID
    fn generate_message_id(&self) -> String {
        let mut rng = rand::thread_rng();
        let mut id = [0u8; 16];
        for i in 0..16 {
            id[i] = rng.gen();
        }
        hex::encode(id)
    }

    /// Get peer statistics
    pub async fn get_peer_stats(&self) -> PeerStats {
        let peers = self.peers.read().await;
        let total_peers = peers.len();
        let connected_peers = peers.values()
            .filter(|p| p.connection_state == ConnectionState::Connected)
            .count();
        
        let total_messages: u64 = peers.values().map(|p| p.message_count).sum();
        let average_reputation: f64 = if total_peers > 0 {
            peers.values().map(|p| p.reputation).sum::<f64>() / total_peers as f64
        } else {
            0.0
        };

        PeerStats {
            total_peers,
            connected_peers,
            total_messages,
            average_reputation,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PeerStats {
    pub total_peers: usize,
    pub connected_peers: usize,
    pub total_messages: u64,
    pub average_reputation: f64,
}
