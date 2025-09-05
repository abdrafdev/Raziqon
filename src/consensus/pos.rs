use crate::blockchain::ledger::Ledger;
use rand::Rng;

// Simplified PoS: Select validator based on stake (balance)
#[allow(dead_code)]
pub fn select_validator(ledger: &Ledger) -> String {
    let mut rng = rand::thread_rng();
    let total_stake: u64 = ledger.balances.values().sum();
    
    if total_stake == 0 {
        return "genesis".to_string();
    }
    
    let random_point = rng.gen_range(0, total_stake);
    let mut stake_cum = 0;
    
    for (addr, bal) in &ledger.balances {
        stake_cum += *bal;
        if random_point < stake_cum {
            return addr.clone();
        }
    }
    "genesis".to_string()  // Fallback
}

// Usage: In mining, check if miner is selected validator