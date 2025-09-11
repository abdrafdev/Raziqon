// Network Security Module
// Implements authentication, replay protection, rate limiting, and DoS protections

use anyhow::Result;
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use sha2::{Sha256, Digest};

/// Network security manager
#[derive(Debug, Clone)]
pub struct NetworkSecurity {
    /// Peer reputation scores
    peer_reputation: Arc<RwLock<HashMap<String, PeerReputation>>>,
    /// Rate limiting for peers
    rate_limits: Arc<RwLock<HashMap<String, RateLimiter>>>,
    /// Connection limits
    connection_limits: Arc<RwLock<ConnectionLimits>>,
    /// Message authentication
    message_auth: Arc<RwLock<MessageAuthenticator>>,
    /// Replay protection
    replay_protection: Arc<RwLock<ReplayProtection>>,
    /// DoS protection
    dos_protection: Arc<RwLock<DoSProtection>>,
    /// Banned peers
    banned_peers: Arc<RwLock<HashMap<String, BanInfo>>>,
    /// Security metrics
    security_metrics: Arc<RwLock<SecurityMetrics>>,
}

/// Peer reputation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerReputation {
    /// Peer address
    pub address: String,
    /// Reputation score (0.0 to 1.0)
    pub score: f64,
    /// Total messages received
    pub messages_received: u64,
    /// Valid messages
    pub valid_messages: u64,
    /// Invalid messages
    pub invalid_messages: u64,
    /// Last activity
    pub last_activity: u64,
    /// Violations
    pub violations: Vec<SecurityViolation>,
    /// Trust level
    pub trust_level: TrustLevel,
}

/// Trust levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TrustLevel {
    Trusted,
    Neutral,
    Suspicious,
    Malicious,
}

/// Security violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityViolation {
    /// Violation type
    pub violation_type: ViolationType,
    /// Timestamp
    pub timestamp: u64,
    /// Severity
    pub severity: ViolationSeverity,
    /// Description
    pub description: String,
}

/// Violation types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ViolationType {
    RateLimitExceeded,
    InvalidMessage,
    ReplayAttack,
    DoSAttack,
    AuthenticationFailure,
    MalformedData,
    UnauthorizedAccess,
}

/// Violation severity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ViolationSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Rate limiter for individual peers
#[derive(Debug, Clone)]
pub struct RateLimiter {
    /// Message count per window
    message_count: VecDeque<Instant>,
    /// Byte count per window
    byte_count: VecDeque<(Instant, usize)>,
    /// Maximum messages per window
    max_messages: usize,
    /// Maximum bytes per window
    max_bytes: usize,
    /// Window duration
    window_duration: Duration,
}

/// Connection limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionLimits {
    /// Maximum connections per IP
    pub max_connections_per_ip: usize,
    /// Maximum total connections
    pub max_total_connections: usize,
    /// Connection timeout
    pub connection_timeout: Duration,
    /// Handshake timeout
    pub handshake_timeout: Duration,
}

/// Message authenticator
#[derive(Debug, Clone)]
pub struct MessageAuthenticator {
    /// Valid message hashes
    valid_hashes: HashMap<String, Instant>,
    /// Message signatures
    signatures: HashMap<String, MessageSignature>,
    /// Authentication keys
    auth_keys: HashMap<String, Vec<u8>>,
}

/// Message signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageSignature {
    /// Message hash
    pub message_hash: String,
    /// Signature
    pub signature: Vec<u8>,
    /// Public key
    pub public_key: Vec<u8>,
    /// Timestamp
    pub timestamp: u64,
}

/// Replay protection
#[derive(Debug, Clone)]
pub struct ReplayProtection {
    /// Message nonces
    nonces: HashMap<String, VecDeque<u64>>,
    /// Maximum nonces per peer
    max_nonces_per_peer: usize,
    /// Nonce window
    nonce_window: Duration,
}

