use std::sync::{Arc, Mutex};
use std::thread;
use crate::blockchain::Blockchain;
use crate::network::p2p::broadcast;

#[derive(Clone)]
pub struct Node {
    pub id: u32,
    pub blockchain: Arc<Mutex<Blockchain>>,
}

impl Node {
    pub fn new(id: u32) -> Self {
        Node {
            id,
            blockchain: Arc::new(Mutex::new(Blockchain::new())),
        }
    }

    pub fn start(&self, peers: Vec<Arc<Node>>) {
        let self_clone = self.clone();
        thread::spawn(move || {
            // Simulate mining loop
            loop {
                {
                    let mut bc = self_clone.blockchain.lock().unwrap();
                    bc.mine_pending_transactions(format!("node_{}", self_clone.id));
                }
                // Broadcast new block to peers
                let bc = self_clone.blockchain.lock().unwrap().clone();
                for peer in &peers {
                    broadcast(&bc, peer);
                }
                thread::sleep(std::time::Duration::from_secs(5));  // Simulate block time
            }
        });
    }
}