use crate::blockchain::ledger::Ledger;
use crate::blockchain::block::Block;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;
use anyhow::{Result, anyhow};

/// Consensus mechanism types
#[derive(Debug, Clone, PartialEq)]
pub enum ConsensusType {
    ProofOfWork,
    ProofOfStake,
    ProofOfAuthority,
    Hybrid, // PoW + PoS hybrid
}

/// Leader election system for different consensus mechanisms
#[derive(Clone)]
#[derive(Debug)]
pub struct LeaderElection {
    pub consensus_type: ConsensusType,
    pub min_stake: u64,
    pub max_validators: usize,
    pub validator_history: HashMap<String, u64>, // validator -> last_selected_time
    pub cooldown_period: u64, // seconds between selections for same validator
}

impl LeaderElection {
    pub fn new(consensus_type: ConsensusType) -> Self {
        Self {
            consensus_type,
            min_stake: 1000, // Minimum stake required
            max_validators: 100,
            validator_history: HashMap::new(),
            cooldown_period: 60, // 1 minute cooldown
        }
    }

    /// Select the next validator/leader based on consensus mechanism
    pub fn select_leader(&mut self, ledger: &Ledger, current_block: Option<&Block>) -> Result<String> {
        match self.consensus_type {
            ConsensusType::ProofOfWork => {
                // In PoW, anyone can mine - return a special indicator
                Ok("any_miner".to_string())
            }
            ConsensusType::ProofOfStake => {
                self.select_pos_validator(ledger, current_block)
            }
            ConsensusType::ProofOfAuthority => {
                self.select_poa_validator(ledger)
            }
            ConsensusType::Hybrid => {
                self.select_hybrid_validator(ledger, current_block)
            }
        }
    }

    /// Proof of Stake validator selection
    fn select_pos_validator(&mut self, ledger: &Ledger, current_block: Option<&Block>) -> Result<String> {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Filter validators based on stake and cooldown
        let eligible_validators: Vec<_> = ledger.balances
            .iter()
            .filter(|(addr, stake)| {
                **stake >= self.min_stake && 
                self.validator_history.get(*addr)
                    .map(|last_time| current_time - last_time > self.cooldown_period)
                    .unwrap_or(true)
            })
            .collect();

        if eligible_validators.is_empty() {
            return Err(anyhow!("No eligible validators found"));
        }

        // Calculate total stake
        let total_stake: u64 = eligible_validators.iter()
            .map(|(_, stake)| **stake)
            .sum();

        if total_stake == 0 {
            return Ok("genesis".to_string());
        }

        // Use block hash for deterministic randomness if available
        let mut rng = if let Some(block) = current_block {
            // Use block hash as seed for deterministic selection
            let seed = u64::from_str_radix(&block.hash[..16], 16).unwrap_or(0);
            rand::rngs::StdRng::seed_from_u64(seed)
        } else {
            rand::rngs::StdRng::from_entropy()
        };

        let random_point = rng.gen_range(0, total_stake);
        let mut stake_cum = 0;

        for (addr, stake) in eligible_validators {
            stake_cum += *stake;
            if random_point < stake_cum {
                // Update validator history
                self.validator_history.insert(addr.clone(), current_time);
                return Ok(addr.clone());
            }
        }

        Ok("genesis".to_string()) // Fallback
    }

    /// Proof of Authority validator selection
    fn select_poa_validator(&mut self, ledger: &Ledger) -> Result<String> {
        // In PoA, validators are pre-approved and rotate
        let validators: Vec<_> = ledger.balances
            .iter()
            .filter(|(_, stake)| **stake >= self.min_stake)
            .map(|(addr, _)| addr)
            .collect();

        if validators.is_empty() {
            return Err(anyhow!("No authorized validators found"));
        }

        // Simple round-robin selection
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let index = (current_time / 10) as usize % validators.len(); // Change every 10 seconds
        Ok(validators[index].clone())
    }

    /// Hybrid PoW + PoS validator selection
    fn select_hybrid_validator(&mut self, ledger: &Ledger, current_block: Option<&Block>) -> Result<String> {
        // 50% chance for PoS, 50% chance for PoW
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if current_time % 2 == 0 {
            // Even seconds: PoS
            self.select_pos_validator(ledger, current_block)
        } else {
            // Odd seconds: PoW
            Ok("any_miner".to_string())
        }
    }

    /// Check if a validator is eligible to create a block
    pub fn is_eligible(&self, validator: &str, ledger: &Ledger) -> bool {
        match self.consensus_type {
            ConsensusType::ProofOfWork => true, // Anyone can mine
            ConsensusType::ProofOfStake => {
                ledger.balances.get(validator)
                    .map(|stake| *stake >= self.min_stake)
                    .unwrap_or(false)
            }
            ConsensusType::ProofOfAuthority => {
                ledger.balances.get(validator)
                    .map(|stake| *stake >= self.min_stake)
                    .unwrap_or(false)
            }
            ConsensusType::Hybrid => {
                // In hybrid, check both PoS eligibility and allow PoW
                ledger.balances.get(validator)
                    .map(|stake| *stake >= self.min_stake)
                    .unwrap_or(false) || validator == "any_miner"
            }
        }
    }

    /// Get validator statistics
    pub fn get_validator_stats(&self, ledger: &Ledger) -> ValidatorStats {
        let total_validators = ledger.balances.len();
        let eligible_validators = ledger.balances
            .iter()
            .filter(|(_, stake)| **stake >= self.min_stake)
            .count();
        
        let total_stake: u64 = ledger.balances.values().sum();
        let average_stake = if total_validators > 0 {
            total_stake / total_validators as u64
        } else {
            0
        };

        ValidatorStats {
            total_validators,
            eligible_validators,
            total_stake,
            average_stake,
            min_stake_required: self.min_stake,
        }
    }
}

#[derive(Debug)]
pub struct ValidatorStats {
    pub total_validators: usize,
    pub eligible_validators: usize,
    pub total_stake: u64,
    pub average_stake: u64,
    pub min_stake_required: u64,
}

impl Default for LeaderElection {
    fn default() -> Self {
        Self::new(ConsensusType::ProofOfStake)
    }
}

// Legacy function for backward compatibility
#[allow(dead_code)]
pub fn select_validator(ledger: &Ledger) -> String {
    let mut election = LeaderElection::new(ConsensusType::ProofOfStake);
    election.select_leader(ledger, None).unwrap_or_else(|_| "genesis".to_string())
}