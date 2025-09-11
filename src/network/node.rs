use crate::network::server::Server;
use crate::network::discovery::Discovery;
use crate::network::message::Message;
use crate::blockchain::persistent::PersistentBlockchain;
use crate::blockchain::secure::SecureBlockchain;
use anyhow::Result;
use std::sync::Arc;
use parking_lot::RwLock;
use tokio::sync::mpsc;
use std::collections::HashSet;
use std::net::SocketAddr;

#[allow(dead_code)]

pub enum BlockchainType {
    None,
    Persistent(Arc<RwLock<PersistentBlockchain>>),
    Secure(Arc<RwLock<SecureBlockchain>>),
}

pub struct Node {
    pub id: String,
    pub bind_addr: String,
    pub peers: Arc<RwLock<HashSet<String>>>, // set of "ip:port"
    pub blockchain: Arc<RwLock<BlockchainType>>,
}

impl Node {
    /// Create a new node without blockchain
    pub fn new(id: String, bind_addr: String) -> Self {
        Self {
            id,
            bind_addr,
            peers: Arc::new(RwLock::new(HashSet::new())),
            blockchain: Arc::new(RwLock::new(BlockchainType::None)),
        }
    }

    /// Create a node with persistent blockchain
    pub fn with_blockchain(id: String, bind_addr: String, blockchain: PersistentBlockchain) -> Self {
        Self {
            id,
            bind_addr,
            peers: Arc::new(RwLock::new(HashSet::new())),
            blockchain: Arc::new(RwLock::new(BlockchainType::Persistent(
                Arc::new(RwLock::new(blockchain))
            ))),
        }
    }

    /// Create a node with secure blockchain
    pub fn with_secure_blockchain(id: String, bind_addr: String, blockchain: SecureBlockchain) -> Self {
        Self {
            id,
            bind_addr,
            peers: Arc::new(RwLock::new(HashSet::new())),
            blockchain: Arc::new(RwLock::new(BlockchainType::Secure(
                Arc::new(RwLock::new(blockchain))
            ))),
        }
    }

