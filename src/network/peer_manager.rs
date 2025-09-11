use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

#[allow(dead_code)]

/// Peer reputation score (0.0 to 1.0)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ReputationScore(f64);

impl ReputationScore {
    pub fn new(score: f64) -> Self {
        Self(score.clamp(0.0, 1.0))
    }

    pub fn value(&self) -> f64 {
        self.0
    }

    pub fn is_good(&self) -> bool {
        self.0 >= 0.7
    }

    pub fn is_bad(&self) -> bool {
        self.0 <= 0.3
    }

    pub fn is_neutral(&self) -> bool {
        self.0 > 0.3 && self.0 < 0.7
    }
}

/// Peer connection quality metrics
#[derive(Debug, Clone)]
pub struct ConnectionMetrics {
    pub latency: Duration,
    pub packet_loss: f64, // 0.0 to 1.0
    pub bandwidth: u64, // bytes per second
    pub uptime: Duration,
    pub last_seen: Instant,
    pub connection_attempts: u32,
    pub successful_connections: u32,
    pub failed_connections: u32,
}

/// Peer behavior tracking
#[derive(Debug, Clone)]
pub struct BehaviorMetrics {
    pub invalid_blocks: u32,
    pub invalid_transactions: u32,
    pub duplicate_messages: u32,
    pub spam_attempts: u32,
    pub helpful_responses: u32,
    pub total_messages: u32,
    pub last_activity: Instant,
}

/// Peer status
#[derive(Debug, Clone, PartialEq)]
pub enum PeerStatus {
    Connected,
    Connecting,
    Disconnected,
    Blacklisted,
    Whitelisted,
    Suspended,
}

/// Comprehensive peer information
#[derive(Debug, Clone)]
pub struct PeerInfo {
    pub address: SocketAddr,
    pub node_id: String,
    pub status: PeerStatus,
    pub reputation: ReputationScore,
    pub connection_metrics: ConnectionMetrics,
    pub behavior_metrics: BehaviorMetrics,
    pub first_seen: Instant,
    pub last_seen: Instant,
    pub is_bootstrap: bool,
    pub is_trusted: bool,
    pub connection_count: u32,
    pub total_data_sent: u64,
    pub total_data_received: u64,
}

/// Peer management system
pub struct PeerManager {
    pub peers: HashMap<SocketAddr, PeerInfo>,
    pub blacklist: HashSet<SocketAddr>,
    pub whitelist: HashSet<SocketAddr>,
    pub trusted_peers: HashSet<SocketAddr>,
    pub max_peers: usize,
    pub min_reputation: f64,
    pub max_latency: Duration,
    pub max_packet_loss: f64,
    pub blacklist_duration: Duration,
    pub reputation_decay_rate: f64,
    pub last_cleanup: Instant,
}

/// Peer scoring algorithm
pub struct PeerScorer {
    pub weights: ScoringWeights,
    pub decay_factors: DecayFactors,
}

/// Weights for different scoring factors
#[derive(Debug, Clone)]
pub struct ScoringWeights {
    pub latency_weight: f64,
    pub packet_loss_weight: f64,
    pub uptime_weight: f64,
    pub behavior_weight: f64,
    pub data_contribution_weight: f64,
}

/// Decay factors for time-based metrics
#[derive(Debug, Clone)]
pub struct DecayFactors {
    pub behavior_decay: f64, // per hour
    pub connection_decay: f64, // per hour
    pub reputation_decay: f64, // per day
}

impl PeerManager {
    pub fn new() -> Self {
        Self {
            peers: HashMap::new(),
            blacklist: HashSet::new(),
            whitelist: HashSet::new(),
            trusted_peers: HashSet::new(),
            max_peers: 100,
            min_reputation: 0.3,
            max_latency: Duration::from_secs(5),
            max_packet_loss: 0.1, // 10%
            blacklist_duration: Duration::from_secs(3600), // 1 hour
            reputation_decay_rate: 0.01, // 1% per hour
            last_cleanup: Instant::now(),
        }
    }

