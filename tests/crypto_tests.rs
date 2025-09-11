#[cfg(test)]
mod tests {
    use raziqon_blockchain::crypto::wallet::Wallet;
    use raziqon_blockchain::crypto::transaction::Transaction;

    #[test]
    fn test_sign_verify() {
        let wallet = Wallet::new();
        let mut tx = Transaction::new("from".to_string(), "to".to_string(), 10, None);
        tx.sign(&wallet);
        assert!(tx.verify());
    }
}