    /// Start the node
    pub async fn start(self: Arc<Self>, bootstraps: Vec<String>) -> Result<()> {
        println!("[node] Starting node {} on {}", self.id, self.bind_addr);
        
        // Channel for incoming network messages
        let (incoming_tx, mut incoming_rx) = mpsc::unbounded_channel();

        // Create and run server
        let server = Arc::new(Server::new(self.bind_addr.clone(), incoming_tx));
        let server_clone = server.clone();
        tokio::spawn(async move {
            if let Err(e) = server_clone.run().await {
                eprintln!("[node] Server error: {:?}", e);
            }
        });

        // Run bootstrap discovery if we have bootstrap peers
        if !bootstraps.is_empty() {
            // Clone bootstraps to avoid move issue
            let bootstrap_peers = bootstraps.clone();
            let discovery = Discovery::new(bootstrap_peers);
            let peers_clone = self.peers.clone();
            
            tokio::spawn(async move {
                if let Ok(discovered_peers) = discovery.bootstrap().await {
                    let mut peers = peers_clone.write();
                    for peer in discovered_peers {
                        peers.insert(peer);
                    }
                }
            });
        }

        // Main message loop
        let node_clone = self.clone();
        tokio::spawn(async move {
            while let Some((addr, msg)) = incoming_rx.recv().await {
                node_clone.handle_message(addr, msg).await;
            }
        });

        println!("[node] Node {} started successfully", self.id);
        
        // Keep the node running
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
            
            // Periodic tasks
            self.print_stats().await;
        }
    }

    /// Handle incoming messages
    async fn handle_message(&self, addr: SocketAddr, msg: Message) {
        match msg {
            Message::Ping { node_id } => {
                println!("[node] Ping from {} ({})", node_id, addr);
                // Add to peers
                self.peers.write().insert(addr.to_string());
                
                // Send pong response
                // TODO: Implement response sending
            }
            Message::Pong { node_id } => {
                println!("[node] Pong from {} ({})", node_id, addr);
                self.peers.write().insert(addr.to_string());
            }
            Message::PeerList { peers } => {
                println!("[node] Received peer list from {}: {:?}", addr, peers);
                let mut p = self.peers.write();
                for peer in peers {
                    if peer != self.bind_addr {
                        p.insert(peer);
                    }
                }
            }
            Message::TxGossip { tx_hex } => {
                println!("[node] Received transaction gossip from {}", addr);
                self.handle_transaction_gossip(tx_hex).await;
            }
            Message::BlockGossip { block_hex } => {
                println!("[node] Received block gossip from {}", addr);
                self.handle_block_gossip(block_hex).await;
            }
            Message::Custom { typ, payload } => {
                println!("[node] Custom message type '{}' from {}: {}", typ, addr, payload);
                self.handle_custom_message(typ, payload).await;
            }
        }
    }

    /// Handle transaction gossip
    async fn handle_transaction_gossip(&self, tx_hex: String) {
        let blockchain = self.blockchain.read();
        match &*blockchain {
            BlockchainType::Persistent(_bc) => {
                // TODO: Parse transaction from hex and add to blockchain
                println!("[node] Processing transaction for persistent blockchain: {}", tx_hex);
            }
            BlockchainType::Secure(_bc) => {
                // TODO: Parse transaction from hex and add to secure blockchain
                println!("[node] Processing transaction for secure blockchain: {}", tx_hex);
            }
            BlockchainType::None => {
                println!("[node] No blockchain attached, ignoring transaction");
            }
        }
    }

    /// Handle block gossip
    async fn handle_block_gossip(&self, block_hex: String) {
        let blockchain = self.blockchain.read();
        match &*blockchain {
            BlockchainType::Persistent(_bc) => {
                // TODO: Parse block from hex and validate/add to blockchain
                println!("[node] Processing block for persistent blockchain: {}", block_hex);
            }
            BlockchainType::Secure(_bc) => {
                // TODO: Parse block from hex and validate/add to secure blockchain
                println!("[node] Processing block for secure blockchain: {}", block_hex);
            }
            BlockchainType::None => {
                println!("[node] No blockchain attached, ignoring block");
            }
        }
    }

    /// Handle custom messages
    async fn handle_custom_message(&self, typ: String, payload: String) {
        match typ.as_str() {
            "get_height" => {
                let blockchain = self.blockchain.read();
                let height = match &*blockchain {
                    BlockchainType::Persistent(bc) => {
                        bc.read().get_height().unwrap_or(0)
                    }
                    BlockchainType::Secure(bc) => {
                        bc.read().get_height().unwrap_or(0)
                    }
                    BlockchainType::None => 0,
                };
                println!("[node] Current blockchain height: {}", height);
                // TODO: Send response back
            }
            "sync_request" => {
                println!("[node] Received sync request: {}", payload);
                // TODO: Implement blockchain sync
            }
            _ => {
                println!("[node] Unknown custom message type: {}", typ);
            }
        }
    }

    /// Print node statistics
    async fn print_stats(&self) {
        let peer_count = self.peers.read().len();
        let blockchain = self.blockchain.read();
        
        let (bc_type, height) = match &*blockchain {
            BlockchainType::Persistent(bc) => {
                ("Persistent", bc.read().get_height().unwrap_or(0))
            }
            BlockchainType::Secure(bc) => {
                ("Secure", bc.read().get_height().unwrap_or(0))
            }
            BlockchainType::None => {
                ("None", 0)
            }
        };
        
        println!(
            "[node] Stats - ID: {}, Peers: {}, Blockchain: {}, Height: {}",
            self.id, peer_count, bc_type, height
        );
    }

    /// Broadcast a message to all peers
    pub async fn broadcast(&self, _message: Message) -> Result<()> {
        let peers = self.peers.read().clone();
        for peer in peers {
            // TODO: Send message to peer
            println!("[node] Broadcasting to peer: {}", peer);
        }
        Ok(())
    }

    /// Get current peer count
    pub fn peer_count(&self) -> usize {
        self.peers.read().len()
    }

    /// Check if node is connected to network
    pub fn is_connected(&self) -> bool {
        !self.peers.read().is_empty()
    }
}