    /// Add a new peer
    pub fn add_peer(&mut self, address: SocketAddr, node_id: String, is_bootstrap: bool) -> Result<()> {
        if self.blacklist.contains(&address) {
            return Err(anyhow!("Peer {} is blacklisted", address));
        }

        if self.peers.len() >= self.max_peers && !self.whitelist.contains(&address) {
            // Remove worst peer to make room
            self.remove_worst_peer();
        }

        let peer_info = PeerInfo {
            address,
            node_id,
            status: PeerStatus::Connecting,
            reputation: ReputationScore::new(0.5), // Start with neutral reputation
            connection_metrics: ConnectionMetrics {
                latency: Duration::from_millis(0),
                packet_loss: 0.0,
                bandwidth: 0,
                uptime: Duration::from_secs(0),
                last_seen: Instant::now(),
                connection_attempts: 0,
                successful_connections: 0,
                failed_connections: 0,
            },
            behavior_metrics: BehaviorMetrics {
                invalid_blocks: 0,
                invalid_transactions: 0,
                duplicate_messages: 0,
                spam_attempts: 0,
                helpful_responses: 0,
                total_messages: 0,
                last_activity: Instant::now(),
            },
            first_seen: Instant::now(),
            last_seen: Instant::now(),
            is_bootstrap,
            is_trusted: false,
            connection_count: 0,
            total_data_sent: 0,
            total_data_received: 0,
        };

        self.peers.insert(address, peer_info);
        Ok(())
    }

    /// Update peer connection status
    pub fn update_peer_status(&mut self, address: SocketAddr, status: PeerStatus) {
        if let Some(peer) = self.peers.get_mut(&address) {
            peer.status = status.clone();
            peer.last_seen = Instant::now();
            
            match status {
                PeerStatus::Connected => {
                    peer.connection_metrics.successful_connections += 1;
                    peer.connection_count += 1;
                }
                PeerStatus::Disconnected => {
                    peer.connection_metrics.failed_connections += 1;
                }
                _ => {}
            }
        }
    }

    /// Update peer latency
    pub fn update_latency(&mut self, address: SocketAddr, latency: Duration) {
        if let Some(peer) = self.peers.get_mut(&address) {
            peer.connection_metrics.latency = latency;
            peer.last_seen = Instant::now();
        }
    }

    /// Update peer packet loss
    pub fn update_packet_loss(&mut self, address: SocketAddr, packet_loss: f64) {
        if let Some(peer) = self.peers.get_mut(&address) {
            peer.connection_metrics.packet_loss = packet_loss.clamp(0.0, 1.0);
            peer.last_seen = Instant::now();
        }
    }

    /// Record peer behavior
    pub fn record_behavior(&mut self, address: SocketAddr, behavior: PeerBehavior) {
        let mut reputation_change = 0.0;
        
        if let Some(peer) = self.peers.get_mut(&address) {
            match behavior {
                PeerBehavior::InvalidBlock => {
                    peer.behavior_metrics.invalid_blocks += 1;
                    reputation_change = -0.1;
                }
                PeerBehavior::InvalidTransaction => {
                    peer.behavior_metrics.invalid_transactions += 1;
                    reputation_change = -0.05;
                }
                PeerBehavior::DuplicateMessage => {
                    peer.behavior_metrics.duplicate_messages += 1;
                    reputation_change = -0.01;
                }
                PeerBehavior::SpamAttempt => {
                    peer.behavior_metrics.spam_attempts += 1;
                    reputation_change = -0.2;
                }
                PeerBehavior::HelpfulResponse => {
                    peer.behavior_metrics.helpful_responses += 1;
                    reputation_change = 0.05;
                }
                PeerBehavior::ValidMessage => {
                    peer.behavior_metrics.total_messages += 1;
                    // Small positive impact for valid messages
                    reputation_change = 0.001;
                }
            }
            peer.behavior_metrics.last_activity = Instant::now();
        }
        
        // Apply reputation change
        if reputation_change > 0.0 {
            self.increase_reputation(address, reputation_change);
        } else if reputation_change < 0.0 {
            self.decrease_reputation(address, -reputation_change);
        }
    }

    /// Increase peer reputation
    fn increase_reputation(&mut self, address: SocketAddr, amount: f64) {
        if let Some(peer) = self.peers.get_mut(&address) {
            let new_reputation = peer.reputation.value() + amount;
            peer.reputation = ReputationScore::new(new_reputation);
        }
    }

    /// Decrease peer reputation
    fn decrease_reputation(&mut self, address: SocketAddr, amount: f64) {
        if let Some(peer) = self.peers.get_mut(&address) {
            let new_reputation = peer.reputation.value() - amount;
            peer.reputation = ReputationScore::new(new_reputation);
            
            // Auto-blacklist if reputation drops too low
            if peer.reputation.is_bad() && !peer.is_bootstrap {
                self.blacklist_peer(address, "Low reputation");
            }
        }
    }

