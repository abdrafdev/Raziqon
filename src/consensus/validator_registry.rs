// Validator Registry for PoS Consensus
// Handles validator registration, staking, and state management

use anyhow::{Result, anyhow};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::crypto::wallet::Wallet;

/// Validator registry for managing validator state
#[derive(Debug, Clone)]
pub struct ValidatorRegistry {
    /// Active validators
    validators: Arc<RwLock<HashMap<String, ValidatorInfo>>>,
    /// Validator stakes
    stakes: Arc<RwLock<HashMap<String, u64>>>,
    /// Delegation mapping (delegator -> validator)
    delegations: Arc<RwLock<HashMap<String, String>>>,
    /// Slashing history
    slashing_history: Arc<RwLock<Vec<SlashingEvent>>>,
    /// Epoch information
    current_epoch: Arc<RwLock<u64>>,
    /// Minimum stake required
    min_stake: u64,
    /// Maximum validators
    max_validators: usize,
}

/// Validator information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorInfo {
    /// Validator address
    pub address: String,
    /// Validator public key
    pub public_key: String,
    /// Total stake (own + delegated)
    pub total_stake: u64,
    /// Own stake
    pub own_stake: u64,
    /// Delegated stake
    pub delegated_stake: u64,
    /// Commission rate (0.0 to 1.0)
    pub commission_rate: f64,
    /// Validator status
    pub status: ValidatorStatus,
    /// Registration timestamp
    pub registered_at: u64,
    /// Last activity timestamp
    pub last_activity: u64,
    /// Performance metrics
    pub performance: ValidatorPerformance,
    /// Validator metadata
    pub metadata: ValidatorMetadata,
}

/// Validator status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ValidatorStatus {
    Active,
    Inactive,
    Jailed,
    Unbonding,
    Unbonded,
}

/// Validator performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorPerformance {
    /// Blocks proposed
    pub blocks_proposed: u64,
    /// Blocks missed
    pub blocks_missed: u64,
    /// Uptime percentage
    pub uptime: f64,
    /// Slashing events
    pub slashing_events: u64,
    /// Reputation score (0.0 to 1.0)
    pub reputation_score: f64,
}

/// Validator metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorMetadata {
    /// Validator name
    pub name: String,
    /// Validator website
    pub website: Option<String>,
    /// Validator description
    pub description: Option<String>,
    /// Validator logo URL
    pub logo_url: Option<String>,
    /// Contact information
    pub contact: Option<String>,
}

/// Slashing event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlashingEvent {
    /// Validator address
    pub validator: String,
    /// Slashing type
    pub slashing_type: SlashingType,
    /// Slashing amount
    pub amount: u64,
    /// Block height
    pub block_height: u64,
    /// Timestamp
    pub timestamp: u64,
    /// Reason
    pub reason: String,
}

/// Slashing types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SlashingType {
    DoubleSign,
    Downtime,
    InvalidBlock,
    UnauthorizedValidator,
}

/// Staking transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingTransaction {
    /// Transaction hash
    pub hash: String,
    /// Staker address
    pub staker: String,
    /// Validator address (for delegation)
    pub validator: Option<String>,
    /// Amount
    pub amount: u64,
    /// Transaction type
    pub tx_type: StakingType,
    /// Timestamp
    pub timestamp: u64,
}

/// Staking transaction types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StakingType {
    Delegate,
    Undelegate,
    Redelegate,
    ClaimRewards,
}

impl ValidatorRegistry {
    pub fn new(min_stake: u64, max_validators: usize) -> Self {
        Self {
            validators: Arc::new(RwLock::new(HashMap::new())),
            stakes: Arc::new(RwLock::new(HashMap::new())),
            delegations: Arc::new(RwLock::new(HashMap::new())),
            slashing_history: Arc::new(RwLock::new(Vec::new())),
            current_epoch: Arc::new(RwLock::new(0)),
            min_stake,
            max_validators,
        }
    }

