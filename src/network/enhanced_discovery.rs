use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

#[allow(dead_code)]
use tokio::time::timeout;
use futures::{StreamExt, SinkExt};
use bytes::BytesMut;
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::network::message::Message;
use crate::network::dht_discovery::{DHTDiscovery, NodeId};
use crate::network::peer_manager::{PeerManager, PeerBehavior, PeerStatus};
use crate::network::nat_traversal::{NATTraversal, NATType};

/// Enhanced discovery system with DHT, NAT traversal, and peer management
pub struct EnhancedDiscovery {
    pub dht: DHTDiscovery,
    pub peer_manager: PeerManager,
    pub nat_traversal: NATTraversal,
    pub bootstrap_peers: Vec<SocketAddr>,
    pub discovered_peers: HashSet<SocketAddr>,
    pub peer_cache: HashMap<SocketAddr, PeerCacheEntry>,
    pub discovery_running: bool,
    pub last_discovery: Option<Instant>,
    pub discovery_interval: Duration,
}

/// Cached peer information
#[derive(Debug, Clone)]
pub struct PeerCacheEntry {
    pub address: SocketAddr,
    pub node_id: String,
    pub last_seen: Instant,
    pub is_reachable: bool,
    pub latency: Duration,
    pub services: Vec<String>,
}

/// Discovery configuration
#[derive(Debug, Clone)]
pub struct DiscoveryConfig {
    pub max_peers: usize,
    pub discovery_interval: Duration,
    pub peer_timeout: Duration,
    pub nat_detection_interval: Duration,
    pub dht_refresh_interval: Duration,
    pub enable_nat_traversal: bool,
    pub enable_dht: bool,
    pub enable_peer_scoring: bool,
}

/// Discovery statistics
#[derive(Debug, Clone)]
pub struct DiscoveryStats {
    pub total_peers_discovered: usize,
    pub active_peers: usize,
    pub dht_peers: usize,
    pub bootstrap_peers: usize,
    pub nat_type: NATType,
    pub public_address: Option<SocketAddr>,
    pub discovery_uptime: Duration,
    pub last_discovery: Option<Instant>,
}

impl EnhancedDiscovery {
    pub fn new(config: DiscoveryConfig) -> Self {
        Self {
            dht: DHTDiscovery::new(),
            peer_manager: PeerManager::new(),
            nat_traversal: NATTraversal::new(),
            bootstrap_peers: Vec::new(),
            discovered_peers: HashSet::new(),
            peer_cache: HashMap::new(),
            discovery_running: false,
            last_discovery: None,
            discovery_interval: config.discovery_interval,
        }
    }

    /// Start the enhanced discovery system
    pub async fn start(&mut self, bootstrap_addresses: Vec<String>) -> Result<()> {
        println!("[EnhancedDiscovery] Starting enhanced peer discovery...");

        // Parse bootstrap addresses
        for addr_str in bootstrap_addresses {
            if let Ok(addr) = addr_str.parse::<SocketAddr>() {
                self.bootstrap_peers.push(addr);
            }
        }

        // Add bootstrap peers to DHT and peer manager
        self.dht.add_bootstrap_peers(self.bootstrap_peers.clone());
        for addr in &self.bootstrap_peers {
            self.peer_manager.add_peer(*addr, format!("bootstrap-{}", addr), true)?;
        }

        // Detect NAT type
        if let Ok(nat_type) = self.nat_traversal.detect_nat_type().await {
            println!("[EnhancedDiscovery] NAT type detected: {:?}", nat_type);
            if nat_type != NATType::None {
                println!("[EnhancedDiscovery] NAT traversal recommendations:");
                for rec in self.nat_traversal.get_traversal_recommendations() {
                    println!("  - {}", rec);
                }
            }
        }

        // Start DHT discovery
        if let Err(e) = self.dht.start_discovery().await {
            println!("[EnhancedDiscovery] DHT discovery failed: {}", e);
        }

        self.discovery_running = true;
        self.last_discovery = Some(Instant::now());

        // Start background discovery tasks
        self.start_background_tasks().await;

        Ok(())
    }

    /// Start background discovery tasks
    async fn start_background_tasks(&mut self) {
        let mut discovery_interval = tokio::time::interval(self.discovery_interval);
        let mut nat_detection_interval = tokio::time::interval(Duration::from_secs(3600)); // 1 hour
        let mut dht_refresh_interval = tokio::time::interval(Duration::from_secs(1800)); // 30 minutes
        let mut peer_cleanup_interval = tokio::time::interval(Duration::from_secs(300)); // 5 minutes

        loop {
            tokio::select! {
                _ = discovery_interval.tick() => {
                    if let Err(e) = self.perform_discovery_round().await {
                        println!("[EnhancedDiscovery] Discovery round failed: {}", e);
                    }
                }
                _ = nat_detection_interval.tick() => {
                    if let Err(e) = self.nat_traversal.force_redetection().await {
                        println!("[EnhancedDiscovery] NAT redetection failed: {}", e);
                    }
                }
                _ = dht_refresh_interval.tick() => {
                    if let Err(e) = self.dht.refresh_buckets().await {
                        println!("[EnhancedDiscovery] DHT refresh failed: {}", e);
                    }
                }
                _ = peer_cleanup_interval.tick() => {
                    self.peer_manager.cleanup_peers();
                    self.cleanup_peer_cache();
                }
            }
        }
    }