    /// Blacklist a peer
    pub fn blacklist_peer(&mut self, address: SocketAddr, reason: &str) {
        println!("[PeerManager] Blacklisting peer {}: {}", address, reason);
        self.blacklist.insert(address);
        
        if let Some(peer) = self.peers.get_mut(&address) {
            peer.status = PeerStatus::Blacklisted;
        }
    }

    /// Whitelist a peer
    pub fn whitelist_peer(&mut self, address: SocketAddr) {
        println!("[PeerManager] Whitelisting peer {}", address);
        self.whitelist.insert(address);
        self.blacklist.remove(&address);
    }

    /// Trust a peer
    pub fn trust_peer(&mut self, address: SocketAddr) {
        println!("[PeerManager] Trusting peer {}", address);
        self.trusted_peers.insert(address);
        
        if let Some(peer) = self.peers.get_mut(&address) {
            peer.is_trusted = true;
            peer.reputation = ReputationScore::new(1.0);
        }
    }

    /// Get best peers for connection
    pub fn get_best_peers(&self, count: usize) -> Vec<SocketAddr> {
        let mut peers: Vec<_> = self.peers.values().collect();
        
        // Sort by reputation and connection quality
        peers.sort_by(|a, b| {
            // First by reputation
            b.reputation.partial_cmp(&a.reputation).unwrap()
                // Then by connection quality
                .then_with(|| a.connection_metrics.latency.cmp(&b.connection_metrics.latency))
                .then_with(|| a.connection_metrics.packet_loss.partial_cmp(&b.connection_metrics.packet_loss).unwrap())
        });

        peers.into_iter()
            .filter(|p| p.status == PeerStatus::Connected || p.status == PeerStatus::Connecting)
            .filter(|p| p.reputation.is_good() || p.is_trusted || p.is_bootstrap)
            .take(count)
            .map(|p| p.address)
            .collect()
    }

    /// Get peers to disconnect (worst performers)
    pub fn get_peers_to_disconnect(&self) -> Vec<SocketAddr> {
        self.peers.iter()
            .filter(|(_, peer)| {
                peer.status == PeerStatus::Connected &&
                (peer.reputation.is_bad() || 
                 peer.connection_metrics.latency > self.max_latency ||
                 peer.connection_metrics.packet_loss > self.max_packet_loss)
            })
            .map(|(addr, _)| *addr)
            .collect()
    }

    /// Remove worst peer to make room
    fn remove_worst_peer(&mut self) {
        if let Some((worst_addr, _)) = self.peers.iter()
            .filter(|(_, peer)| !peer.is_bootstrap && !peer.is_trusted)
            .min_by(|(_, a), (_, b)| a.reputation.partial_cmp(&b.reputation).unwrap()) {
            let addr = *worst_addr;
            self.peers.remove(&addr);
            println!("[PeerManager] Removed worst peer: {}", addr);
        }
    }

    /// Clean up old and bad peers
    pub fn cleanup_peers(&mut self) {
        let now = Instant::now();
        let mut to_remove = Vec::new();

        for (addr, peer) in &self.peers {
            // Remove peers that haven't been seen for too long
            if now.duration_since(peer.last_seen) > Duration::from_secs(3600) {
                to_remove.push(*addr);
                continue;
            }

            // Remove peers with very bad reputation
            if peer.reputation.value() < 0.1 && !peer.is_bootstrap {
                to_remove.push(*addr);
                continue;
            }

            // Apply reputation decay
            if now.duration_since(peer.last_seen) > Duration::from_secs(3600) {
                let decay = self.reputation_decay_rate * 
                    now.duration_since(peer.last_seen).as_secs() as f64 / 3600.0;
                let _new_reputation = (peer.reputation.value() - decay).max(0.0);
                // Note: We can't modify here, so we'll do it in a separate pass
            }
        }

        for addr in to_remove {
            self.peers.remove(&addr);
            println!("[PeerManager] Cleaned up peer: {}", addr);
        }

        self.last_cleanup = now;
    }

    /// Get peer statistics
    pub fn get_stats(&self) -> PeerManagerStats {
        let total_peers = self.peers.len();
        let connected_peers = self.peers.values()
            .filter(|p| p.status == PeerStatus::Connected)
            .count();
        let good_reputation = self.peers.values()
            .filter(|p| p.reputation.is_good())
            .count();
        let bad_reputation = self.peers.values()
            .filter(|p| p.reputation.is_bad())
            .count();

        PeerManagerStats {
            total_peers,
            connected_peers,
            good_reputation,
            bad_reputation,
            blacklisted: self.blacklist.len(),
            whitelisted: self.whitelist.len(),
            trusted: self.trusted_peers.len(),
        }
    }

