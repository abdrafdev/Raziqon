use crate::blockchain::Blockchain;
use crate::network::node::Node;
use std::sync::Arc;

// Simulated broadcast (in-memory for demo)
pub fn broadcast(blockchain: &Blockchain, peer: &Arc<Node>) {
    let mut peer_bc = peer.blockchain.lock().unwrap();
    peer_bc.resolve_fork(blockchain);
    println!("Node {} received broadcast and resolved chain.", peer.id);
}