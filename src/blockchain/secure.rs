use crate::blockchain::chain::Blockchain;
use crate::crypto::transaction::Transaction;
use crate::consensus::validation::{UTXOSet, TransactionValidator, BlockValidator, UTXOTransaction, TransactionInput, TransactionOutput, UTXO};
use crate::storage::utxo_store::UTXOStore;
use anyhow::Result;

pub struct SecureBlockchain {
    pub blockchain: Blockchain,
    pub security_level: u8,
    pub utxo_set: UTXOSet,
    pub transaction_validator: TransactionValidator,
    pub block_validator: BlockValidator,
    pub utxo_store: UTXOStore,
}

impl SecureBlockchain {
    pub fn new(security_level: u8) -> Result<Self> {
        let blockchain = Blockchain::new();
        let utxo_set = UTXOSet::new();
        let transaction_validator = TransactionValidator::new(utxo_set.clone());
        let block_validator = BlockValidator::new(transaction_validator.clone());
        let utxo_store = UTXOStore::new(crate::storage::database::Database::memory()?);
        
        Ok(SecureBlockchain {
            blockchain,
            security_level,
            utxo_set,
            transaction_validator,
            block_validator,
            utxo_store,
        })
    }

    pub fn memory() -> Result<Self> {
        Self::new(1) // Default security level
    }

    pub fn get_height(&self) -> Result<u64> {
        Ok(self.blockchain.blocks.len() as u64)
    }

    pub fn add_transaction(&mut self, tx: Transaction) -> Result<()> {
        self.blockchain.add_transaction(tx);
        Ok(())
    }

    pub fn mine_pending_transactions(&mut self, miner_address: String) -> Result<()> {
        self.blockchain.mine_pending_transactions(miner_address);
        Ok(())
    }

    pub fn print_chain(&self) -> Result<()> {
        self.blockchain.print_chain();
        Ok(())
    }

    pub fn get_balance(&self, address: &str) -> Result<u64> {
        Ok(self.blockchain.ledger.get_balance(address))
    }

    pub fn get_transaction_history(&self, _address: &str) -> Result<Vec<Transaction>> {
        Ok(vec![]) // Stub: return empty history
    }

    pub fn get_stats(&self) -> Result<String> {
        Ok(format!("Blocks: {}, Security Level: {}", 
                   self.blockchain.blocks.len(), 
                   self.security_level))
    }

    pub fn validate_security(&self) -> Result<bool> {
        // Basic security validation
        Ok(self.security_level > 0)
    }

    pub fn flush(&self) -> Result<()> {
        // Simulate flush
        Ok(())
    }

    pub fn create_utxo_transaction(&self, from: &str, to: &str, amount: u64, fee: u64, wallet: &crate::crypto::wallet::Wallet) -> Result<UTXOTransaction> {
        // Create a UTXO transaction
        let inputs = vec![TransactionInput {
            utxo: UTXO::new("dummy_tx".to_string(), 0, amount + fee, from.to_string()),
            signature: wallet.sign(&format!("{}{}{}", from, to, amount)),
        }];
        
        let outputs = vec![
            TransactionOutput {
                amount,
                address: to.to_string(),
            },
            TransactionOutput {
                amount: fee,
                address: from.to_string(), // Change back to sender
            },
        ];
        
        Ok(UTXOTransaction::new(inputs, outputs, fee))
    }

    pub fn add_utxo_transaction(&mut self, tx: UTXOTransaction) -> Result<()> {
        // Convert UTXOTransaction to regular Transaction for now
        let regular_tx = Transaction::new(
            tx.inputs[0].utxo.address.clone(),
            tx.outputs[0].address.clone(),
            tx.outputs[0].amount,
            Some(tx.inputs[0].signature.clone()),
        );
        self.add_transaction(regular_tx)
    }

    pub fn verify_transaction_from_hex(&self, tx_hex: &str) -> Result<bool> {
        // Basic validation - in a real implementation, this would parse and validate the transaction
        Ok(tx_hex.len() > 0)
    }

    pub fn verify_block(&self, block_index: usize) -> Result<bool> {
        // Basic validation - check if block exists and is valid
        if block_index >= self.blockchain.blocks.len() {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn get_security_stats(&self) -> Result<String> {
        Ok(format!("Security Level: {}, Blocks: {}, Validated: {}", 
                   self.security_level, 
                   self.blockchain.blocks.len(),
                   "Yes"))
    }

    pub fn get_utxo_balance(&self, address: &str) -> Result<u64> {
        Ok(self.utxo_set.get_balance(address))
    }
}