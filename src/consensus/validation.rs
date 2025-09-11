use crate::crypto::transaction::Transaction;
use crate::blockchain::block::Block;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};

#[allow(dead_code)]

/// Unspent Transaction Output (UTXO)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct UTXO {
    pub tx_id: String,
    pub output_index: u32,
    pub amount: u64,
    pub address: String,
}

impl UTXO {
    pub fn new(tx_id: String, output_index: u32, amount: u64, address: String) -> Self {
        Self {
            tx_id,
            output_index,
            amount,
            address,
        }
    }

    /// Create a unique identifier for this UTXO
    pub fn id(&self) -> String {
        format!("{}:{}", self.tx_id, self.output_index)
    }
}

/// Transaction Input (references a UTXO)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TransactionInput {
    pub utxo: UTXO,
    pub signature: String,
}

/// Transaction Output (creates new UTXOs)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TransactionOutput {
    pub amount: u64,
    pub address: String,
}

/// Enhanced Transaction with UTXO model
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UTXOTransaction {
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub fee: u64,
    pub timestamp: u64,
}

impl UTXOTransaction {
    pub fn new(inputs: Vec<TransactionInput>, outputs: Vec<TransactionOutput>, fee: u64) -> Self {
        Self {
            inputs,
            outputs,
            fee,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }

    /// Calculate total input amount
    pub fn input_amount(&self) -> u64 {
        self.inputs.iter().map(|input| input.utxo.amount).sum()
    }

    /// Calculate total output amount
    pub fn output_amount(&self) -> u64 {
        self.outputs.iter().map(|output| output.amount).sum()
    }

    /// Check if transaction is valid (inputs >= outputs + fee)
    pub fn is_valid_amounts(&self) -> bool {
        self.input_amount() >= self.output_amount() + self.fee
    }

    /// Get transaction ID (hash of the transaction)
    pub fn id(&self) -> String {
        use crate::utils::hashing::hash;
        let data = format!("{:?}{:?}{}{}", self.inputs, self.outputs, self.fee, self.timestamp);
        hash(&data)
    }
}

/// UTXO Set for tracking unspent outputs
#[derive(Clone, Debug)]
pub struct UTXOSet {
    pub utxos: HashMap<String, UTXO>, // utxo_id -> UTXO
    pub spent_outputs: HashSet<String>, // utxo_id of spent outputs
}

impl UTXOSet {
    pub fn new() -> Self {
        Self {
            utxos: HashMap::new(),
            spent_outputs: HashSet::new(),
        }
    }

    /// Add a new UTXO to the set
    pub fn add_utxo(&mut self, utxo: UTXO) {
        self.utxos.insert(utxo.id(), utxo);
    }

    /// Remove UTXOs that are being spent
    pub fn spend_utxos(&mut self, utxo_ids: &[String]) {
        for utxo_id in utxo_ids {
            self.utxos.remove(utxo_id);
            self.spent_outputs.insert(utxo_id.clone());
        }
    }

    /// Add new UTXOs from transaction outputs
    pub fn add_outputs(&mut self, tx_id: String, outputs: &[TransactionOutput]) {
        for (index, output) in outputs.iter().enumerate() {
            let utxo = UTXO::new(
                tx_id.clone(),
                index as u32,
                output.amount,
                output.address.clone(),
            );
            self.add_utxo(utxo);
        }
    }

    /// Check if UTXOs exist and are unspent
    pub fn validate_inputs(&self, inputs: &[TransactionInput]) -> Result<()> {
        for input in inputs {
            let utxo_id = input.utxo.id();
            
            // Check if UTXO exists
            if !self.utxos.contains_key(&utxo_id) {
                return Err(anyhow!("UTXO {} does not exist", utxo_id));
            }
            
            // Check if UTXO is already spent
            if self.spent_outputs.contains(&utxo_id) {
                return Err(anyhow!("UTXO {} is already spent", utxo_id));
            }
            
            // Verify the UTXO matches what's in the set
            if let Some(stored_utxo) = self.utxos.get(&utxo_id) {
                if stored_utxo != &input.utxo {
                    return Err(anyhow!("UTXO {} data mismatch", utxo_id));
                }
            }
        }
        Ok(())
    }