/// DoS protection
#[derive(Debug, Clone)]
pub struct DoSProtection {
    /// Connection attempts per IP
    connection_attempts: HashMap<String, VecDeque<Instant>>,
    /// Maximum connection attempts per window
    max_connection_attempts: usize,
    /// Connection attempt window
    connection_window: Duration,
    /// Automatic ban threshold
    ban_threshold: usize,
}

/// Ban information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BanInfo {
    /// Banned address
    pub address: String,
    /// Ban reason
    pub reason: String,
    /// Ban timestamp
    pub banned_at: u64,
    /// Ban duration
    pub ban_duration: Duration,
    /// Ban type
    pub ban_type: BanType,
}

/// Ban types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BanType {
    Temporary,
    Permanent,
    RateLimit,
    DoSAttack,
    Malicious,
}

/// Security metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityMetrics {
    /// Total violations
    pub total_violations: u64,
    /// Violations by type
    pub violations_by_type: HashMap<String, u64>,
    /// Banned peers count
    pub banned_peers_count: u64,
    /// Active connections
    pub active_connections: u64,
    /// Blocked connections
    pub blocked_connections: u64,
    /// Authentication failures
    pub auth_failures: u64,
    /// Replay attacks detected
    pub replay_attacks: u64,
    /// DoS attacks detected
    pub dos_attacks: u64,
}

impl NetworkSecurity {
    pub fn new() -> Self {
        Self {
            peer_reputation: Arc::new(RwLock::new(HashMap::new())),
            rate_limits: Arc::new(RwLock::new(HashMap::new())),
            connection_limits: Arc::new(RwLock::new(ConnectionLimits::default())),
            message_auth: Arc::new(RwLock::new(MessageAuthenticator::new())),
            replay_protection: Arc::new(RwLock::new(ReplayProtection::new())),
            dos_protection: Arc::new(RwLock::new(DoSProtection::new())),
            banned_peers: Arc::new(RwLock::new(HashMap::new())),
            security_metrics: Arc::new(RwLock::new(SecurityMetrics::new())),
        }
    }

    /// Check if peer is allowed to connect
    pub async fn check_connection_allowed(&self, peer_address: &str) -> Result<bool> {
        // Check if peer is banned
        if self.is_peer_banned(peer_address).await? {
            return Ok(false);
        }

        // Check DoS protection
        if !self.dos_protection.write().await.check_connection_allowed(peer_address).await? {
            self.record_violation(
                peer_address,
                ViolationType::DoSAttack,
                ViolationSeverity::High,
                "Connection attempt rate exceeded".to_string(),
            ).await?;
            return Ok(false);
        }

        // Check connection limits
        let limits = self.connection_limits.read().await;
        // In a real implementation, you would check actual connection counts
        // For now, we'll assume connections are within limits
        drop(limits);

        Ok(true)
    }

    /// Authenticate incoming message
    pub async fn authenticate_message(
        &self,
        peer_address: &str,
        message: &[u8],
        signature: &[u8],
        public_key: &[u8],
    ) -> Result<bool> {
        // Check replay protection
        if !self.check_replay_protection(peer_address, message).await? {
            self.record_violation(
                peer_address,
                ViolationType::ReplayAttack,
                ViolationSeverity::High,
                "Replay attack detected".to_string(),
            ).await?;
            return Ok(false);
        }

        // Verify message signature
        if !self.verify_message_signature(message, signature, public_key).await? {
            self.record_violation(
                peer_address,
                ViolationType::AuthenticationFailure,
                ViolationSeverity::Medium,
                "Message signature verification failed".to_string(),
            ).await?;
            return Ok(false);
        }

        // Check rate limiting
        if !self.check_rate_limit(peer_address, message.len()).await? {
            self.record_violation(
                peer_address,
                ViolationType::RateLimitExceeded,
                ViolationSeverity::Medium,
                "Rate limit exceeded".to_string(),
            ).await?;
            return Ok(false);
        }

        // Update peer reputation
        self.update_peer_reputation(peer_address, true).await?;

        Ok(true)
    }

