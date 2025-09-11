
#[cfg(test)]
mod tests {
    use raziqon_blockchain::blockchain::Blockchain;
    use raziqon_blockchain::{Transaction, Wallet};
    use raziqon_blockchain::config::BLOCK_REWARD;

    #[test]
    fn test_genesis_block() {
        let blockchain = Blockchain::new();
        assert_eq!(blockchain.blocks.len(), 1);
        assert_eq!(blockchain.blocks[0].index, 0);
        assert_eq!(blockchain.blocks[0].previous_hash, "0");
    }

    #[test]
    fn test_add_transaction() {
        let mut blockchain = Blockchain::new();
        
        // Test unsigned transaction from regular address (should be rejected)
        let unsigned_tx = Transaction::new(
            "alice".to_string(),
            "bob".to_string(),
            10,
            None
        );
        blockchain.add_transaction(unsigned_tx);
        assert_eq!(blockchain.transaction_pool.len(), 0); // Should not be added
        
        // Test transaction from genesis (should be accepted even unsigned)
        let genesis_tx = Transaction::new(
            "genesis".to_string(),
            "bob".to_string(),
            10,
            None
        );
        blockchain.add_transaction(genesis_tx);
        assert_eq!(blockchain.transaction_pool.len(), 1); // Should be added
        
        // Test signed transaction from regular wallet
        let wallet = Wallet::new();
        let mut signed_tx = Transaction::new(
            wallet.address.clone(),
            "bob".to_string(),
            10,
            None
        );
        signed_tx.sign(&wallet);
        blockchain.add_transaction(signed_tx);
        assert_eq!(blockchain.transaction_pool.len(), 2); // Should be added
    }

    #[test]
    fn test_mine_block() {
        let mut blockchain = Blockchain::new();
        
        // Add a transaction
        let tx = Transaction::new(
            "alice".to_string(),
            "bob".to_string(),
            10,
            None
        );
        blockchain.add_transaction(tx);
        
        // Mine block
        blockchain.mine_pending_transactions("miner".to_string());
        
        assert_eq!(blockchain.blocks.len(), 2);
        assert_eq!(blockchain.transaction_pool.len(), 0);
    }

    #[test]
    fn test_block_validation() {
        let mut blockchain = Blockchain::new();
        
        blockchain.mine_pending_transactions("miner".to_string());
        
        let last_block = blockchain.blocks.last().unwrap();
        assert!(blockchain.validate_block(last_block));
    }

    #[test]
    fn test_ledger_balance() {
        let mut blockchain = Blockchain::new();
        
        // Genesis has initial funds (the recipient of the genesis transaction)
        let genesis_balance = blockchain.ledger.get_balance("Genesis Block: Raziqon Blockchain Starts Here");
        assert_eq!(genesis_balance, 1000000);
        
        // Transfer from genesis to alice
        let tx = Transaction::new(
            "Genesis Block: Raziqon Blockchain Starts Here".to_string(),
            "alice".to_string(),
            100,
            None
        );
        blockchain.add_transaction(tx);
        blockchain.mine_pending_transactions("miner".to_string());
        
        // Check that alice got the funds
        assert_eq!(blockchain.ledger.get_balance("alice"), 100);
        // Genesis balance remains unchanged (genesis has infinite funds)
        assert_eq!(blockchain.ledger.get_balance("Genesis Block: Raziqon Blockchain Starts Here"), 1000000);
    }

    #[test]
    fn test_transaction_signature() {
        let wallet = Wallet::new();
        let mut tx = Transaction::new(
            wallet.address.clone(),
            "recipient".to_string(),
            50,
            None
        );
        
        // Unsigned transaction should not verify
        assert!(!tx.verify());
        
        // Sign the transaction
        tx.sign(&wallet);
        
        // Signed transaction should verify
        assert!(tx.verify());
    }

    #[test]
    fn test_chain_integrity() {
        let mut blockchain = Blockchain::new();
        
        // Add and mine multiple blocks
        for i in 0..3 {
            let tx = Transaction::new(
                "alice".to_string(),
                format!("bob{}", i),
                10,
                None
            );
            blockchain.add_transaction(tx);
            blockchain.mine_pending_transactions("miner".to_string());
        }
        
        // Verify chain integrity
        for i in 1..blockchain.blocks.len() {
            let current = &blockchain.blocks[i];
            let previous = &blockchain.blocks[i - 1];
            
            assert_eq!(current.previous_hash, previous.hash);
            assert_eq!(current.hash, current.calculate_hash());
        }
    }

    #[test]
    fn test_mining_reward() {
        let mut blockchain = Blockchain::new();
        let miner_address = "miner123".to_string();
        
        // Mine a block
        blockchain.mine_pending_transactions(miner_address.clone());
        
        // Check miner received reward
        let miner_balance = blockchain.ledger.get_balance(&miner_address);
        assert_eq!(miner_balance, 50); // BLOCK_REWARD from config
    }

    #[test]
    fn test_transaction_history() {
        let mut blockchain = Blockchain::new();
        
        // Create multiple transactions for alice
        for i in 0..3 {
            let tx = Transaction::new(
                "genesis".to_string(),
                "alice".to_string(),
                100 * (i + 1),
                None
            );
            blockchain.add_transaction(tx);
        }
        
        blockchain.mine_pending_transactions("miner".to_string());
        
        let history = blockchain.ledger.get_history("alice");
        assert_eq!(history.len(), 3);
    }

    #[test]
    fn test_fork_resolution() {
        let mut chain1 = Blockchain::new();
        let mut chain2 = Blockchain::new();
        
        // Make chain2 longer
        for i in 0..3 {
            chain2.mine_pending_transactions(format!("miner{}", i));
        }
        
        let original_length = chain1.blocks.len();
        let chain2_len = chain2.blocks.len();
        chain1.resolve_fork(&[chain2]);
        
        // chain1 should adopt chain2's blocks
        assert_eq!(chain1.blocks.len(), chain2_len);
        assert!(chain1.blocks.len() > original_length);
    }
}