    /// Register a new validator
    pub async fn register_validator(
        &self,
        validator_wallet: &Wallet,
        commission_rate: f64,
        metadata: ValidatorMetadata,
    ) -> Result<String> {
        if commission_rate < 0.0 || commission_rate > 1.0 {
            return Err(anyhow!("Invalid commission rate"));
        }

        let address = validator_wallet.get_address();
        let public_key = validator_wallet.get_public_key();

        let mut validators = self.validators.write().await;
        
        if validators.contains_key(&address) {
            return Err(anyhow!("Validator already registered"));
        }

        if validators.len() >= self.max_validators {
            return Err(anyhow!("Maximum validators reached"));
        }

        let validator_info = ValidatorInfo {
            address: address.clone(),
            public_key,
            total_stake: 0,
            own_stake: 0,
            delegated_stake: 0,
            commission_rate,
            status: ValidatorStatus::Inactive,
            registered_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
            last_activity: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
            performance: ValidatorPerformance {
                blocks_proposed: 0,
                blocks_missed: 0,
                uptime: 1.0,
                slashing_events: 0,
                reputation_score: 1.0,
            },
            metadata,
        };

        validators.insert(address.clone(), validator_info);
        
        println!("✅ Validator registered: {}", address);
        Ok(address)
    }

    /// Delegate stake to a validator
    pub async fn delegate_stake(
        &self,
        delegator: String,
        validator: String,
        amount: u64,
    ) -> Result<()> {
        if amount < self.min_stake {
            return Err(anyhow!("Amount below minimum stake"));
        }

        let mut validators = self.validators.write().await;
        let mut stakes = self.stakes.write().await;
        let mut delegations = self.delegations.write().await;

        // Check if validator exists and is active
        if let Some(validator_info) = validators.get_mut(&validator) {
            if validator_info.status != ValidatorStatus::Active {
                return Err(anyhow!("Validator is not active"));
            }

            // Update validator stake
            validator_info.delegated_stake += amount;
            validator_info.total_stake += amount;

            // Update delegator stake
            let delegator_stake = stakes.entry(delegator.clone()).or_insert(0);
            *delegator_stake += amount;

            // Update delegation mapping
            delegations.insert(delegator.clone(), validator.clone());

            println!("✅ Stake delegated: {} -> {} ({} tokens)", delegator, validator, amount);
            Ok(())
        } else {
            Err(anyhow!("Validator not found"))
        }
    }

    /// Undelegate stake from a validator
    pub async fn undelegate_stake(
        &self,
        delegator: String,
        validator: String,
        amount: u64,
    ) -> Result<()> {
        let mut validators = self.validators.write().await;
        let mut stakes = self.stakes.write().await;
        let mut delegations = self.delegations.write().await;

        if let Some(validator_info) = validators.get_mut(&validator) {
            if validator_info.delegated_stake < amount {
                return Err(anyhow!("Insufficient delegated stake"));
            }

            // Update validator stake
            validator_info.delegated_stake -= amount;
            validator_info.total_stake -= amount;

            // Update delegator stake
            if let Some(delegator_stake) = stakes.get_mut(&delegator) {
                if *delegator_stake < amount {
                    return Err(anyhow!("Insufficient delegator stake"));
                }
                *delegator_stake -= amount;
            }

            // Remove delegation if fully undelegated
            if stakes.get(&delegator).map_or(0, |s| *s) == 0 {
                delegations.remove(&delegator);
            }

            println!("✅ Stake undelegated: {} -> {} ({} tokens)", delegator, validator, amount);
            Ok(())
        } else {
            Err(anyhow!("Validator not found"))
        }
    }

    /// Activate validator (when minimum stake is reached)
    pub async fn activate_validator(&self, validator: String) -> Result<()> {
        let mut validators = self.validators.write().await;

        if let Some(validator_info) = validators.get_mut(&validator) {
            if validator_info.total_stake >= self.min_stake {
                validator_info.status = ValidatorStatus::Active;
                println!("✅ Validator activated: {}", validator);
                Ok(())
            } else {
                Err(anyhow!("Insufficient stake for activation"))
            }
        } else {
            Err(anyhow!("Validator not found"))
        }
    }