    /// Get peer information
    pub fn get_peer_info(&self, address: SocketAddr) -> Option<&PeerInfo> {
        self.peers.get(&address)
    }

    /// Check if peer is blacklisted
    pub fn is_blacklisted(&self, address: SocketAddr) -> bool {
        self.blacklist.contains(&address)
    }

    /// Check if peer is whitelisted
    pub fn is_whitelisted(&self, address: SocketAddr) -> bool {
        self.whitelist.contains(&address)
    }

    /// Check if peer is trusted
    pub fn is_trusted(&self, address: SocketAddr) -> bool {
        self.trusted_peers.contains(&address)
    }
}

/// Peer behavior types
#[derive(Debug, Clone)]
pub enum PeerBehavior {
    InvalidBlock,
    InvalidTransaction,
    DuplicateMessage,
    SpamAttempt,
    HelpfulResponse,
    ValidMessage,
}

/// Peer manager statistics
#[derive(Debug, Clone)]
pub struct PeerManagerStats {
    pub total_peers: usize,
    pub connected_peers: usize,
    pub good_reputation: usize,
    pub bad_reputation: usize,
    pub blacklisted: usize,
    pub whitelisted: usize,
    pub trusted: usize,
}

impl Default for PeerManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Peer scoring algorithm implementation
impl PeerScorer {
    pub fn new() -> Self {
        Self {
            weights: ScoringWeights {
                latency_weight: 0.2,
                packet_loss_weight: 0.3,
                uptime_weight: 0.2,
                behavior_weight: 0.2,
                data_contribution_weight: 0.1,
            },
            decay_factors: DecayFactors {
                behavior_decay: 0.1, // 10% per hour
                connection_decay: 0.05, // 5% per hour
                reputation_decay: 0.01, // 1% per day
            },
        }
    }

    /// Calculate peer score based on various metrics
    pub fn calculate_score(&self, peer: &PeerInfo) -> f64 {
        let latency_score = self.calculate_latency_score(peer);
        let packet_loss_score = self.calculate_packet_loss_score(peer);
        let uptime_score = self.calculate_uptime_score(peer);
        let behavior_score = self.calculate_behavior_score(peer);
        let data_score = self.calculate_data_contribution_score(peer);

        let total_score = 
            latency_score * self.weights.latency_weight +
            packet_loss_score * self.weights.packet_loss_weight +
            uptime_score * self.weights.uptime_weight +
            behavior_score * self.weights.behavior_weight +
            data_score * self.weights.data_contribution_weight;

        total_score.clamp(0.0, 1.0)
    }

    fn calculate_latency_score(&self, peer: &PeerInfo) -> f64 {
        let latency_ms = peer.connection_metrics.latency.as_millis() as f64;
        if latency_ms == 0.0 {
            1.0
        } else {
            (1000.0 / latency_ms).min(1.0)
        }
    }

    fn calculate_packet_loss_score(&self, peer: &PeerInfo) -> f64 {
        1.0 - peer.connection_metrics.packet_loss
    }

    fn calculate_uptime_score(&self, peer: &PeerInfo) -> f64 {
        let uptime_hours = peer.connection_metrics.uptime.as_secs() as f64 / 3600.0;
        (uptime_hours / 24.0).min(1.0) // Normalize to 24 hours
    }

    fn calculate_behavior_score(&self, peer: &PeerInfo) -> f64 {
        let total_issues = peer.behavior_metrics.invalid_blocks +
                          peer.behavior_metrics.invalid_transactions +
                          peer.behavior_metrics.duplicate_messages +
                          peer.behavior_metrics.spam_attempts;

        let total_positive = peer.behavior_metrics.helpful_responses +
                           peer.behavior_metrics.total_messages;

        if total_positive == 0 {
            return 0.5; // Neutral if no activity
        }

        let ratio = total_positive as f64 / (total_issues + total_positive) as f64;
        ratio.clamp(0.0, 1.0)
    }

    fn calculate_data_contribution_score(&self, peer: &PeerInfo) -> f64 {
        let total_data = peer.total_data_sent + peer.total_data_received;
        if total_data == 0 {
            return 0.5; // Neutral if no data
        }

        // Normalize based on expected data contribution
        let expected_data = 1024 * 1024; // 1MB
        (total_data as f64 / expected_data as f64).min(1.0)
    }
}

impl Default for PeerScorer {
    fn default() -> Self {
        Self::new()
    }
}
