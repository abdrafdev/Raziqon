// Raziqon Encrypted P2P Messaging
// Implements end-to-end encryption for P2P communication

use anyhow::{Result, anyhow};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use ring::{
    aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM},
    rand::{SecureRandom, SystemRandom},
};

/// Encrypted message manager
#[derive(Debug, Clone)]
pub struct EncryptedMessaging {
    /// Local node's key pair
    local_keypair: KeyPair,
    /// Peer public keys
    peer_keys: Arc<RwLock<HashMap<String, PublicKey>>>,
    /// Session keys for each peer
    session_keys: Arc<RwLock<HashMap<String, SessionKey>>>,
    /// Message encryption/decryption
    crypto_manager: CryptoManager,
}

/// Key pair for encryption
#[derive(Debug, Clone)]
pub struct KeyPair {
    /// Private key
    pub private_key: Vec<u8>,
    /// Public key
    pub public_key: Vec<u8>,
    /// Key ID
    pub key_id: String,
}

/// Public key
#[derive(Debug, Clone)]
pub struct PublicKey {
    /// Public key bytes
    pub key_bytes: Vec<u8>,
    /// Key ID
    pub key_id: String,
    /// Key type
    pub key_type: KeyType,
}

/// Key types
#[derive(Debug, Clone, PartialEq)]
pub enum KeyType {
    Ed25519,
    X25519,
    RSA,
}

/// Session key for symmetric encryption
#[derive(Debug, Clone)]
pub struct SessionKey {
    /// Encryption key
    pub encryption_key: Vec<u8>,
    /// Decryption key
    pub decryption_key: Vec<u8>,
    /// Nonce counter
    pub nonce_counter: u64,
    /// Session ID
    pub session_id: String,
    /// Created timestamp
    pub created_at: u64,
}

/// Encrypted message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedMessage {
    /// Message ID
    pub message_id: String,
    /// Sender key ID
    pub sender_key_id: String,
    /// Recipient key ID
    pub recipient_key_id: String,
    /// Encrypted payload
    pub encrypted_payload: Vec<u8>,
    /// Nonce
    pub nonce: Vec<u8>,
    /// Authentication tag
    pub auth_tag: Vec<u8>,
    /// Message type
    pub message_type: MessageType,
    /// Timestamp
    pub timestamp: u64,
}

/// Message types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    /// Key exchange
    KeyExchange,
    /// Session establishment
    SessionEstablishment,
    /// Encrypted data
    EncryptedData,
    /// Heartbeat
    Heartbeat,
    /// Error
    Error,
}

/// Crypto manager
#[derive(Debug, Clone)]
pub struct CryptoManager {
    /// Random number generator
    rng: SystemRandom,
    /// Key derivation function
    kdf: KeyDerivationFunction,
}

/// Key derivation function
#[derive(Debug, Clone)]
pub struct KeyDerivationFunction {
    /// Algorithm
    algorithm: KdfAlgorithm,
}

/// KDF algorithms
#[derive(Debug, Clone, PartialEq)]
pub enum KdfAlgorithm {
    HKDF,
    PBKDF2,
    Argon2,
}

impl EncryptedMessaging {
    pub fn new() -> Result<Self> {
        let local_keypair = Self::generate_keypair()?;
        let crypto_manager = CryptoManager::new()?;

        Ok(Self {
            local_keypair,
            peer_keys: Arc::new(RwLock::new(HashMap::new())),
            session_keys: Arc::new(RwLock::new(HashMap::new())),
            crypto_manager,
        })
    }

    /// Generate key pair
    fn generate_keypair() -> Result<KeyPair> {
        let rng = SystemRandom::new();
        let mut private_key = vec![0u8; 32];
        rng.fill(&mut private_key).map_err(|_| anyhow!("Failed to generate random bytes"))?;

        // Generate public key from private key (simplified)
        let public_key = Self::derive_public_key(&private_key)?;
        let key_id = Self::generate_key_id(&public_key);

        Ok(KeyPair {
            private_key,
            public_key,
            key_id,
        })
    }

    /// Derive public key from private key
    fn derive_public_key(private_key: &[u8]) -> Result<Vec<u8>> {
        // Simplified key derivation
        // In production, use proper cryptographic key derivation
        let mut public_key = private_key.to_vec();
        for i in 0..public_key.len() {
            public_key[i] = public_key[i].wrapping_add(1);
        }
        Ok(public_key)
    }