    /// Get balance for an address
    pub fn get_balance(&self, address: &str) -> u64 {
        self.utxos
            .values()
            .filter(|utxo| utxo.address == address)
            .map(|utxo| utxo.amount)
            .sum()
    }

    /// Get all UTXOs for an address
    pub fn get_utxos_for_address(&self, address: &str) -> Vec<UTXO> {
        self.utxos
            .values()
            .filter(|utxo| utxo.address == address)
            .cloned()
            .collect()
    }
}

/// Transaction Validator
#[derive(Clone)]
pub struct TransactionValidator {
    pub utxo_set: UTXOSet,
}

impl TransactionValidator {
    pub fn new(utxo_set: UTXOSet) -> Self {
        Self { utxo_set }
    }

    /// Validate a UTXO transaction
    pub fn validate_transaction(&self, tx: &UTXOTransaction) -> Result<()> {
        // 1. Check basic transaction validity
        if !tx.is_valid_amounts() {
            return Err(anyhow!("Invalid transaction amounts: inputs < outputs + fee"));
        }

        // 2. Check for empty inputs/outputs
        if tx.inputs.is_empty() {
            return Err(anyhow!("Transaction has no inputs"));
        }
        if tx.outputs.is_empty() {
            return Err(anyhow!("Transaction has no outputs"));
        }

        // 3. Validate UTXO references
        self.utxo_set.validate_inputs(&tx.inputs)?;

        // 4. Validate signatures
        for input in &tx.inputs {
            self.validate_signature(input)?;
        }

        // 5. Check for duplicate inputs
        let mut input_ids = HashSet::new();
        for input in &tx.inputs {
            let utxo_id = input.utxo.id();
            if input_ids.contains(&utxo_id) {
                return Err(anyhow!("Duplicate input UTXO: {}", utxo_id));
            }
            input_ids.insert(utxo_id);
        }

        // 6. Check for zero amounts
        for output in &tx.outputs {
            if output.amount == 0 {
                return Err(anyhow!("Output amount cannot be zero"));
            }
        }

        Ok(())
    }

    /// Validate signature for a transaction input
    fn validate_signature(&self, input: &TransactionInput) -> Result<()> {
        // Create the message that was signed
        let message = format!("{}{}{}", input.utxo.tx_id, input.utxo.output_index, input.utxo.amount);
        
        // Decode the signature
        let signature_bytes = hex::decode(&input.signature)
            .map_err(|_| anyhow!("Invalid signature format"))?;
        
        // Decode the public key from the address
        let pubkey_bytes = hex::decode(&input.utxo.address)
            .map_err(|_| anyhow!("Invalid address format"))?;
        
        // Verify the signature
        use ed25519_dalek::{PublicKey, Signature, Verifier};
        let pubkey = PublicKey::from_bytes(&pubkey_bytes)
            .map_err(|_| anyhow!("Invalid public key"))?;
        let signature = Signature::from_bytes(&signature_bytes)
            .map_err(|_| anyhow!("Invalid signature"))?;
        
        pubkey.verify(message.as_bytes(), &signature)
            .map_err(|_| anyhow!("Invalid signature"))?;
        
        Ok(())
    }

    /// Update UTXO set after processing a transaction
    pub fn process_transaction(&mut self, tx: &UTXOTransaction) -> Result<()> {
        // Remove spent UTXOs
        let utxo_ids: Vec<String> = tx.inputs.iter().map(|input| input.utxo.id()).collect();
        self.utxo_set.spend_utxos(&utxo_ids);
        
        // Add new UTXOs from outputs
        self.utxo_set.add_outputs(tx.id(), &tx.outputs);
        
        Ok(())
    }
}

/// Block Validator
pub struct BlockValidator {
    transaction_validator: TransactionValidator,
}

impl BlockValidator {
    pub fn new(transaction_validator: TransactionValidator) -> Self {
        Self { transaction_validator }
    }

