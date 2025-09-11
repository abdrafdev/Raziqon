use crate::blockchain::block::Block;
use std::thread;
use std::time::Duration;

pub fn mine_block(block: &mut Block, difficulty: usize) {
    block.difficulty = difficulty as u32; // Set the difficulty in the block
    let target = "0".repeat(difficulty);
    println!("Mining block {}... (difficulty: {})", block.index, difficulty);

    while !block.hash.starts_with(&target) {
        block.nonce += 1;
        block.hash = block.calculate_hash();

        // Mining animation/log
        if block.nonce % 1000 == 0 {
            print!(".");
            std::io::Write::flush(&mut std::io::stdout()).unwrap();
            thread::sleep(Duration::from_millis(10));  // Simulate work
        }
    }
    println!("\nMined! Nonce: {}, Hash: {}", block.nonce, block.hash);
}