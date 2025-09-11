#![no_main]

use libfuzzer_sys::fuzz_target;
use raziqon_blockchain::network::message::Message;
use arbitrary::Arbitrary;

#[derive(Arbitrary, Debug)]
struct FuzzMessage {
    message_type: u8,
    node_id: String,
    payload: Vec<u8>,
}

fuzz_target!(|input: FuzzMessage| {
    // Create different message types based on fuzz input
    let message = match input.message_type % 6 {
        0 => Message::Ping { 
            node_id: input.node_id 
        },
        1 => Message::Pong { 
            node_id: input.node_id 
        },
        2 => Message::PeerList { 
            peers: vec![input.node_id] 
        },
        3 => Message::TxGossip { 
            tx_hex: hex::encode(&input.payload) 
        },
        4 => Message::BlockGossip { 
            block_hex: hex::encode(&input.payload) 
        },
        _ => Message::Custom { 
            typ: "fuzz".to_string(), 
            payload: String::from_utf8_lossy(&input.payload).to_string() 
        },
    };
    
    // Test serialization (should not panic)
    if let Ok(bytes) = message.to_bytes() {
        // Test deserialization (should not panic)
        let _ = Message::from_bytes(&bytes);
    }
});
