use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;
use sha2::{Sha256, Digest};

/// Enhanced Proof-of-Stake consensus with delegation and slashing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnhancedPoS {
    /// Validator set with their stakes
    pub validators: HashMap<String, ValidatorInfo>,
    /// Delegation map (delegator -> validator)
    pub delegations: HashMap<String, String>,
    /// Slashing conditions and penalties
    pub slashing_conditions: Vec<SlashingCondition>,
    /// Epoch configuration
    pub epoch_config: EpochConfig,
    /// Current epoch
    pub current_epoch: u64,
    /// Block proposer selection
    pub proposer_selection: ProposerSelection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorInfo {
    pub address: String,
    pub stake: u64,
    pub delegated_stake: u64,
    pub commission_rate: f64, // 0.0 to 1.0
    pub status: ValidatorStatus,
    pub jailed_until: Option<u64>,
    pub uptime: f64,
    pub missed_blocks: u64,
    pub total_blocks: u64,
    pub last_activity: u64,
    pub public_key: String,
    pub voting_power: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ValidatorStatus {
    Active,
    Inactive,
    Jailed,
    Unbonding,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelegationInfo {
    pub delegator: String,
    pub validator: String,
    pub amount: u64,
    pub shares: u64,
    pub unbonding_time: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlashingCondition {
    pub condition_type: SlashingType,
    pub penalty_rate: f64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SlashingType {
    DoubleSign,
    Downtime,
    InvalidBlock,
    UnauthorizedValidator,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochConfig {
    pub duration_seconds: u64,
    pub blocks_per_epoch: u64,
    pub unbonding_period: u64,
    pub max_validators: usize,
    pub min_stake: u64,
    pub max_commission_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposerSelection {
    pub selection_algorithm: SelectionAlgorithm,
    pub seed: String,
    pub last_selection_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SelectionAlgorithm {
    WeightedRandom,
    RoundRobin,
    VRF, // Verifiable Random Function
}

impl EnhancedPoS {
    pub fn new() -> Self {
        Self {
            validators: HashMap::new(),
            delegations: HashMap::new(),
            slashing_conditions: vec![
                SlashingCondition {
                    condition_type: SlashingType::DoubleSign,
                    penalty_rate: 0.05, // 5% slashing
                    description: "Double signing blocks".to_string(),
                },
                SlashingCondition {
                    condition_type: SlashingType::Downtime,
                    penalty_rate: 0.01, // 1% slashing
                    description: "Missing too many blocks".to_string(),
                },
            ],
            epoch_config: EpochConfig {
                duration_seconds: 86400, // 24 hours
                blocks_per_epoch: 1000,
                unbonding_period: 2592000, // 30 days
                max_validators: 100,
                min_stake: 1000000, // 1M RZQ minimum stake
                max_commission_rate: 0.20, // 20% max commission
            },
            current_epoch: 0,
            proposer_selection: ProposerSelection {
                selection_algorithm: SelectionAlgorithm::WeightedRandom,
                seed: Self::generate_seed(),
                last_selection_time: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            },
        }
    }

    /// Register a new validator
    pub fn register_validator(
        &mut self,
        address: String,
        stake: u64,
        commission_rate: f64,
        public_key: String,
    ) -> Result<()> {
        if stake < self.epoch_config.min_stake {
            return Err(anyhow!("Stake too low: {} < {}", stake, self.epoch_config.min_stake));
        }

        if commission_rate > self.epoch_config.max_commission_rate {
            return Err(anyhow!(
                "Commission rate too high: {} > {}",
                commission_rate,
                self.epoch_config.max_commission_rate
            ));
        }

        if self.validators.len() >= self.epoch_config.max_validators {
            return Err(anyhow!("Maximum validators reached: {}", self.epoch_config.max_validators));
        }

        let validator_info = ValidatorInfo {
            address: address.clone(),
            stake,
            delegated_stake: 0,
            commission_rate,
            status: ValidatorStatus::Active,
            jailed_until: None,
            uptime: 1.0,
            missed_blocks: 0,
            total_blocks: 0,
            last_activity: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            public_key,
            voting_power: stake,
        };

        self.validators.insert(address, validator_info);
        self.update_voting_powers();
        Ok(())
    }

    /// Delegate stake to a validator
    pub fn delegate(
        &mut self,
        delegator: String,
        validator: String,
        amount: u64,
    ) -> Result<()> {
        let validator_info = self.validators.get_mut(&validator)
            .ok_or_else(|| anyhow!("Validator not found: {}", validator))?;

        if validator_info.status != ValidatorStatus::Active {
            return Err(anyhow!("Cannot delegate to inactive validator"));
        }

        // Calculate shares based on current validator stake
        let total_stake = validator_info.stake + validator_info.delegated_stake;
        let _shares = if total_stake == 0 {
            amount
        } else {
            (amount * validator_info.delegated_stake) / total_stake
        };

        validator_info.delegated_stake += amount;
        self.delegations.insert(delegator.clone(), validator.clone());
        self.update_voting_powers();

        Ok(())
    }

    /// Undelegate stake from a validator
    pub fn undelegate(
        &mut self,
        delegator: String,
        validator: String,
        amount: u64,
    ) -> Result<()> {
        let validator_info = self.validators.get_mut(&validator)
            .ok_or_else(|| anyhow!("Validator not found: {}", validator))?;

        if validator_info.delegated_stake < amount {
            return Err(anyhow!("Insufficient delegated stake"));
        }

        validator_info.delegated_stake -= amount;
        self.update_voting_powers();

        // Set unbonding period
        let unbonding_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() + self.epoch_config.unbonding_period;

        Ok(())
    }

    /// Select the next block proposer
    pub fn select_proposer(&mut self) -> Result<String> {
        let active_validators: Vec<ValidatorInfo> = self.validators
            .values()
            .filter(|v| v.status == ValidatorStatus::Active)
            .cloned()
            .collect();

        if active_validators.is_empty() {
            return Err(anyhow!("No active validators"));
        }

        match self.proposer_selection.selection_algorithm {
            SelectionAlgorithm::WeightedRandom => {
                self.select_weighted_random_proposer(&active_validators)
            }
            SelectionAlgorithm::RoundRobin => {
                self.select_round_robin_proposer(&active_validators)
            }
            SelectionAlgorithm::VRF => {
                self.select_vrf_proposer(&active_validators)
            }
        }
    }

    fn select_weighted_random_proposer(&mut self, validators: &[ValidatorInfo]) -> Result<String> {
        let total_voting_power: u64 = validators.iter().map(|v| v.voting_power).sum();
        
        if total_voting_power == 0 {
            return Err(anyhow!("No voting power available"));
        }

        let mut rng = rand::thread_rng();
        let random_value = rng.gen_range(0, total_voting_power);
        
        let mut cumulative_power = 0u64;
        for validator in validators {
            cumulative_power += validator.voting_power;
            if random_value < cumulative_power {
                return Ok(validator.address.clone());
            }
        }

        // Fallback to last validator
        Ok(validators.last().unwrap().address.clone())
    }

    fn select_round_robin_proposer(&mut self, validators: &[ValidatorInfo]) -> Result<String> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let time_since_last = current_time - self.proposer_selection.last_selection_time;
        let index = (time_since_last % validators.len() as u64) as usize;

        self.proposer_selection.last_selection_time = current_time;
        Ok(validators[index].address.clone())
    }

    fn select_vrf_proposer(&mut self, validators: &[ValidatorInfo]) -> Result<String> {
        // Simplified VRF implementation
        let mut hasher = Sha256::new();
        hasher.update(self.proposer_selection.seed.as_bytes());
        hasher.update(SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string()
            .as_bytes());
        
        let hash = hasher.finalize();
        let random_value = u64::from_le_bytes([
            hash[0], hash[1], hash[2], hash[3], hash[4], hash[5], hash[6], hash[7]
        ]);

        let total_voting_power: u64 = validators.iter().map(|v| v.voting_power).sum();
        let selected_value = random_value % total_voting_power;

        let mut cumulative_power = 0u64;
        for validator in validators {
            cumulative_power += validator.voting_power;
            if selected_value < cumulative_power {
                return Ok(validator.address.clone());
            }
        }

        Ok(validators.last().unwrap().address.clone())
    }

    /// Update voting powers based on stake and delegation
    fn update_voting_powers(&mut self) {
        for validator in self.validators.values_mut() {
            validator.voting_power = validator.stake + validator.delegated_stake;
        }
    }

    /// Process slashing for a validator
    pub fn slash_validator(
        &mut self,
        validator_address: String,
        slashing_type: SlashingType,
        evidence: String,
    ) -> Result<()> {
        let validator = self.validators.get_mut(&validator_address)
            .ok_or_else(|| anyhow!("Validator not found: {}", validator_address))?;

        let condition = self.slashing_conditions
            .iter()
            .find(|c| c.condition_type == slashing_type)
            .ok_or_else(|| anyhow!("Slashing condition not found"))?;

        let penalty_amount = (validator.voting_power as f64 * condition.penalty_rate) as u64;
        
        // Apply slashing
        validator.stake = validator.stake.saturating_sub(penalty_amount);
        validator.voting_power = validator.voting_power.saturating_sub(penalty_amount);

        // Jail validator for serious offenses
        match slashing_type {
            SlashingType::DoubleSign | SlashingType::InvalidBlock => {
                validator.status = ValidatorStatus::Jailed;
                validator.jailed_until = Some(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs() + self.epoch_config.unbonding_period
                );
            }
            _ => {}
        }

        self.update_voting_powers();
        Ok(())
    }

    /// Update validator uptime and missed blocks
    pub fn update_validator_performance(
        &mut self,
        validator_address: String,
        block_proposed: bool,
    ) -> Result<()> {
        let validator = self.validators.get_mut(&validator_address)
            .ok_or_else(|| anyhow!("Validator not found: {}", validator_address))?;

        validator.total_blocks += 1;
        if !block_proposed {
            validator.missed_blocks += 1;
        }

        // Calculate uptime
        validator.uptime = 1.0 - (validator.missed_blocks as f64 / validator.total_blocks as f64);

        // Check for downtime slashing
        if validator.uptime < 0.95 && validator.total_blocks > 100 {
            self.slash_validator(validator_address, SlashingType::Downtime, "Low uptime".to_string())?;
        }

        Ok(())
    }

    /// Get top validators by voting power
    pub fn get_top_validators(&self, limit: usize) -> Vec<&ValidatorInfo> {
        let mut validators: Vec<&ValidatorInfo> = self.validators.values().collect();
        validators.sort_by(|a, b| b.voting_power.cmp(&a.voting_power));
        validators.truncate(limit);
        validators
    }

    /// Get validator statistics
    pub fn get_validator_stats(&self) -> ValidatorStats {
        let total_validators = self.validators.len();
        let active_validators = self.validators.values()
            .filter(|v| v.status == ValidatorStatus::Active)
            .count();
        let total_stake: u64 = self.validators.values().map(|v| v.stake).sum();
        let total_delegated: u64 = self.validators.values().map(|v| v.delegated_stake).sum();
        let total_voting_power: u64 = self.validators.values().map(|v| v.voting_power).sum();

        ValidatorStats {
            total_validators,
            active_validators,
            total_stake,
            total_delegated,
            total_voting_power,
            average_uptime: self.validators.values()
                .map(|v| v.uptime)
                .sum::<f64>() / total_validators as f64,
        }
    }

    /// Generate random seed for VRF
    fn generate_seed() -> String {
        let mut rng = rand::thread_rng();
        let mut seed = [0u8; 32];
        for i in 0..32 {
            seed[i] = rng.gen();
        }
        hex::encode(seed)
    }

    /// Start new epoch
    pub fn start_new_epoch(&mut self) -> Result<()> {
        self.current_epoch += 1;
        
        // Update proposer selection seed
        self.proposer_selection.seed = Self::generate_seed();
        
        // Process unbonding
        self.process_unbonding()?;
        
        // Update validator set
        self.update_validator_set()?;
        
        Ok(())
    }

    fn process_unbonding(&mut self) -> Result<()> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Process unbonding delegations
        // Implementation would depend on your delegation tracking system
        Ok(())
    }

    fn update_validator_set(&mut self) -> Result<()> {
        // Update validator set based on new epoch
        // This could include adding/removing validators based on stake changes
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorStats {
    pub total_validators: usize,
    pub active_validators: usize,
    pub total_stake: u64,
    pub total_delegated: u64,
    pub total_voting_power: u64,
    pub average_uptime: f64,
}

/// Consensus state for PoS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoSConsensusState {
    pub pos: EnhancedPoS,
    pub last_commit: Option<CommitInfo>,
    pub current_height: u64,
    pub epoch_start_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitInfo {
    pub height: u64,
    pub validator_set: Vec<String>,
    pub signatures: HashMap<String, String>,
    pub timestamp: u64,
}

impl PoSConsensusState {
    pub fn new() -> Self {
        Self {
            pos: EnhancedPoS::new(),
            last_commit: None,
            current_height: 0,
            epoch_start_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    /// Validate a block in PoS consensus
    pub fn validate_block(&self, block: &crate::blockchain::block::Block) -> Result<()> {
        // Check if proposer is valid
        // For now, we'll use a placeholder since Block doesn't have miner field
        let proposer = "placeholder_miner";
        if !self.pos.validators.contains_key(proposer) {
            return Err(anyhow!("Invalid block proposer: {}", proposer));
        }

        // Validate block signature
        // Implementation would verify the block signature

        // Check epoch boundaries
        if self.should_start_new_epoch() {
            return Err(anyhow!("Block proposed during epoch transition"));
        }

        Ok(())
    }

    /// Check if a new epoch should start
    fn should_start_new_epoch(&self) -> bool {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        current_time - self.epoch_start_time >= self.pos.epoch_config.duration_seconds
    }

    /// Commit a block and update consensus state
    pub fn commit_block(&mut self, block: &crate::blockchain::block::Block) -> Result<()> {
        self.current_height += 1;

        // Update validator performance
        // For now, we'll use a placeholder since Block doesn't have miner field
        let proposer = "placeholder_miner";
        self.pos.update_validator_performance(proposer.to_string(), true)?;

        // Check for epoch transition
        if self.should_start_new_epoch() {
            self.pos.start_new_epoch()?;
            self.epoch_start_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
        }

        Ok(())
    }
}
