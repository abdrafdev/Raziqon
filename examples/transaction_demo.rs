// Example: Sending transactions in the Raziqon blockchain

use raziqon_blockchain::{Blockchain, Wallet, Transaction};

fn main() {
    println!("\n=== Raziqon Blockchain: Transaction Demo ===");
    println!("=============================================\n");
    
    // Create blockchain
    let mut blockchain = Blockchain::new();
    
    // Create wallets
    let alice = Wallet::new();
    let bob = Wallet::new();
    let charlie = Wallet::new();
    
    println!("Created Wallets:");
    println!("Alice: {}", alice.address);
    println!("Bob: {}", bob.address);
    println!("Charlie: {}", charlie.address);
    println!();
    
    // Fund Alice from genesis
    println!("Funding Alice's wallet from genesis...");
    let fund_alice = Transaction::new(
        "genesis".to_string(),
        alice.address.clone(),
        1000,
        None
    );
    blockchain.add_transaction(fund_alice);
    blockchain.mine_pending_transactions("miner1".to_string());
    println!("Alice now has {} RZQ\n", blockchain.ledger.get_balance(&alice.address));
    
    // Alice sends to Bob (signed transaction)
    println!("Alice sending 250 RZQ to Bob...");
    let mut tx1 = Transaction::new(
        alice.address.clone(),
        bob.address.clone(),
        250,
        None
    );
    tx1.sign(&alice);
    
    if tx1.verify() {
        println!("✓ Transaction signature verified");
        blockchain.add_transaction(tx1);
        println!("✓ Transaction added to pool");
    } else {
        println!("✗ Transaction signature invalid!");
    }
    
    // Alice sends to Charlie
    println!("\nAlice sending 150 RZQ to Charlie...");
    let mut tx2 = Transaction::new(
        alice.address.clone(),
        charlie.address.clone(),
        150,
        None
    );
    tx2.sign(&alice);
    
    if tx2.verify() {
        println!("✓ Transaction signature verified");
        blockchain.add_transaction(tx2);
        println!("✓ Transaction added to pool");
    }
    
    // Show pending transactions
    println!("\nPending transactions in pool: {}", blockchain.transaction_pool.len());
    
    // Mine the block
    println!("\nMining block with pending transactions...");
    blockchain.mine_pending_transactions("miner2".to_string());
    
    // Show final balances
    println!("\n=== Final Balances ===");
    println!("Alice: {} RZQ", blockchain.ledger.get_balance(&alice.address));
    println!("Bob: {} RZQ", blockchain.ledger.get_balance(&bob.address));
    println!("Charlie: {} RZQ", blockchain.ledger.get_balance(&charlie.address));
    
    // Attempt invalid transaction (unsigned)
    println!("\n=== Testing Invalid Transaction ===");
    let invalid_tx = Transaction::new(
        alice.address.clone(),
        bob.address.clone(),
        100,
        None  // No signature
    );
    
    if !invalid_tx.verify() {
        println!("✓ Unsigned transaction correctly rejected");
    }
    
    // Show transaction history
    println!("\n=== Transaction History for Bob ===");
    let history = blockchain.ledger.get_history(&bob.address);
    for (i, tx) in history.iter().enumerate() {
        println!("{}. From: {} | Amount: {} RZQ", i + 1, 
            if tx.from == bob.address { "Bob" } else { &tx.from[0..8] },
            tx.amount
        );
    }
    
    // Show blockchain state
    println!("\n=== Blockchain State ===");
    println!("Total blocks: {}", blockchain.blocks.len());
    println!("Pending transactions: {}", blockchain.transaction_pool.len());
    
    // Calculate total RZQ in circulation
    let total_supply: u64 = blockchain.ledger.balances.values().sum();
    println!("Total RZQ in circulation: {}", total_supply);
}