    /// Perform a discovery round
    async fn perform_discovery_round(&mut self) -> Result<()> {
        println!("[EnhancedDiscovery] Performing discovery round...");

        // 1. Query DHT for new peers
        if let Ok(dht_peers) = self.discover_peers_via_dht().await {
            for peer in dht_peers {
                self.add_discovered_peer(peer.address, format!("{:?}", peer.node_id)).await?;
            }
        }

        // 2. Query known peers for their peer lists
        self.query_peers_for_peers().await?;

        // 3. Try to connect to new peers
        self.connect_to_new_peers().await?;

        // 4. Update peer metrics
        self.update_peer_metrics().await?;

        self.last_discovery = Some(Instant::now());
        Ok(())
    }

    /// Discover peers via DHT
    async fn discover_peers_via_dht(&mut self) -> Result<Vec<crate::network::dht_discovery::DHTPeer>> {
        // Generate random target IDs to find diverse peers
        let mut discovered_peers = Vec::new();
        
        for _ in 0..5 {
            let random_target = NodeId::random();
            if let Ok(peers) = self.dht.find_node(&random_target).await {
                discovered_peers.extend(peers);
            }
        }

        Ok(discovered_peers)
    }

    /// Query known peers for their peer lists
    async fn query_peers_for_peers(&mut self) -> Result<()> {
        let best_peers = self.peer_manager.get_best_peers(5);
        
        for peer_addr in best_peers {
            if let Err(e) = self.query_peer_for_peers(peer_addr).await {
                self.peer_manager.record_behavior(peer_addr, PeerBehavior::InvalidBlock);
                println!("[EnhancedDiscovery] Failed to query peer {}: {}", peer_addr, e);
            }
        }
        Ok(())
    }

