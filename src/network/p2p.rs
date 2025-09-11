use crate::blockchain::Blockchain;
use crate::network::node::Node;
use std::sync::Arc;

#[allow(dead_code)]

// Simulated broadcast (in-memory for demo)
// Note: This is kept for backward compatibility with the old StartNodes command
// The new networking system uses message passing instead
pub fn broadcast(_blockchain: &Blockchain, peer: &Arc<Node>) {
    // For now, just log that we would broadcast to the peer
    println!("Node {} would receive broadcast (new networking system uses message passing)", peer.id);
}