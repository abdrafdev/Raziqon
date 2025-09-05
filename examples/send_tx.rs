use raziqon_blockchain::blockchain::Blockchain;
use raziqon_blockchain::crypto::wallet::Wallet;
use raziqon_blockchain::crypto::transaction::Transaction;

fn main() {
    let mut bc = Blockchain::new();
    let wallet1 = Wallet::new();
    let wallet2 = Wallet::new();

    // Assume wallet1 has balance from genesis/mining
    bc.ledger.balances.insert(wallet1.address.clone(), 100);

    let mut tx = Transaction::new(wallet1.address.clone(), wallet2.address.clone(), 50, None);
    tx.sign(&wallet1);
    bc.add_transaction(tx);
    bc.mine_pending_transactions(wallet1.address.clone());

    println!("Transfer complete. Balance wallet2: {}", bc.ledger.get_balance(&wallet2.address));
}