    /// Query a specific peer for its peer list
    async fn query_peer_for_peers(&self, peer_addr: SocketAddr) -> Result<Vec<SocketAddr>> {
        let timeout_duration = Duration::from_secs(5);
        
        match timeout(timeout_duration, self.connect_and_query_peer(peer_addr)).await {
            Ok(Ok(peers)) => {
                println!("[EnhancedDiscovery] Peer {} returned {} peers", peer_addr, peers.len());
                Ok(peers)
            }
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow!("Query timeout for peer {}", peer_addr)),
        }
    }

    /// Connect to peer and query for peer list
    async fn connect_and_query_peer(&self, peer_addr: SocketAddr) -> Result<Vec<SocketAddr>> {
        let stream = TcpStream::connect(peer_addr).await?;
        let (r, w) = stream.into_split();
        let mut writer = FramedWrite::new(w, LengthDelimitedCodec::new());
        let mut reader = FramedRead::new(r, LengthDelimitedCodec::new());

        // Send ping message
        let ping = Message::Ping { 
            node_id: "enhanced_discovery".to_string() 
        };
        let payload = ping.to_bytes()?;
        writer.send(BytesMut::from(&payload[..]).into()).await?;

        // Wait for response
        if let Some(Ok(frame)) = reader.next().await {
            if let Ok(Message::Pong { .. }) = Message::from_bytes(&frame.freeze()) {
                // Send peer list request
                let peerlist_req = Message::PeerList { peers: vec![] };
                let req_payload = peerlist_req.to_bytes()?;
                writer.send(BytesMut::from(&req_payload[..]).into()).await?;

                // Wait for peer list response
                if let Some(Ok(peer_frame)) = reader.next().await {
                    if let Ok(Message::PeerList { peers }) = Message::from_bytes(&peer_frame.freeze()) {
                        let mut peer_addresses = Vec::new();
                        for peer_str in peers {
                            if let Ok(addr) = peer_str.parse::<SocketAddr>() {
                                peer_addresses.push(addr);
                            }
                        }
                        return Ok(peer_addresses);
                    }
                }
            }
        }

        Err(anyhow!("Failed to get peer list from {}", peer_addr))
    }

    /// Connect to new discovered peers
    async fn connect_to_new_peers(&mut self) -> Result<()> {
        let mut new_peers = Vec::new();
        
        // Get peers from cache that we haven't tried to connect to
        for (addr, cache_entry) in &self.peer_cache {
            if !self.peer_manager.peers.contains_key(addr) && cache_entry.is_reachable {
                new_peers.push((*addr, cache_entry.node_id.clone()));
            }
        }

        // Try to connect to new peers
        for (addr, node_id) in new_peers {
            if let Err(e) = self.peer_manager.add_peer(addr, node_id, false) {
                println!("[EnhancedDiscovery] Failed to add peer {}: {}", addr, e);
                continue;
            }

            // Test connection
            if self.test_peer_connection(addr).await {
                self.peer_manager.update_peer_status(addr, PeerStatus::Connected);
                println!("[EnhancedDiscovery] Successfully connected to peer {}", addr);
            } else {
                self.peer_manager.update_peer_status(addr, PeerStatus::Disconnected);
                self.peer_manager.record_behavior(addr, PeerBehavior::InvalidBlock);
            }
        }

        Ok(())
    }

    /// Test connection to a peer
    async fn test_peer_connection(&self, peer_addr: SocketAddr) -> bool {
        let timeout_duration = Duration::from_secs(3);
        
        match timeout(timeout_duration, TcpStream::connect(peer_addr)).await {
            Ok(Ok(_)) => true,
            _ => false,
        }
    }

    /// Update peer metrics
    async fn update_peer_metrics(&mut self) -> Result<()> {
        let connected_peers: Vec<SocketAddr> = self.peer_manager.peers.iter()
            .filter(|(_, peer)| peer.status == PeerStatus::Connected)
            .map(|(addr, _)| *addr)
            .collect();

        for addr in connected_peers {
            // Measure latency
            if let Ok(latency) = self.measure_peer_latency(addr).await {
                self.peer_manager.update_latency(addr, latency);
            }

            // Update packet loss (simplified)
            let packet_loss = self.estimate_packet_loss(addr).await;
            self.peer_manager.update_packet_loss(addr, packet_loss);
        }
        Ok(())
    }

    /// Measure peer latency
    async fn measure_peer_latency(&self, peer_addr: SocketAddr) -> Result<Duration> {
        let start = Instant::now();
        
        match timeout(Duration::from_secs(2), TcpStream::connect(peer_addr)).await {
            Ok(Ok(_)) => Ok(start.elapsed()),
            _ => Err(anyhow!("Connection failed")),
        }
    }

    /// Estimate packet loss (simplified)
    async fn estimate_packet_loss(&self, _peer_addr: SocketAddr) -> f64 {
        // In a real implementation, you would track actual packet loss
        // For now, return a random value between 0 and 0.1
        use rand::Rng;
        rand::thread_rng().gen_range(0.0, 0.1)
    }

    /// Add a discovered peer to cache
    async fn add_discovered_peer(&mut self, address: SocketAddr, node_id: String) -> Result<()> {
        
        let cache_entry = PeerCacheEntry {
            address,
            node_id: node_id.clone(),
            last_seen: Instant::now(),
            is_reachable: self.test_peer_connection(address).await,
            latency: Duration::from_millis(0),
            services: vec!["blockchain".to_string()],
        };

        self.peer_cache.insert(address, cache_entry);
        self.discovered_peers.insert(address);
        
        Ok(())
    }

    /// Clean up old peer cache entries
    fn cleanup_peer_cache(&mut self) {
        let now = Instant::now();
        let mut to_remove = Vec::new();

        for (addr, entry) in &self.peer_cache {
            if now.duration_since(entry.last_seen) > Duration::from_secs(3600) {
                to_remove.push(*addr);
            }
        }

        for addr in to_remove {
            self.peer_cache.remove(&addr);
        }
    }

    /// Get discovery statistics
    pub fn get_stats(&self) -> DiscoveryStats {
        let dht_stats = self.dht.get_stats();
        let peer_stats = self.peer_manager.get_stats();
        
        DiscoveryStats {
            total_peers_discovered: self.discovered_peers.len(),
            active_peers: peer_stats.connected_peers,
            dht_peers: dht_stats.total_peers,
            bootstrap_peers: self.bootstrap_peers.len(),
            nat_type: self.nat_traversal.nat_type.clone(),
            public_address: self.nat_traversal.get_public_address(),
            discovery_uptime: self.last_discovery
                .map(|last| last.elapsed())
                .unwrap_or_default(),
            last_discovery: self.last_discovery,
        }
    }

    /// Get best peers for connection
    pub fn get_best_peers(&self, count: usize) -> Vec<SocketAddr> {
        self.peer_manager.get_best_peers(count)
    }

    /// Get all discovered peers
    pub fn get_all_peers(&self) -> Vec<SocketAddr> {
        self.discovered_peers.iter().cloned().collect()
    }

    /// Check if discovery is running
    pub fn is_running(&self) -> bool {
        self.discovery_running
    }

    /// Stop discovery
    pub fn stop(&mut self) {
        self.discovery_running = false;
        println!("[EnhancedDiscovery] Discovery stopped");
    }
}

impl Default for EnhancedDiscovery {
    fn default() -> Self {
        Self::new(DiscoveryConfig {
            max_peers: 100,
            discovery_interval: Duration::from_secs(60),
            peer_timeout: Duration::from_secs(10),
            nat_detection_interval: Duration::from_secs(3600),
            dht_refresh_interval: Duration::from_secs(1800),
            enable_nat_traversal: true,
            enable_dht: true,
            enable_peer_scoring: true,
        })
    }
}
