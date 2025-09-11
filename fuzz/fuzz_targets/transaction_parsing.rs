#![no_main]

use libfuzzer_sys::fuzz_target;
use raziqon_blockchain::crypto::transaction::Transaction;
use arbitrary::Arbitrary;

#[derive(Arbitrary, Debug)]
struct FuzzTransaction {
    from: String,
    to: String,
    amount: u64,
    signature: Option<String>,
}

fuzz_target!(|input: FuzzTransaction| {
    // Test transaction creation and validation
    let tx = Transaction::new(
        input.from,
        input.to,
        input.amount,
        input.signature,
    );
    
    // Test verification (should not panic)
    let _ = tx.verify();
    
    // Test serialization (should not panic)
    if let Ok(serialized) = serde_json::to_string(&tx) {
        // Test deserialization (should not panic)
        let _: Result<Transaction, _> = serde_json::from_str(&serialized);
    }
});
