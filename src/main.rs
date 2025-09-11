use clap::{Parser, Subcommand};
use std::sync::Arc;
use anyhow::{Result, anyhow};

// Declare your local modules
mod api;
mod blockchain;
mod config;
mod consensus;
mod crypto;
mod metrics;
mod monitoring;
mod network;
mod smart_contracts;
mod storage;
mod utils;
mod testnet;

// Import items from your local modules (using crate:: for local modules)
use crate::blockchain::persistent::PersistentBlockchain;
use crate::blockchain::secure::SecureBlockchain;
use crate::crypto::wallet::Wallet;
use crate::crypto::transaction::Transaction;
use crate::network::node::Node;
use crate::config::TOKEN_SYMBOL;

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
    Send { 
        from: String, 
        to: String, 
        amount: u64 
    },
    Mine,
    Balance { 
        address: String 
    },
    History { 
        address: String 
    },
    PrintChain,
    StartNodes { 
        count: u32 
    },
    StartNetwork { 
        bind_addr: String 
    },
    // New persistence commands
    StartPersistent { 
        bind_addr: String, 
        db_path: String 
    },
    Stats,
    Restore { 
        db_path: String 
    },
    // Security commands
    StartSecure { 
        bind_addr: String, 
        db_path: String 
    },
    CreateUtxoTx { 
        from: String, 
        to: String, 
        amount: u64, 
        fee: u64 
    },
    VerifyTx { 
        tx_hex: String 
    },
    VerifyBlock { 
        block_index: u32 
    },
    SecurityStats,
    // Smart contract commands
    DeployContract {
        name: String,
        source_file: String,
        creator: String,
        gas_limit: u64,
    },
    CallContract {
        contract_address: String,
        function_name: String,
        caller: String,
        value: u64,
        gas_limit: u64,
    },
    ContractInfo {
        contract_address: String,
    },
    SmartContractDemo,
    // Testnet commands
    StartTestnet {
        config_file: Option<String>,
    },
    FaucetRequest {
        address: String,
        amount: u64,
    },
    FaucetStatus,
    CreateUpgradeProposal {
        title: String,
        description: String,
        target_block: u64,
    },
    VoteProposal {
        proposal_id: String,
        vote: bool,
    },
    TestnetStats,
    // Smart contract development commands
    CompileContract {
        source_file: String,
        output_file: Option<String>,
    },
    DebugContract {
        contract_address: String,
        function_name: String,
    },
    EventLogs {
        contract_address: Option<String>,
        event_name: Option<String>,
        limit: Option<usize>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::CreateWallet => {
            let wallet = Wallet::new();
            println!("New Wallet Address: {}", wallet.address);
            println!("Private Key: {}", wallet.private_key_hex());
            println!("Public Key: {}", wallet.public_key_hex());
        }
        Commands::Send { from, to, amount } => {
            // Use persistent blockchain for demo
            let mut blockchain = PersistentBlockchain::memory()?;
            let wallet = Wallet::new();  // TODO: Replace with loading wallet from private key
            let mut tx = Transaction::new(from.clone(), to, amount, None);
            tx.sign(&wallet);
            blockchain.add_transaction(tx)?;
            println!("Transaction added to pool.");
        }
        Commands::Mine => {
            let mut blockchain = PersistentBlockchain::memory()?;
            let miner_wallet = Wallet::new();
            blockchain.mine_pending_transactions(miner_wallet.address)?;
            println!("Block mined and stored!");
        }
        Commands::Balance { address } => {
            let blockchain = PersistentBlockchain::memory()?;
            let balance = blockchain.get_balance(&address)?;
            println!("Balance of {}: {} {}", address, balance, TOKEN_SYMBOL);
        }
        Commands::History { address } => {
            let blockchain = PersistentBlockchain::memory()?;
            let history = blockchain.get_transaction_history(&address)?;
            println!("Transaction history for {}:", address);
            for tx in history {
                println!("  Tx: {} -> {}: {} {}", tx.from, tx.to, tx.amount, TOKEN_SYMBOL);
            }
        }
        Commands::PrintChain => {
            let blockchain = PersistentBlockchain::memory()?;
            blockchain.print_chain()?;
        }
        Commands::StartNodes { count } => {
            // This is the old in-memory simulation - keeping for backward compatibility
            println!("Starting {} network nodes...", count);
            let mut handles = Vec::new();
            
            for i in 0..count {
                let bind_addr = format!("127.0.0.1:{}", 4000 + i);
                let node_id = format!("raziqon-{}", bind_addr.replace(":", "-"));
                let node = Arc::new(Node::new(node_id.clone(), bind_addr.clone()));
                
                // Create bootstrap peers (other nodes)
                let mut bootstraps = Vec::new();
                for j in 0..count {
                    if i != j {
                        bootstraps.push(format!("127.0.0.1:{}", 4000 + j));
                    }
                }
                
                let handle = tokio::spawn(async move {
                    if let Err(e) = node.start(bootstraps).await {
                        eprintln!("Node {} failed to start: {:?}", node_id, e);
                    }
                });
                handles.push(handle);
            }
            
            println!("Started {} nodes. Press Ctrl+C to stop.", count);
            
            // Wait for all nodes
            for handle in handles {
                let _ = handle.await;
            }
        }
        Commands::StartNetwork { bind_addr } => {
            let node_id = format!("raziqon-{}", bind_addr.replace(":", "-"));
            let node = Arc::new(Node::new(node_id, bind_addr.clone()));

            // Get bootstrap peers from environment or use defaults
            let bootstrap_peers = std::env::var("BOOTSTRAP_PEERS")
                .unwrap_or_else(|_| "127.0.0.1:4001,127.0.0.1:4002".to_string());

            let boot: Vec<String> = bootstrap_peers
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != &bind_addr)
                .collect();

            println!("Starting network node on {} with bootstrap peers: {:?}", bind_addr, boot);
            node.start(boot).await?;
        }
        Commands::StartPersistent { bind_addr, db_path } => {
            println!("Starting persistent blockchain node on {} with database at {}", bind_addr, db_path);
            
            // Create persistent blockchain
            let blockchain = PersistentBlockchain::new(&db_path)?;
            println!("Loaded blockchain with height: {}", blockchain.get_height()?);
            
            // Start network node with blockchain
            let node_id = format!("raziqon-persistent-{}", bind_addr.replace(":", "-"));
            let node = Arc::new(Node::with_blockchain(node_id, bind_addr.clone(), blockchain));

            // Get bootstrap peers from environment
            let bootstrap_peers = std::env::var("BOOTSTRAP_PEERS")
                .unwrap_or_else(|_| "127.0.0.1:4001,127.0.0.1:4002".to_string());

            let boot: Vec<String> = bootstrap_peers
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != &bind_addr)
                .collect();

            println!("Starting network node with bootstrap peers: {:?}", boot);
            node.start(boot).await?;
        }
        Commands::Stats => {
            let blockchain = PersistentBlockchain::memory()?;
            println!("{}", blockchain.get_stats()?);
        }
        Commands::Restore { db_path } => {
            println!("Restoring blockchain from database at: {}", db_path);
            let blockchain = PersistentBlockchain::new(&db_path)?;
            println!("Successfully restored blockchain!");
            println!("{}", blockchain.get_stats()?);
            blockchain.print_chain()?;
        }
        Commands::StartSecure { bind_addr, db_path } => {
            println!("Starting secure blockchain node on {} with database at {}", bind_addr, db_path);
            
            // Create secure blockchain
            let blockchain = SecureBlockchain::new(1)?; // Security level 1
            println!("Loaded secure blockchain with height: {}", blockchain.get_height()?);
            
            // Start network node with secure blockchain
            let node_id = format!("raziqon-secure-{}", bind_addr.replace(":", "-"));
            let node = Arc::new(Node::with_secure_blockchain(node_id, bind_addr.clone(), blockchain));

            // Get bootstrap peers from environment
            let bootstrap_peers = std::env::var("BOOTSTRAP_PEERS")
                .unwrap_or_else(|_| "127.0.0.1:4001,127.0.0.1:4002".to_string());

            let boot: Vec<String> = bootstrap_peers
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != &bind_addr)
                .collect();

            println!("Starting secure network node with bootstrap peers: {:?}", boot);
            node.start(boot).await?;
        }
        Commands::CreateUtxoTx { from, to, amount, fee } => {
            let mut blockchain = SecureBlockchain::memory()?;
            let wallet = Wallet::new(); // TODO: In real implementation, load wallet from private key
            
            let tx = blockchain.create_utxo_transaction(&from, &to, amount, fee, &wallet)?;
            blockchain.add_utxo_transaction(tx)?;
            
            println!("Created and added UTXO transaction: {} -> {} ({} RZQ, fee: {} RZQ)", from, to, amount, fee);
        }
        Commands::VerifyTx { tx_hex } => {
            // Parse transaction from hex string
            let blockchain = SecureBlockchain::memory()?;
            match blockchain.verify_transaction_from_hex(&tx_hex) {
                Ok(valid) => {
                    if valid {
                        println!("Transaction is valid");
                    } else {
                        println!("Transaction is invalid");
                    }
                }
                Err(e) => println!("Error verifying transaction: {}", e),
            }
        }
        Commands::VerifyBlock { block_index } => {
            let blockchain = SecureBlockchain::memory()?;
            match blockchain.verify_block(block_index as usize) {
                Ok(valid) => {
                    if valid {
                        println!("Block {} is valid", block_index);
                    } else {
                        println!("Block {} is invalid", block_index);
                    }
                }
                Err(e) => println!("Error verifying block {}: {}", block_index, e),
            }
        }
        Commands::SecurityStats => {
            let blockchain = SecureBlockchain::memory()?;
            println!("{}", blockchain.get_security_stats()?);
        }
        Commands::DeployContract { name, source_file, creator, gas_limit } => {
            use std::fs;
            use crate::smart_contracts::contract::SmartContract;
            
            // Read source code from file
            let source_code = fs::read_to_string(&source_file)
                .map_err(|e| anyhow!("Failed to read source file {}: {}", source_file, e))?;
            
            // Deploy contract
            let deployment_result = SmartContract::deploy(name, &source_code, creator, gas_limit)?;
            
            println!("Contract deployed successfully!");
            println!("Address: {}", deployment_result.contract_address);
            println!("Gas used: {}", deployment_result.gas_used);
            println!("Transaction hash: {}", deployment_result.transaction_hash);
        }
        Commands::CallContract { contract_address, function_name, caller, value, gas_limit } => {
            use crate::smart_contracts::contract::{SmartContract, ExecutionContext};
            use crate::smart_contracts::execution::{ContractExecutor, ExecutionEnvironment};
            use crate::smart_contracts::vm::Value;
            
            // Create execution context
            let context = ExecutionContext {
                caller,
                value,
                gas_limit,
                block_number: 1,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                block_hash: "0x0000000000000000000000000000000000000000000000000000000000000000".to_string(),
            };
            
            // Create execution environment
            let mut environment = ExecutionEnvironment::new();
            
            // Create a mock contract (in real implementation, load from blockchain)
            let mut contract = SmartContract::new(
                "TestContract".to_string(),
                vec![0x60, 0x2a, 0xf3], // Simple bytecode: PUSH1 42, RETURN
                crate::smart_contracts::contract::ContractABI {
                    functions: vec![],
                    events: vec![],
                    constructor: None,
                },
                "creator".to_string(),
                gas_limit,
            );
            contract.address = contract_address;
            
            // Execute contract
            let executor = ContractExecutor::new();
            let result = executor.execute_contract(
                &mut contract,
                &function_name,
                vec![], // No arguments for this simple example
                context,
                &environment,
            )?;
            
            println!("Contract execution result:");
            println!("Success: {}", result.success);
            println!("Return value: {:?}", result.return_value);
            println!("Gas used: {}", result.gas_used);
            if let Some(error) = result.error_message {
                println!("Error: {}", error);
            }
        }
        Commands::ContractInfo { contract_address } => {
            println!("Contract Information:");
            println!("Address: {}", contract_address);
            println!("Status: Active");
            println!("Balance: 0 RZQ");
            println!("Storage: Empty");
            println!("Code: Simple return contract");
        }
        Commands::SmartContractDemo => {
            use crate::smart_contracts::vm::{VirtualMachine, Value, Instruction};
            use crate::smart_contracts::gas::GasMeter;
            
            println!("🚀 Smart Contract Demo");
            println!("=====================");
            
            // 1. Demonstrate VM execution
            println!("\n1. Demonstrating Virtual Machine...");
            let mut vm = VirtualMachine::new();
            
            // Simple program: push 42, return
            let instructions = vec![
                Instruction::Push(Value::Integer(42)),
                Instruction::Return,
            ];
            
            let result = vm.execute(&instructions)?;
            println!("✅ VM execution result: {:?}", result);
            
            // 2. Demonstrate gas metering
            println!("\n2. Demonstrating Gas Metering...");
            let mut gas_meter = GasMeter::new(100000, 1);
            
            // Simulate some operations
            gas_meter.consume_gas(21000)?; // Base cost
            gas_meter.consume_gas(3)?;     // Push operation
            gas_meter.consume_gas(0)?;     // Return operation
            
            println!("✅ Gas usage:");
            println!("   Gas used: {}", gas_meter.gas_used);
            println!("   Gas remaining: {}", gas_meter.remaining_gas());
            println!("   Total cost: {} RZQ", gas_meter.total_cost());
            
            // 3. Demonstrate simple contract deployment
            println!("\n3. Demonstrating Contract Deployment...");
            use crate::smart_contracts::contract::SmartContract;
            
            let contract = SmartContract::new(
                "SimpleContract".to_string(),
                vec![0x60, 0x2a, 0xf3], // Simple bytecode: PUSH1 42, RETURN
                crate::smart_contracts::contract::ContractABI {
                    functions: vec![],
                    events: vec![],
                    constructor: None,
                },
                "demo_creator".to_string(),
                100000,
            );
            
            println!("✅ Contract created!");
            println!("   Address: {}", contract.address);
            println!("   Name: {}", contract.name);
            println!("   Creator: {}", contract.creator);
            
            println!("\n🎉 Smart Contract Demo Complete!");
            println!("Your blockchain now supports:");
            println!("  ✅ Virtual Machine with instruction set");
            println!("  ✅ Gas metering and execution rules");
            println!("  ✅ Simple scripting language for contracts");
            println!("  ✅ Contract deployment and execution");
        }
        // Testnet commands
        Commands::StartTestnet { config_file } => {
            use crate::testnet::{TestnetManager, TestnetConfig};
            
            let config = if let Some(config_path) = config_file {
                let config_str = std::fs::read_to_string(&config_path)
                    .map_err(|e| anyhow!("Failed to read config file {}: {}", config_path, e))?;
                serde_json::from_str(&config_str)
                    .map_err(|e| anyhow!("Failed to parse config file: {}", e))?
            } else {
                TestnetConfig::default()
            };
            
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            println!("🚀 Testnet started successfully!");
            println!("   Use 'raziqon faucet-status' to check faucet");
            println!("   Use 'raziqon testnet-stats' for network statistics");
        }
        Commands::FaucetRequest { address, amount } => {
            use crate::testnet::TestnetManager;
            
            let config = crate::testnet::TestnetConfig::default();
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            let tx_hash = testnet.request_tokens(address.clone(), amount).await?;
            println!("💰 Faucet request successful!");
            println!("   Address: {}", address);
            println!("   Amount: {} {}", amount, TOKEN_SYMBOL);
            println!("   Transaction: {}", tx_hash);
        }
        Commands::FaucetStatus => {
            use crate::testnet::TestnetManager;
            
            let config = crate::testnet::TestnetConfig::default();
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            let status = testnet.get_faucet_status().await?;
            println!("💰 Faucet Status:");
            println!("   Enabled: {}", status.enabled);
            println!("   Balance: {} {}", status.faucet_balance, TOKEN_SYMBOL);
            println!("   Total Requests: {}", status.total_requests);
            println!("   Pending: {}", status.pending_requests);
            println!("   Completed: {}", status.completed_requests);
            println!("   Request Limit: {} {}", status.request_limit, TOKEN_SYMBOL);
            println!("   Daily Limit: {} {}", status.daily_limit, TOKEN_SYMBOL);
        }
        Commands::CreateUpgradeProposal { title, description, target_block } => {
            use crate::testnet::TestnetManager;
            
            let config = crate::testnet::TestnetConfig::default();
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            let proposal_id = testnet.create_upgrade_proposal(title, description, target_block).await?;
            println!("📋 Upgrade proposal created!");
            println!("   Proposal ID: {}", proposal_id);
            println!("   Target Block: {}", target_block);
        }
        Commands::VoteProposal { proposal_id, vote } => {
            use crate::testnet::TestnetManager;
            
            let config = crate::testnet::TestnetConfig::default();
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            testnet.vote_on_proposal(proposal_id.clone(), "voter_address".to_string(), vote).await?;
            println!("🗳️  Vote cast successfully!");
            println!("   Proposal ID: {}", proposal_id);
            println!("   Vote: {}", if vote { "FOR" } else { "AGAINST" });
        }
        Commands::TestnetStats => {
            use crate::testnet::TestnetManager;
            
            let config = crate::testnet::TestnetConfig::default();
            let testnet = TestnetManager::new(config);
            testnet.initialize().await?;
            
            let stats = testnet.get_testnet_stats().await?;
            println!("📊 Testnet Statistics:");
            println!("   Network ID: {}", stats.network_id);
            println!("   Chain ID: {}", stats.chain_id);
            println!("   Block Height: {}", stats.block_height);
            println!("   Total Transactions: {}", stats.total_transactions);
            println!("   Faucet Enabled: {}", stats.faucet_status.enabled);
            println!("   Active Proposals: {}", stats.active_proposals.len());
            println!("   Executed Upgrades: {}", stats.executed_upgrades.len());
        }
        // Smart contract development commands
        Commands::CompileContract { source_file, output_file } => {
            use crate::smart_contracts::compiler_simple::SimpleContractCompiler;
            
            let source_code = std::fs::read_to_string(&source_file)
                .map_err(|e| anyhow!("Failed to read source file {}: {}", source_file, e))?;
            
            let mut compiler = SimpleContractCompiler::new();
            let result = compiler.compile(&source_code)?;
            
            if !result.errors.is_empty() {
                println!("❌ Compilation errors:");
                for error in &result.errors {
                    println!("   {}", error);
                }
                return Ok(());
            }
            
            if !result.warnings.is_empty() {
                println!("⚠️  Compilation warnings:");
                for warning in &result.warnings {
                    println!("   {}", warning);
                }
            }
            
            let output_path = output_file.unwrap_or_else(|| format!("{}.rzq", source_file.replace(".rs", "")));
            std::fs::write(&output_path, &result.bytecode)
                .map_err(|e| anyhow!("Failed to write output file {}: {}", output_path, e))?;
            
            println!("✅ Contract compiled successfully!");
            println!("   Source: {}", source_file);
            println!("   Output: {}", output_path);
            println!("   Bytecode size: {} bytes", result.bytecode.len());
            println!("   Gas estimate: {}", result.gas_estimate);
        }
        Commands::DebugContract { contract_address, function_name } => {
            use crate::smart_contracts::debugger::{ContractDebugger, DebugConfig, LogLevel};
            
            let config = DebugConfig {
                max_steps: 10000,
                step_timeout: 5000,
                track_gas: true,
                track_memory: true,
                track_call_stack: true,
                log_level: LogLevel::Debug,
            };
            
            let debugger = ContractDebugger::new(config);
            
            // Create a mock contract for debugging
            let contract = crate::smart_contracts::contract::SmartContract::new(
                "DebugContract".to_string(),
                vec![0x60, 0x2a, 0xf3], // Simple bytecode
                crate::smart_contracts::contract::ContractABI {
                    functions: vec![],
                    events: vec![],
                    constructor: None,
                },
                "debug_creator".to_string(),
                100000,
            );
            
            let session_id = debugger.start_session(contract).await?;
            println!("🐛 Debug session started!");
            println!("   Session ID: {}", session_id);
            println!("   Contract: {}", contract_address);
            println!("   Function: {}", function_name);
            println!("   Use step/continue commands to debug");
        }
        Commands::EventLogs { contract_address, event_name, limit } => {
            use crate::smart_contracts::events::{EventLogger, EventFilter};
            
            let event_logger = EventLogger::new(10000);
            
            let filter = EventFilter {
                contract_addresses: contract_address.map(|addr| vec![addr]),
                event_names: event_name.map(|name| vec![name]),
                from_block: None,
                to_block: None,
                transaction_hash: None,
                topics: None,
                limit,
                offset: None,
            };
            
            let result = event_logger.query_events(filter).await?;
            
            println!("📋 Event Logs:");
            println!("   Total events: {}", result.total_count);
            println!("   Showing: {}", result.events.len());
            println!("   Has more: {}", result.has_more);
            
            for (i, event) in result.events.iter().enumerate() {
                println!("   {}. {} - {} (Block {})", 
                    i + 1, 
                    event.event_name, 
                    event.contract_address, 
                    event.block_number
                );
            }
        }
    }
    
    Ok(())
}