    /// Generate key ID
    fn generate_key_id(public_key: &[u8]) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(public_key);
        format!("{:x}", hasher.finalize())
    }

    /// Add peer public key
    pub async fn add_peer_key(&self, peer_id: String, public_key: PublicKey) -> Result<()> {
        let mut peer_keys = self.peer_keys.write().await;
        peer_keys.insert(peer_id, public_key);
        Ok(())
    }

    /// Establish encrypted session with peer
    pub async fn establish_session(&self, peer_id: &str) -> Result<String> {
        // Get peer's public key
        let peer_key = {
            let peer_keys = self.peer_keys.read().await;
            peer_keys.get(peer_id).cloned()
                .ok_or_else(|| anyhow!("Peer key not found: {}", peer_id))?
        };

        // Generate session key
        let session_key = self.crypto_manager.generate_session_key()?;
        let session_id = session_key.session_id.clone();

        // Store session key
        {
            let mut session_keys = self.session_keys.write().await;
            session_keys.insert(peer_id.to_string(), session_key);
        }

        // Send key exchange message
        let _key_exchange_msg = self.create_key_exchange_message(&peer_key)?;
        // In production, you'd send this over the network
        println!("🔐 Key exchange message created for peer: {}", peer_id);

        Ok(session_id)
    }

    /// Encrypt message for peer
    pub async fn encrypt_message(
        &self,
        peer_id: &str,
        message_type: MessageType,
        payload: &[u8],
    ) -> Result<EncryptedMessage> {
        // Get session key
        let session_key = {
            let session_keys = self.session_keys.read().await;
            session_keys.get(peer_id).cloned()
                .ok_or_else(|| anyhow!("No session key for peer: {}", peer_id))?
        };

        // Get peer's public key
        let peer_key = {
            let peer_keys = self.peer_keys.read().await;
            peer_keys.get(peer_id).cloned()
                .ok_or_else(|| anyhow!("Peer key not found: {}", peer_id))?
        };

        // Encrypt payload
        let (encrypted_payload, nonce, auth_tag) = self.crypto_manager.encrypt(
            &session_key.encryption_key,
            payload,
        )?;

        // Create encrypted message
        let message = EncryptedMessage {
            message_id: self.generate_message_id(),
            sender_key_id: self.local_keypair.key_id.clone(),
            recipient_key_id: peer_key.key_id,
            encrypted_payload,
            nonce,
            auth_tag,
            message_type,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        };

        Ok(message)
    }

    /// Decrypt message from peer
    pub async fn decrypt_message(
        &self,
        peer_id: &str,
        encrypted_message: &EncryptedMessage,
    ) -> Result<Vec<u8>> {
        // Get session key
        let session_key = {
            let session_keys = self.session_keys.read().await;
            session_keys.get(peer_id).cloned()
                .ok_or_else(|| anyhow!("No session key for peer: {}", peer_id))?
        };

        // Decrypt payload
        let decrypted_payload = self.crypto_manager.decrypt(
            &session_key.decryption_key,
            &encrypted_message.encrypted_payload,
            &encrypted_message.nonce,
            &encrypted_message.auth_tag,
        )?;

        Ok(decrypted_payload)
    }

    /// Send encrypted message
    pub async fn send_encrypted_message(
        &self,
        stream: &mut TcpStream,
        peer_id: &str,
        message_type: MessageType,
        payload: &[u8],
    ) -> Result<()> {
        // Encrypt message
        let encrypted_message = self.encrypt_message(peer_id, message_type, payload).await?;

        // Serialize message
        let serialized = bincode::serialize(&encrypted_message)?;

        // Send message length first
        let length = serialized.len() as u32;
        stream.write_all(&length.to_be_bytes()).await?;

        // Send message
        stream.write_all(&serialized).await?;
        stream.flush().await?;

        Ok(())
    }

    /// Receive encrypted message
    pub async fn receive_encrypted_message(
        &self,
        stream: &mut TcpStream,
        peer_id: &str,
    ) -> Result<(MessageType, Vec<u8>)> {
        // Read message length
        let mut length_bytes = [0u8; 4];
        stream.read_exact(&mut length_bytes).await?;
        let length = u32::from_be_bytes(length_bytes) as usize;

        // Read message
        let mut message_bytes = vec![0u8; length];
        stream.read_exact(&mut message_bytes).await?;

        // Deserialize message
        let encrypted_message: EncryptedMessage = bincode::deserialize(&message_bytes)?;

        // Decrypt message
        let payload = self.decrypt_message(peer_id, &encrypted_message).await?;

        Ok((encrypted_message.message_type, payload))
    }

    /// Create key exchange message
    fn create_key_exchange_message(&self, peer_key: &PublicKey) -> Result<EncryptedMessage> {
        // Create key exchange payload
        let payload = serde_json::to_vec(&serde_json::json!({
            "public_key": self.local_keypair.public_key,
            "key_id": self.local_keypair.key_id,
            "timestamp": SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        }))?;

        // For key exchange, we use the peer's public key directly
        // In production, you'd use proper key agreement protocol
        let (encrypted_payload, nonce, auth_tag) = self.crypto_manager.encrypt_with_public_key(
            &peer_key.key_bytes,
            &payload,
        )?;

        Ok(EncryptedMessage {
            message_id: self.generate_message_id(),
            sender_key_id: self.local_keypair.key_id.clone(),
            recipient_key_id: peer_key.key_id.clone(),
            encrypted_payload,
            nonce,
            auth_tag,
            message_type: MessageType::KeyExchange,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        })
    }

    /// Generate message ID
    fn generate_message_id(&self) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_be_bytes());
        hasher.update(&self.local_keypair.key_id.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Get local public key
    pub fn get_local_public_key(&self) -> PublicKey {
        PublicKey {
            key_bytes: self.local_keypair.public_key.clone(),
            key_id: self.local_keypair.key_id.clone(),
            key_type: KeyType::Ed25519,
        }
    }

    /// Get session statistics
    pub async fn get_session_stats(&self) -> SessionStats {
        let session_keys = self.session_keys.read().await;
        let peer_keys = self.peer_keys.read().await;

        SessionStats {
            total_peers: peer_keys.len(),
            active_sessions: session_keys.len(),
            local_key_id: self.local_keypair.key_id.clone(),
        }
    }
}