    /// Check rate limiting for peer
    async fn check_rate_limit(&self, peer_address: &str, message_size: usize) -> Result<bool> {
        let mut rate_limits = self.rate_limits.write().await;
        
        if !rate_limits.contains_key(peer_address) {
            rate_limits.insert(peer_address.to_string(), RateLimiter::new());
        }

        let rate_limiter = rate_limits.get_mut(peer_address).unwrap();
        Ok(rate_limiter.check_rate_limit(message_size))
    }

    /// Check replay protection
    async fn check_replay_protection(&self, peer_address: &str, message: &[u8]) -> Result<bool> {
        let mut replay_protection = self.replay_protection.write().await;
        Ok(replay_protection.check_nonce(peer_address, message))
    }

    /// Verify message signature
    async fn verify_message_signature(
        &self,
        message: &[u8],
        signature: &[u8],
        public_key: &[u8],
    ) -> Result<bool> {
        // In a real implementation, you would use proper cryptographic verification
        // For now, we'll do a simple check
        if signature.len() != 64 || public_key.len() != 32 {
            return Ok(false);
        }

        // Simulate signature verification
        let message_hash = Sha256::digest(message);
        let expected_signature = &message_hash[..32];
        
        Ok(&signature[..32] == expected_signature)
    }

    /// Update peer reputation
    async fn update_peer_reputation(&self, peer_address: &str, message_valid: bool) -> Result<()> {
        let mut reputation_map = self.peer_reputation.write().await;
        
        if !reputation_map.contains_key(peer_address) {
            reputation_map.insert(peer_address.to_string(), PeerReputation::new(peer_address));
        }

        let reputation = reputation_map.get_mut(peer_address).unwrap();
        reputation.update_reputation(message_valid);
        
        Ok(())
    }

    /// Record security violation
    async fn record_violation(
        &self,
        peer_address: &str,
        violation_type: ViolationType,
        severity: ViolationSeverity,
        description: String,
    ) -> Result<()> {
        // Update peer reputation
        let mut reputation_map = self.peer_reputation.write().await;
        
        if !reputation_map.contains_key(peer_address) {
            reputation_map.insert(peer_address.to_string(), PeerReputation::new(peer_address));
        }

        let reputation = reputation_map.get_mut(peer_address).unwrap();
        reputation.add_violation(violation_type.clone(), severity.clone(), description.clone());

        // Update security metrics
        let mut metrics = self.security_metrics.write().await;
        metrics.record_violation(&violation_type);

        // Check if peer should be banned
        if severity == ViolationSeverity::Critical || reputation.score < 0.1 {
            self.ban_peer(peer_address, BanType::Malicious, description.clone()).await?;
        }

        println!("🚨 Security violation: {} - {} ({:?})", 
            peer_address, description, severity);

        Ok(())
    }

    /// Ban peer
    pub async fn ban_peer(&self, peer_address: &str, ban_type: BanType, reason: String) -> Result<()> {
        let mut banned_peers = self.banned_peers.write().await;
        
        let ban_info = BanInfo {
            address: peer_address.to_string(),
            reason: reason.clone(),
            banned_at: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
            ban_duration: match ban_type {
                BanType::Temporary => Duration::from_secs(3600), // 1 hour
                BanType::RateLimit => Duration::from_secs(1800), // 30 minutes
                BanType::DoSAttack => Duration::from_secs(7200), // 2 hours
                BanType::Malicious => Duration::from_secs(86400 * 7), // 7 days
                BanType::Permanent => Duration::from_secs(u64::MAX),
            },
            ban_type,
        };

        banned_peers.insert(peer_address.to_string(), ban_info);
        
        println!("🚫 Peer banned: {} - {}", peer_address, reason);
        Ok(())
    }

