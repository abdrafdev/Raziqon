use serde::{Deserialize, Serialize};

/// Basic P2P message envelope used for discovery, ping, and block/tx gossip.
/// Keep the enum small and extend later.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Message {
    Ping { node_id: String },                   // liveness check
    Pong { node_id: String },                   // response
    PeerList { peers: Vec<String> },            // list of "ip:port" strings
    TxGossip { tx_hex: String },                // serialized transaction (placeholder)
    BlockGossip { block_hex: String },          // serialized block (placeholder)
    Custom { typ: String, payload: String },    // future-proof
}

/// Utility to convert to/from bytes using bincode (compact) or serde_json for debugging.
/// We'll use length-prefixed frames on the wire (handled by tokio_util).
impl Message {
    /// Basic message validation
    pub fn validate(&self) -> anyhow::Result<()> {
        match self {
            Message::Ping { node_id } | Message::Pong { node_id } => {
                if node_id.is_empty() || node_id.len() > 128 {
                    return Err(anyhow::anyhow!("Invalid node ID"));
                }
            },
            Message::PeerList { peers } => {
                if peers.len() > 1000 {
                    return Err(anyhow::anyhow!("Too many peers in peer list"));
                }
                for peer in peers {
                    // Basic validation - should be "ip:port" format
                    if !peer.contains(':') || peer.len() > 100 {
                        return Err(anyhow::anyhow!("Invalid peer address format"));
                    }
                }
            },
            Message::TxGossip { tx_hex } => {
                if tx_hex.len() > 10000 {
                    return Err(anyhow::anyhow!("Transaction hex too large"));
                }
                // Validate hex format
                hex::decode(tx_hex).map_err(|_| anyhow::anyhow!("Invalid transaction hex format"))?;
            },
            Message::BlockGossip { block_hex } => {
                if block_hex.len() > 100000 {
                    return Err(anyhow::anyhow!("Block hex too large"));
                }
                // Validate hex format
                hex::decode(block_hex).map_err(|_| anyhow::anyhow!("Invalid block hex format"))?;
            },
            Message::Custom { typ, payload } => {
                if typ.len() > 100 {
                    return Err(anyhow::anyhow!("Custom message type too long"));
                }
                if payload.len() > 10000 {
                    return Err(anyhow::anyhow!("Custom message payload too large"));
                }
            },
        }
        
        Ok(())
    }

    pub fn to_bytes(&self) -> anyhow::Result<Vec<u8>> {
        // Validate before serialization
        self.validate()?;
        
        let v = bincode::serialize(self)?;
        
        // Additional size check after serialization
        if v.len() > 1024 * 1024 {
            return Err(anyhow::anyhow!("Serialized message too large"));
        }
        
        Ok(v)
    }

    pub fn from_bytes(bytes: &[u8]) -> anyhow::Result<Self> {
        // Basic size validation
        if bytes.is_empty() {
            return Err(anyhow::anyhow!("Empty message"));
        }
        
        if bytes.len() > 1024 * 1024 {
            return Err(anyhow::anyhow!("Message too large"));
        }
        
        let msg: Message = bincode::deserialize(bytes)?;
        
        // Validate the deserialized message
        msg.validate()?;
        
        Ok(msg)
    }
}