impl CryptoManager {
    pub fn new() -> Result<Self> {
        let rng = SystemRandom::new();
        let kdf = KeyDerivationFunction {
            algorithm: KdfAlgorithm::HKDF,
        };

        Ok(Self { rng, kdf })
    }

    /// Generate session key
    pub fn generate_session_key(&self) -> Result<SessionKey> {
        let mut encryption_key = vec![0u8; 32];
        let mut decryption_key = vec![0u8; 32];

        self.rng.fill(&mut encryption_key).map_err(|_| anyhow!("Failed to generate encryption key"))?;
        self.rng.fill(&mut decryption_key).map_err(|_| anyhow!("Failed to generate decryption key"))?;

        let session_id = self.generate_session_id();
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Ok(SessionKey {
            encryption_key,
            decryption_key,
            nonce_counter: 0,
            session_id,
            created_at,
        })
    }

    /// Encrypt data with session key
    pub fn encrypt(&self, key: &[u8], data: &[u8]) -> Result<(Vec<u8>, Vec<u8>, Vec<u8>)> {
        // Generate nonce
        let mut nonce_bytes = vec![0u8; 12];
        self.rng.fill(&mut nonce_bytes).map_err(|_| anyhow!("Failed to generate nonce"))?;
        let nonce = Nonce::try_assume_unique_for_key(&nonce_bytes).map_err(|_| anyhow!("Invalid nonce"))?;

        // Create encryption key
        let unbound_key = UnboundKey::new(&AES_256_GCM, key).map_err(|_| anyhow!("Invalid key"))?;
        let less_safe_key = LessSafeKey::new(unbound_key);

        // Encrypt data
        let mut ciphertext = data.to_vec();
        let auth_tag = less_safe_key.seal_in_place_separate_tag(
            nonce,
            Aad::empty(),
            &mut ciphertext,
        ).map_err(|_| anyhow!("Encryption failed"))?;

        Ok((ciphertext, nonce_bytes, auth_tag.as_ref().to_vec()))
    }

    /// Decrypt data with session key
    pub fn decrypt(
        &self,
        key: &[u8],
        ciphertext: &[u8],
        nonce: &[u8],
        auth_tag: &[u8],
    ) -> Result<Vec<u8>> {
        // Create nonce
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| anyhow!("Invalid nonce"))?;

        // Create decryption key
        let unbound_key = UnboundKey::new(&AES_256_GCM, key).map_err(|_| anyhow!("Invalid key"))?;
        let less_safe_key = LessSafeKey::new(unbound_key);

        // Combine ciphertext and auth tag
        let mut combined = ciphertext.to_vec();
        combined.extend_from_slice(auth_tag);

        // Decrypt data
        let plaintext = less_safe_key.open_in_place(
            nonce,
            Aad::empty(),
            &mut combined,
        ).map_err(|_| anyhow!("Decryption failed"))?;

        Ok(plaintext.to_vec())
    }

    /// Encrypt with public key (simplified)
    pub fn encrypt_with_public_key(
        &self,
        public_key: &[u8],
        data: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>, Vec<u8>)> {
        // Simplified public key encryption
        // In production, use proper public key encryption (RSA, ECIES, etc.)
        let mut encrypted = data.to_vec();
        for (i, byte) in encrypted.iter_mut().enumerate() {
            *byte ^= public_key[i % public_key.len()];
        }

        let mut nonce = vec![0u8; 12];
        self.rng.fill(&mut nonce).map_err(|_| anyhow!("Failed to generate nonce"))?;

        let mut auth_tag = vec![0u8; 16];
        self.rng.fill(&mut auth_tag).map_err(|_| anyhow!("Failed to generate auth tag"))?;

        Ok((encrypted, nonce, auth_tag))
    }

    /// Generate session ID
    fn generate_session_id(&self) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_be_bytes());
        format!("{:x}", hasher.finalize())
    }
}

/// Session statistics
#[derive(Debug, Clone)]
pub struct SessionStats {
    pub total_peers: usize,
    pub active_sessions: usize,
    pub local_key_id: String,
}

impl Default for EncryptedMessaging {
    fn default() -> Self {
        Self::new().expect("Failed to create encrypted messaging")
    }
}