    /// Check if peer is banned
    async fn is_peer_banned(&self, peer_address: &str) -> Result<bool> {
        let banned_peers = self.banned_peers.read().await;
        
        if let Some(ban_info) = banned_peers.get(peer_address) {
            let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            let ban_expiry = ban_info.banned_at + ban_info.ban_duration.as_secs();
            
            if now < ban_expiry {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// Get peer reputation
    pub async fn get_peer_reputation(&self, peer_address: &str) -> Result<Option<PeerReputation>> {
        let reputation_map = self.peer_reputation.read().await;
        Ok(reputation_map.get(peer_address).cloned())
    }

    /// Get security metrics
    pub async fn get_security_metrics(&self) -> Result<SecurityMetrics> {
        let metrics = self.security_metrics.read().await;
        Ok(metrics.clone())
    }

    /// Cleanup expired data
    pub async fn cleanup_expired_data(&self) -> Result<()> {
        // Cleanup expired rate limit data
        let mut rate_limits = self.rate_limits.write().await;
        for rate_limiter in rate_limits.values_mut() {
            rate_limiter.cleanup_expired();
        }

        // Cleanup expired replay protection data
        let mut replay_protection = self.replay_protection.write().await;
        replay_protection.cleanup_expired();

        // Cleanup expired bans
        let mut banned_peers = self.banned_peers.write().await;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        banned_peers.retain(|_, ban_info| {
            let ban_expiry = ban_info.banned_at + ban_info.ban_duration.as_secs();
            now < ban_expiry
        });

        println!("🧹 Security data cleanup completed");
        Ok(())
    }
}

impl Default for ConnectionLimits {
    fn default() -> Self {
        Self {
            max_connections_per_ip: 5,
            max_total_connections: 1000,
            connection_timeout: Duration::from_secs(30),
            handshake_timeout: Duration::from_secs(10),
        }
    }
}

impl MessageAuthenticator {
    fn new() -> Self {
        Self {
            valid_hashes: HashMap::new(),
            signatures: HashMap::new(),
            auth_keys: HashMap::new(),
        }
    }
}

impl ReplayProtection {
    fn new() -> Self {
        Self {
            nonces: HashMap::new(),
            max_nonces_per_peer: 1000,
            nonce_window: Duration::from_secs(300), // 5 minutes
        }
    }

    fn check_nonce(&mut self, peer_address: &str, message: &[u8]) -> bool {
        // Extract nonce from message (simplified)
        let nonce = u64::from_le_bytes([
            message[0], message[1], message[2], message[3],
            message[4], message[5], message[6], message[7],
        ]);

        let peer_nonces = self.nonces.entry(peer_address.to_string()).or_insert_with(VecDeque::new);
        
        if peer_nonces.contains(&nonce) {
            return false; // Replay attack
        }

        peer_nonces.push_back(nonce);
        if peer_nonces.len() > self.max_nonces_per_peer {
            peer_nonces.pop_front();
        }

        true
    }

    fn cleanup_expired(&mut self) {
        let now = Instant::now();
        for nonces in self.nonces.values_mut() {
            nonces.retain(|&nonce| {
                // Simplified cleanup - in real implementation, you'd track timestamps
                true
            });
        }
    }
}

impl DoSProtection {
    fn new() -> Self {
        Self {
            connection_attempts: HashMap::new(),
            max_connection_attempts: 10,
            connection_window: Duration::from_secs(60), // 1 minute
            ban_threshold: 20,
        }
    }

    async fn check_connection_allowed(&mut self, peer_address: &str) -> Result<bool> {
        let now = Instant::now();
        let attempts = self.connection_attempts.entry(peer_address.to_string()).or_insert_with(VecDeque::new);
        
        // Remove old attempts
        attempts.retain(|&attempt_time| now.duration_since(attempt_time) < self.connection_window);
        
        if attempts.len() >= self.max_connection_attempts {
            return Ok(false);
        }

        attempts.push_back(now);
        Ok(true)
    }
}

impl RateLimiter {
    fn new() -> Self {
        Self {
            message_count: VecDeque::new(),
            byte_count: VecDeque::new(),
            max_messages: 100, // 100 messages per window
            max_bytes: 1024 * 1024, // 1MB per window
            window_duration: Duration::from_secs(60), // 1 minute
        }
    }

    fn check_rate_limit(&mut self, message_size: usize) -> bool {
        let now = Instant::now();
        
        // Cleanup old entries
        self.message_count.retain(|&time| now.duration_since(time) < self.window_duration);
        self.byte_count.retain(|&(time, _)| now.duration_since(time) < self.window_duration);
        
        // Check message count limit
        if self.message_count.len() >= self.max_messages {
            return false;
        }
        
        // Check byte count limit
        let current_bytes: usize = self.byte_count.iter().map(|(_, size)| size).sum();
        if current_bytes + message_size > self.max_bytes {
            return false;
        }
        
        // Record this message
        self.message_count.push_back(now);
        self.byte_count.push_back((now, message_size));
        
        true
    }

    fn cleanup_expired(&mut self) {
        let now = Instant::now();
        self.message_count.retain(|&time| now.duration_since(time) < self.window_duration);
        self.byte_count.retain(|&(time, _)| now.duration_since(time) < self.window_duration);
    }
}

impl PeerReputation {
    fn new(address: &str) -> Self {
        Self {
            address: address.to_string(),
            score: 1.0,
            messages_received: 0,
            valid_messages: 0,
            invalid_messages: 0,
            last_activity: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            violations: Vec::new(),
            trust_level: TrustLevel::Neutral,
        }
    }

    fn update_reputation(&mut self, message_valid: bool) {
        self.messages_received += 1;
        self.last_activity = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        
        if message_valid {
            self.valid_messages += 1;
            // Increase reputation slightly
            self.score = (self.score + 0.01).min(1.0);
        } else {
            self.invalid_messages += 1;
            // Decrease reputation significantly
            self.score = (self.score - 0.1).max(0.0);
        }
        
        // Update trust level
        self.trust_level = match self.score {
            s if s >= 0.8 => TrustLevel::Trusted,
            s if s >= 0.5 => TrustLevel::Neutral,
            s if s >= 0.2 => TrustLevel::Suspicious,
            _ => TrustLevel::Malicious,
        };
    }

    fn add_violation(&mut self, violation_type: ViolationType, severity: ViolationSeverity, description: String) {
        let violation = SecurityViolation {
            violation_type,
            severity: severity.clone(),
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            description,
        };
        
        self.violations.push(violation);
        
        // Decrease reputation based on severity
        let penalty = match severity {
            ViolationSeverity::Low => 0.05,
            ViolationSeverity::Medium => 0.1,
            ViolationSeverity::High => 0.2,
            ViolationSeverity::Critical => 0.5,
        };
        
        self.score = (self.score - penalty).max(0.0);
    }
}

impl SecurityMetrics {
    fn new() -> Self {
        Self {
            total_violations: 0,
            violations_by_type: HashMap::new(),
            banned_peers_count: 0,
            active_connections: 0,
            blocked_connections: 0,
            auth_failures: 0,
            replay_attacks: 0,
            dos_attacks: 0,
        }
    }

    fn record_violation(&mut self, violation_type: &ViolationType) {
        self.total_violations += 1;
        
        let type_str = format!("{:?}", violation_type);
        *self.violations_by_type.entry(type_str).or_insert(0) += 1;
        
        match violation_type {
            ViolationType::AuthenticationFailure => self.auth_failures += 1,
            ViolationType::ReplayAttack => self.replay_attacks += 1,
            ViolationType::DoSAttack => self.dos_attacks += 1,
            _ => {}
        }
    }
}
