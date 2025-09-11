// Raziqon Blockchain Library
// Expose public modules and types for external use

pub mod blockchain;
pub mod config;
pub mod consensus;
pub mod crypto;
pub mod metrics;
pub mod monitoring;
pub mod network;
pub mod security;
pub mod smart_contracts;
pub mod storage;
pub mod utils;
pub mod explorer;
pub mod testnet;

// Re-export commonly used types
pub use blockchain::Blockchain;
pub use blockchain::block::Block;
pub use blockchain::ledger::Ledger;
pub use crypto::transaction::Transaction;
pub use crypto::wallet::Wallet;
pub use network::node::Node;
pub use smart_contracts::{VirtualMachine, SmartContract, ContractExecutor, GasMeter, SimpleContractCompiler, EventLogger, InterContractManager, ContractDebugger};
pub use metrics::{BlockchainMetrics, MetricsServer};
pub use explorer::{BlockExplorer, BlockInfo, TransactionInfo, AddressInfo, BlockchainStats};
pub use testnet::{TestnetManager, TestnetConfig, FaucetStatus, TestnetStats};