    /// Validate a block
    pub fn validate_block(&self, block: &Block) -> Result<()> {
        // 1. Validate block structure
        if block.hash != block.calculate_hash() {
            return Err(anyhow!("Invalid block hash"));
        }

        // 2. Check block size limits
        if block.transactions.len() > 1000 {
            return Err(anyhow!("Block has too many transactions"));
        }

        // 3. Validate timestamp (not too far in future)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if block.timestamp > now + 3600 {
            return Err(anyhow!("Block timestamp too far in future"));
        }

        // 4. Validate each transaction in the block
        for tx in &block.transactions {
            self.validate_legacy_transaction(tx)?;
        }

        Ok(())
    }

    /// Validate legacy transaction format (for backward compatibility)
    fn validate_legacy_transaction(&self, tx: &Transaction) -> Result<()> {
        // Basic validation
        if tx.amount == 0 {
            return Err(anyhow!("Transaction amount cannot be zero"));
        }

        if tx.from.is_empty() || tx.to.is_empty() {
            return Err(anyhow!("Transaction addresses cannot be empty"));
        }

        // Validate signature if present
        if let Some(_signature) = &tx.signature {
            if !tx.verify() {
                return Err(anyhow!("Invalid transaction signature"));
            }
        }

        Ok(())
    }
}

/// Security Monitor for tracking malicious behavior
pub struct SecurityMonitor {
    pub malicious_peers: HashSet<String>,
    pub invalid_transaction_count: HashMap<String, u32>,
    pub invalid_block_count: HashMap<String, u32>,
}

impl SecurityMonitor {
    pub fn new() -> Self {
        Self {
            malicious_peers: HashSet::new(),
            invalid_transaction_count: HashMap::new(),
            invalid_block_count: HashMap::new(),
        }
    }

    /// Record invalid transaction from a peer
    pub fn record_invalid_transaction(&mut self, peer_id: &str) {
        *self.invalid_transaction_count.entry(peer_id.to_string()).or_insert(0) += 1;
        
        // Mark as malicious if too many invalid transactions
        if self.invalid_transaction_count.get(peer_id).unwrap_or(&0) > &10 {
            self.malicious_peers.insert(peer_id.to_string());
            println!("[SECURITY] Peer {} marked as malicious due to invalid transactions", peer_id);
        }
    }

    /// Record invalid block from a peer
    pub fn record_invalid_block(&mut self, peer_id: &str) {
        *self.invalid_block_count.entry(peer_id.to_string()).or_insert(0) += 1;
        
        // Mark as malicious if too many invalid blocks
        if self.invalid_block_count.get(peer_id).unwrap_or(&0) > &5 {
            self.malicious_peers.insert(peer_id.to_string());
            println!("[SECURITY] Peer {} marked as malicious due to invalid blocks", peer_id);
        }
    }

    /// Check if a peer is considered malicious
    pub fn is_malicious(&self, peer_id: &str) -> bool {
        self.malicious_peers.contains(peer_id)
    }

    /// Get security statistics
    pub fn get_stats(&self) -> SecurityStats {
        SecurityStats {
            malicious_peers: self.malicious_peers.len(),
            total_invalid_transactions: self.invalid_transaction_count.values().sum(),
            total_invalid_blocks: self.invalid_block_count.values().sum(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecurityStats {
    pub malicious_peers: usize,
    pub total_invalid_transactions: u32,
    pub total_invalid_blocks: u32,
}

impl std::fmt::Display for SecurityStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Security Stats: {} malicious peers, {} invalid txs, {} invalid blocks",
            self.malicious_peers, self.total_invalid_transactions, self.total_invalid_blocks
        )
    }
}
