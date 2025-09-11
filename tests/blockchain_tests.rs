#[cfg(test)]
mod tests {
    use raziqon_blockchain::blockchain::Blockchain;

    #[test]
    fn test_genesis() {
        let bc = Blockchain::new();
        assert_eq!(bc.blocks.len(), 1);
        assert_eq!(bc.ledger.get_balance("Genesis Block: Raziqon Blockchain Starts Here"), 1000000);
    }
}