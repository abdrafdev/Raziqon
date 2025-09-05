use clap::{Parser, Subcommand};
use std::sync::Arc;

// Declare your local modules
mod blockchain;
mod config;
mod consensus;
mod crypto;
mod network;
mod utils;

// Import items from your local modules
use blockchain::Blockchain;
use crypto::wallet::Wallet;
use crypto::transaction::Transaction;
use network::node::Node;
use config::TOKEN_SYMBOL;


#[derive(Parser)]
#[command(name = "raziqon")]
#[command(about = "Raziqon Blockchain CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    CreateWallet,
    Send { from: String, to: String, amount: u64 },
    Mine,
    Balance { address: String },
    History { address: String },
    PrintChain,
    StartNodes { count: u32 },
}

fn main() {
    let cli = Cli::parse();
    let mut blockchain = Blockchain::new();

    match cli.command {
        Commands::CreateWallet => {
            let wallet = Wallet::new();
            println!("New Wallet Address: {}", wallet.address);
        }
        Commands::Send { from, to, amount } => {
            // For demo, assume from is address, and we have a dummy wallet for signing
            let wallet = Wallet::new();  // Replace with real key load
            let mut tx = Transaction::new(from.clone(), to, amount, None);
            tx.sign(&wallet);
            blockchain.add_transaction(tx);
            println!("Transaction added to pool.");
        }
        Commands::Mine => {
            blockchain.mine_pending_transactions("miner_address".to_string());
        }
        Commands::Balance { address } => {
            println!("Balance of {}: {} {}", address, blockchain.ledger.get_balance(&address), TOKEN_SYMBOL);
        }
        Commands::History { address } => {
            let history = blockchain.ledger.get_history(&address);
            for tx in history {
                println!("Tx: {} -> {}: {} {}", tx.from, tx.to, tx.amount, TOKEN_SYMBOL);
            }
        }
        Commands::PrintChain => {
            blockchain.print_chain();
        }
        Commands::StartNodes { count } => {
            let mut nodes = Vec::new();
            for i in 0..count {
                let node = Arc::new(Node::new(i));
                nodes.push(node.clone());
            }
            let nodes_clone = nodes.clone();
            for node in &nodes {
                let peers: Vec<_> = nodes_clone.iter().filter(|n| n.id != node.id).cloned().collect();
                node.start(peers);
            }
            println!("Started {} nodes. Press Ctrl+C to stop.", count);
            std::thread::park();  // Keep running
        }
    }
}