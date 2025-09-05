// Example: Check wallet balance in the Raziqon blockchain

use raziqon_blockchain::{Blockchain, Wallet, Transaction};

fn main() {
    let bc = Blockchain::new();
    println!("Genesis balance: {}", bc.ledger.get_balance("genesis"));
}