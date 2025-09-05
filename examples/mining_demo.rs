// Example: Mining blocks in the Raziqon blockchain

use raziqon_blockchain::{Blockchain, Transaction, Wallet};
use std::time::Instant;

fn main() {
    println!("\n=== Raziqon Blockchain: Mining Demo ===");
    println!("========================================\n");
    
    // Create blockchain and wallets
    let mut blockchain = Blockchain::new();
    let alice_wallet = Wallet::new();
    let bob_wallet = Wallet::new();
    let miner_wallet = Wallet::new();
    
    println!("Created Wallets:");
    println!("Alice: {}", alice_wallet.address);
    println!("Bob: {}", bob_wallet.address);
    println!("Miner: {}", miner_wallet.address);
    println!();
    
    // Fund Alice's wallet from genesis
    let genesis_to_alice = Transaction::new(
        "genesis".to_string(),
        alice_wallet.address.clone(),
        500,
        None
    );
    blockchain.add_transaction(genesis_to_alice);
    
    // Mine the first block
    println!("Mining Block 1...");
    let start = Instant::now();
    blockchain.mine_pending_transactions(miner_wallet.address.clone());
    let duration = start.elapsed();
    println!("Block mined in {:?}\n", duration);
    
    // Create signed transactions from Alice to Bob
    println!("Creating signed transactions...");
    let mut tx1 = Transaction::new(
        alice_wallet.address.clone(),
        bob_wallet.address.clone(),
        50,
        None
    );
    tx1.sign(&alice_wallet);
    
    let mut tx2 = Transaction::new(
        alice_wallet.address.clone(),
        bob_wallet.address.clone(),
        30,
        None
    );
    tx2.sign(&alice_wallet);
    
    blockchain.add_transaction(tx1);
    blockchain.add_transaction(tx2);
    println!("Added 2 signed transactions to the pool\n");
    
    // Mine the second block
    println!("Mining Block 2...");
    let start = Instant::now();
    blockchain.mine_pending_transactions(miner_wallet.address.clone());
    let duration = start.elapsed();
    println!("Block mined in {:?}\n", duration);
    
    // Print the entire blockchain
    println!("\n=== Complete Blockchain ===");
    blockchain.print_chain();
    
    // Show final balances
    println!("\n=== Final Balances ===");
    println!("Alice: {} RZQ", blockchain.ledger.get_balance(&alice_wallet.address));
    println!("Bob: {} RZQ", blockchain.ledger.get_balance(&bob_wallet.address));
    println!("Miner: {} RZQ (from mining rewards)", blockchain.ledger.get_balance(&miner_wallet.address));
    println!("Genesis: {} RZQ", blockchain.ledger.get_balance("genesis"));
    
    // Validate the chain
    println!("\n=== Chain Validation ===");
    let mut valid = true;
    for i in 1..blockchain.blocks.len() {
        let current = &blockchain.blocks[i];
        let previous = &blockchain.blocks[i - 1];
        
        if current.previous_hash != previous.hash {
            valid = false;
            println!("Block {} has invalid previous hash!", i);
        }
        if current.hash != current.calculate_hash() {
            valid = false;
            println!("Block {} has invalid hash!", i);
        }
    }
    
    if valid {
        println!("✓ Blockchain is valid!");
    } else {
        println!("✗ Blockchain validation failed!");
    }
}
