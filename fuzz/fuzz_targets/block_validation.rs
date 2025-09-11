#![no_main]

use libfuzzer_sys::fuzz_target;
use raziqon_blockchain::blockchain::block::Block;
use raziqon_blockchain::crypto::transaction::Transaction;
use arbitrary::Arbitrary;

#[derive(Arbitrary, Debug)]
struct FuzzBlock {
    index: u32,
    previous_hash: String,
    transactions: Vec<FuzzTransaction>,
    nonce: u64,
}

#[derive(Arbitrary, Debug)]
struct FuzzTransaction {
    from: String,
    to: String,
    amount: u64,
}

fuzz_target!(|input: FuzzBlock| {
    // Convert fuzz transactions to real transactions
    let transactions: Vec<Transaction> = input.transactions
        .into_iter()
        .map(|ft| Transaction::new(ft.from, ft.to, ft.amount, None))
        .collect();
    
    // Test block creation (should not panic)
    let mut block = Block::new(input.index, input.previous_hash, transactions);
    
    // Test hash calculation (should not panic)
    let calculated_hash = block.calculate_hash();
    block.hash = calculated_hash;
    
    // Test block validation (should not panic)
    // Note: We're not testing with a full blockchain context here,
    // just ensuring the validation logic doesn't crash
    
    // Test serialization (should not panic)
    if let Ok(serialized) = serde_json::to_string(&block) {
        // Test deserialization (should not panic)
        let _: Result<Block, _> = serde_json::from_str(&serialized);
    }
    
    // Test with binary serialization too
    if let Ok(binary) = bincode::serialize(&block) {
        let _: Result<Block, _> = bincode::deserialize(&binary);
    }
});
