# 🚀 Raziqon Blockchain

**Fully Functional Cryptocurrency Built From Scratch in Rust**  

Raziqon Blockchain is a fully working cryptocurrency system featuring its own native token, **RZQ**. It demonstrates all core blockchain concepts, including mining, wallets, ledger management, cryptographic security, and multi-node consensus—all implemented in Rust.

---

## 🎯 Features

### 💰 Cryptocurrency Operations
- **Wallet Creation:** Secure wallets with Ed25519 key pairs  
- **Token Mining:** Earn 50 RZQ per mined block  
- **Transfers:** Send and receive RZQ with cryptographic signatures  
- **Balance Tracking:** Real-time wallet balances  
- **Transaction History:** View all transactions per wallet  

### ⛏️ Mining
- **Proof-of-Work (PoW):** Mine blocks by solving cryptographic puzzles  
- **Adjustable Difficulty:** Currently set to 4 leading zeros  
- **Mining Rewards:** Automatic 50 RZQ per mined block  
- **Visual Feedback:** Animated dots show mining attempts  

### 🔐 Security
- **Ed25519 Signatures:** All transactions are signed and verifiable  
- **SHA-256 Hashing:** Blocks are cryptographically linked  
- **Tamper-Proof:** Any modification invalidates the chain  
- **Transaction Verification:** Prevents double-spending  

### 🌐 Network
- **Multi-Node Support:** Run multiple nodes  
- **P2P Simulation:** Nodes broadcast blocks to peers  
- **Fork Resolution:** Automatically adopts the longest valid chain  
- **Consensus:** Nodes agree on a single valid chain  

### 📊 Ledger Management
- **Genesis Block:** 1,000,000 RZQ initial supply  
- **Complete Balance Tracking:** Monitors all token movements  
- **Transaction Pool:** Pending transactions wait to be mined  

---

## 🔄 How It Works
1. **Genesis Block:** Initializes the blockchain  
2. **Transactions:** Users send and receive RZQ  
3. **Mining:** Validates transactions and adds new blocks  
4. **Consensus:** Nodes agree on the longest valid chain  

---

## 💻 Technical Implementation

| Component | Purpose | Technology |
|-----------|---------|------------|
| Blockchain | Stores all blocks & transactions | Linked list of blocks |
| Wallets | Address generation & signing | Ed25519 keypairs |
| Mining | Secure network & block creation | SHA-256 Proof-of-Work |
| Ledger | Track token balances | HashMap of balances |
| Network | Node communication | P2P simulation |
| Consensus | Agree on valid chain | Longest chain rule |

---

## 🎮 Demo

### 1. Create a Wallet
cargo run -- create-wallet

# 2. Mine a block
cargo run -- mine

# 3. View the blockchain
cargo run -- print-chain

# 4. Check balance
cargo run -- balance -- --address  

# 5. Send tokens (example)
cargo run -- send --from <sender> --to <receiver> --amount 100

# 6. View transaction history
cargo run -- history --address <wallet_address>

# 7. Start multiple nodes
cargo run -- start-nodes --count 3

Tip: Pre-loaded demo wallets are included for instant testing.

📊 Stats

Token Name: RZQ (Raziqon Token)

Initial Supply: 1,000,000 RZQ

Mining Reward: 50 RZQ per block

Block Time: ~500ms – 3s (variable)

Security: Ed25519 signatures + SHA-256 hashing

Consensus: Proof-of-Work (difficulty 4)


