# 🚀 Raziqon Blockchain

A full-featured, portfolio-ready blockchain implementation in Rust, featuring the **RZQ token**. This project demonstrates a complete blockchain ecosystem with Proof-of-Work consensus, Ed25519 cryptographic signatures, and a distributed ledger system.

## 🌟 Features

- **Complete Blockchain Implementation**
  - Genesis block initialization
  - Block mining with Proof-of-Work (PoW)
  - Transaction pool management
  - Chain validation and integrity checks
  - Fork resolution (longest chain rule)

- **Cryptography & Wallets**
  - Ed25519 digital signatures
  - Wallet generation with public/private keypairs
  - Transaction signing and verification
  - Secure address generation

- **RZQ Token System**
  - Native cryptocurrency token (RZQ)
  - Initial supply: 1,000,000 RZQ
  - Mining rewards: 50 RZQ per block
  - Complete ledger with balance tracking
  - Transaction history

- **Consensus Mechanisms**
  - Proof-of-Work (PoW) with adjustable difficulty
  - Proof-of-Stake (PoS) validator selection (experimental)
  - Mining animation and progress tracking

- **Network Simulation**
  - Multi-node support
  - P2P message broadcasting
  - Fork resolution between nodes
  - Distributed consensus

## 📁 Project Structure

```
Raziqon/
├── src/
│   ├── blockchain/        # Core blockchain logic
│   │   ├── block.rs       # Block structure and operations
│   │   ├── chain.rs       # Blockchain management
│   │   └── ledger.rs      # Balance and transaction tracking
│   ├── consensus/         # Consensus mechanisms
│   │   ├── pow.rs         # Proof-of-Work implementation
│   │   └── pos.rs         # Proof-of-Stake (experimental)
│   ├── crypto/            # Cryptographic operations
│   │   ├── wallet.rs      # Wallet management
│   │   └── transaction.rs # Transaction signing/verification
│   ├── network/           # P2P networking
│   │   ├── node.rs        # Node implementation
│   │   └── p2p.rs         # Peer-to-peer messaging
│   ├── utils/             # Utility functions
│   │   ├── hashing.rs     # SHA256 hashing
│   │   └── serialization.rs # JSON serialization
│   ├── config.rs          # Configuration constants
│   └── main.rs            # CLI interface
├── examples/              # Example scripts
│   ├── check_balance.rs   # Balance checking demo
│   ├── mining_demo.rs     # Mining demonstration
│   └── transaction_demo.rs # Transaction examples
├── tests/                 # Unit tests
└── Cargo.toml            # Project dependencies
```

## 🛠️ Installation

### Prerequisites
- Rust 1.70 or higher
- Cargo (comes with Rust)

### Setup

1. Clone the repository:
```bash
git clone https://github.com/yourusername/raziqon-blockchain.git
cd raziqon-blockchain
```

2. Build the project:
```bash
cargo build --release
```

3. Run tests:
```bash
cargo test
```

## 🚀 Quick Start

### CLI Usage

The blockchain provides a comprehensive CLI interface:

```bash
# Create a new wallet
cargo run -- create-wallet

# Send RZQ tokens
cargo run -- send --from <address> --to <address> --amount 100

# Mine a block
cargo run -- mine

# Check balance
cargo run -- balance --address <address>

# View transaction history
cargo run -- history --address <address>

# Print the entire blockchain
cargo run -- print-chain

# Start multiple nodes (P2P simulation)
cargo run -- start-nodes --count 3
```

### Run Examples

```bash
# Balance checking demo
cargo run --example check_balance

# Mining demonstration
cargo run --example mining_demo

# Transaction demo
cargo run --example transaction_demo
```

## 💡 Code Examples

### Creating a Wallet
```rust
use raziqon_blockchain::crypto::Wallet;

let wallet = Wallet::new();
println!("Address: {}", wallet.address);
```

### Sending a Transaction
```rust
use raziqon_blockchain::crypto::Transaction;

let mut tx = Transaction::new(
    sender_address,
    recipient_address,
    amount,
    None
);
tx.sign(&wallet);
blockchain.add_transaction(tx);
```

### Mining a Block
```rust
blockchain.mine_pending_transactions(miner_address);
```

### Checking Balance
```rust
let balance = blockchain.ledger.get_balance(&address);
println!("Balance: {} RZQ", balance);
```

## 🔧 Configuration

Key configuration constants in `src/config.rs`:

- `GENESIS_REWARD`: Initial token supply (1,000,000 RZQ)
- `DIFFICULTY`: Mining difficulty (default: 4)
- `BLOCK_REWARD`: Mining reward (50 RZQ)
- `TOKEN_SYMBOL`: "RZQ"

## 🧪 Testing

Run the comprehensive test suite:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_genesis_block
```

## 📊 Blockchain Features Demonstration

### 1. Genesis Block
- Automatically created with initial RZQ supply
- Serves as the foundation of the blockchain

### 2. Mining Process
- Proof-of-Work with configurable difficulty
- Visual mining progress indicator
- Automatic reward distribution

### 3. Transaction Validation
- Ed25519 signature verification
- Balance checking before transfers
- Transaction pool management

### 4. Ledger Management
- Real-time balance updates
- Complete transaction history
- Efficient balance queries

### 5. Network Consensus
- Fork resolution using longest chain rule
- Multi-node synchronization
- Broadcast mechanism for new blocks

## 🎯 Portfolio Highlights

This project demonstrates:

- **Advanced Rust Programming**: Ownership, borrowing, lifetimes, and trait implementations
- **Cryptography**: Digital signatures, hashing, and key management
- **Distributed Systems**: Consensus mechanisms, P2P networking, and synchronization
- **Data Structures**: Merkle trees (via block hashing), linked lists (blockchain)
- **Software Architecture**: Modular design, separation of concerns, clean interfaces

## 🚀 Future Enhancements

Potential improvements for the project:

- [ ] Smart contract support
- [ ] Web API (REST/GraphQL)
- [ ] Web interface with real-time updates
- [ ] Merkle tree for transactions
- [ ] Database persistence (RocksDB/SQLite)
- [ ] Network protocol over TCP/UDP
- [ ] Mining pool support
- [ ] Wallet import/export
- [ ] Transaction fees
- [ ] Block explorer

## 🤝 Contributing

Contributions are welcome! Please feel free to submit pull requests or open issues.

## 📄 License

This project is open source and available under the MIT License.

## 👨‍💻 Author

**Your Name**
- GitHub: [@yourusername](https://github.com/yourusername)
- LinkedIn: [Your LinkedIn](https://linkedin.com/in/yourusername)

## 🙏 Acknowledgments

- Inspired by Bitcoin and Ethereum architectures
- Built with Rust's safety and performance guarantees
- Ed25519 cryptography for secure transactions

---

**Note**: This is a demonstration/educational blockchain and should not be used for actual cryptocurrency transactions or financial purposes.