    /// Slash validator for malicious behavior
    pub async fn slash_validator(
        &self,
        validator: String,
        slashing_type: SlashingType,
        _amount: u64,
        reason: String,
        block_height: u64,
    ) -> Result<()> {
        let mut validators = self.validators.write().await;
        let mut slashing_history = self.slashing_history.write().await;

        if let Some(validator_info) = validators.get_mut(&validator) {
            // Calculate slashing amount
            let slash_amount = match slashing_type {
                SlashingType::DoubleSign => validator_info.total_stake / 2, // 50% slash
                SlashingType::Downtime => validator_info.total_stake / 100, // 1% slash
                SlashingType::InvalidBlock => validator_info.total_stake / 10, // 10% slash
                SlashingType::UnauthorizedValidator => validator_info.total_stake, // 100% slash
            };

            // Apply slashing
            validator_info.total_stake = validator_info.total_stake.saturating_sub(slash_amount);
            validator_info.performance.slashing_events += 1;
            validator_info.performance.reputation_score = 
                (validator_info.performance.reputation_score * 0.9).max(0.1);

            // Record slashing event
            let slashing_event = SlashingEvent {
                validator: validator.clone(),
                slashing_type,
                amount: slash_amount,
                block_height,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_secs(),
                reason: reason.clone(),
            };

            slashing_history.push(slashing_event);

            // Jail validator if reputation is too low
            if validator_info.performance.reputation_score < 0.3 {
                validator_info.status = ValidatorStatus::Jailed;
                println!("🚨 Validator jailed due to low reputation: {}", validator);
            }

            println!("⚡ Validator slashed: {} ({} tokens, reason: {})", 
                validator, slash_amount, reason);
            Ok(())
        } else {
            Err(anyhow!("Validator not found"))
        }
    }

    /// Get active validators for consensus
    pub async fn get_active_validators(&self) -> Result<Vec<ValidatorInfo>> {
        let validators = self.validators.read().await;
        Ok(validators
            .values()
            .filter(|v| v.status == ValidatorStatus::Active)
            .cloned()
            .collect())
    }

    /// Get validator information
    pub async fn get_validator(&self, address: &str) -> Result<Option<ValidatorInfo>> {
        let validators = self.validators.read().await;
        Ok(validators.get(address).cloned())
    }

    /// Get all validators
    pub async fn get_all_validators(&self) -> Result<Vec<ValidatorInfo>> {
        let validators = self.validators.read().await;
        Ok(validators.values().cloned().collect())
    }

    /// Update validator performance
    pub async fn update_validator_performance(
        &self,
        validator: String,
        block_proposed: bool,
    ) -> Result<()> {
        let mut validators = self.validators.write().await;

        if let Some(validator_info) = validators.get_mut(&validator) {
            if block_proposed {
                validator_info.performance.blocks_proposed += 1;
            } else {
                validator_info.performance.blocks_missed += 1;
            }

            // Calculate uptime
            let total_blocks = validator_info.performance.blocks_proposed + 
                             validator_info.performance.blocks_missed;
            if total_blocks > 0 {
                validator_info.performance.uptime = 
                    validator_info.performance.blocks_proposed as f64 / total_blocks as f64;
            }

            // Update last activity
            validator_info.last_activity = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
        }

        Ok(())
    }

    /// Get slashing history
    pub async fn get_slashing_history(&self) -> Result<Vec<SlashingEvent>> {
        let slashing_history = self.slashing_history.read().await;
        Ok(slashing_history.clone())
    }

    /// Get current epoch
    pub async fn get_current_epoch(&self) -> Result<u64> {
        let epoch = self.current_epoch.read().await;
        Ok(*epoch)
    }

    /// Advance epoch
    pub async fn advance_epoch(&self) -> Result<()> {
        let mut epoch = self.current_epoch.write().await;
        *epoch += 1;
        println!("📅 Epoch advanced to: {}", *epoch);
        Ok(())
    }
}
