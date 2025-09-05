use raziqon_blockchain::blockchain::Blockchain;

fn main() {
    let mut bc = Blockchain::new();
    bc.mine_pending_transactions("miner".to_string());
    bc.print_chain();
}