// Raziqon Enhanced PoS with Slashing and Finality
// Implements finality mechanisms and slashing conditions

use anyhow::Result;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::consensus::pos_enhanced::{ValidatorInfo, ValidatorStatus, SlashingCondition, SlashingType};

/// Finality manager for PoS consensus
#[derive(Debug, Clone)]
pub struct FinalityManager {
    /// Finality configuration
    config: FinalityConfig,
    /// Finalized blocks
    finalized_blocks: HashMap<u64, FinalizedBlock>,
    /// Pending finality votes
    pending_votes: HashMap<u64, Vec<FinalityVote>>,
    /// Validator finality history
    validator_finality: HashMap<String, ValidatorFinalityHistory>,
    /// Slashing conditions
    slashing_conditions: Vec<SlashingCondition>,
}

/// Finality configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalityConfig {
    /// Required votes for finality (2/3 + 1)
    pub required_votes: usize,
    /// Finality timeout (seconds)
    pub finality_timeout: u64,
    /// Slashing penalty rate
    pub slashing_penalty_rate: f64,
    /// Unbonding period (blocks)
    pub unbonding_period: u64,
    /// Enable finality
    pub enabled: bool,
}

/// Finalized block
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalizedBlock {
    /// Block height
    pub height: u64,
    /// Block hash
    pub hash: String,
    /// Finality votes
    pub votes: Vec<FinalityVote>,
    /// Finalization timestamp
    pub finalized_at: u64,
    /// Finality round
    pub finality_round: u64,
}

/// Finality vote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalityVote {
    /// Voter address
    pub voter: String,
    /// Block height
    pub height: u64,
    /// Block hash
    pub hash: String,
    /// Vote signature
    pub signature: String,
    /// Vote timestamp
    pub timestamp: u64,
    /// Finality round
    pub round: u64,
}

/// Validator finality history
#[derive(Debug, Clone)]
pub struct ValidatorFinalityHistory {
    /// Validator address
    pub validator: String,
    /// Total votes cast
    pub total_votes: u64,
    /// Correct votes
    pub correct_votes: u64,
    /// Incorrect votes
    pub incorrect_votes: u64,
    /// Slashing events
    pub slashing_events: Vec<SlashingEvent>,
    /// Last activity
    pub last_activity: u64,
    /// Reputation score
    pub reputation_score: f64,
}

/// Slashing event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlashingEvent {
    /// Event ID
    pub event_id: String,
    /// Slashing type
    pub slashing_type: SlashingType,
    /// Penalty amount
    pub penalty_amount: u64,
    /// Block height
    pub block_height: u64,
    /// Timestamp
    pub timestamp: u64,
    /// Evidence
    pub evidence: String,
}

/// Finality result
#[derive(Debug, Clone)]
pub struct FinalityResult {
    /// Success status
    pub success: bool,
    /// Finalized block
    pub finalized_block: Option<FinalizedBlock>,
    /// Slashing events
    pub slashing_events: Vec<SlashingEvent>,
    /// Error message
    pub error: Option<String>,
}

impl FinalityManager {
    pub fn new(config: FinalityConfig) -> Self {
        Self {
            config,
            finalized_blocks: HashMap::new(),
            pending_votes: HashMap::new(),
            validator_finality: HashMap::new(),
            slashing_conditions: vec![
                SlashingCondition {
                    condition_type: SlashingType::DoubleSign,
                    penalty_rate: 0.05, // 5% penalty
                    description: "Double signing blocks".to_string(),
                },
                SlashingCondition {
                    condition_type: SlashingType::Downtime,
                    penalty_rate: 0.01, // 1% penalty
                    description: "Validator downtime".to_string(),
                },
                SlashingCondition {
                    condition_type: SlashingType::InvalidBlock,
                    penalty_rate: 0.10, // 10% penalty
                    description: "Proposing invalid blocks".to_string(),
                },
            ],
        }
    }

    /// Process finality vote
    pub async fn process_finality_vote(
        &mut self,
        vote: FinalityVote,
        validators: &HashMap<String, ValidatorInfo>,
    ) -> Result<FinalityResult> {
        // Validate vote
        if !self.validate_vote(&vote, validators)? {
            return Ok(FinalityResult {
                success: false,
                finalized_block: None,
                slashing_events: Vec::new(),
                error: Some("Invalid finality vote".to_string()),
            });
        }

        // Check for double signing
        let _slashing_events = self.check_double_signing(&vote, validators).await?;

        // Add vote to pending votes
        self.pending_votes
            .entry(vote.height)
            .or_insert_with(Vec::new)
            .push(vote.clone());

        // Check if block can be finalized
        let finality_result = self.check_finality(vote.height, validators).await?;

        // Update validator history
        self.update_validator_history(&vote, finality_result.success).await?;

        Ok(finality_result)
    }

    /// Check if block can be finalized
    async fn check_finality(
        &mut self,
        block_height: u64,
        _validators: &HashMap<String, ValidatorInfo>,
    ) -> Result<FinalityResult> {
        let votes = self.pending_votes.get(&block_height).cloned().unwrap_or_default();
        
        if votes.len() < self.config.required_votes {
            return Ok(FinalityResult {
                success: false,
                finalized_block: None,
                slashing_events: Vec::new(),
                error: Some("Insufficient votes for finality".to_string()),
            });
        }

        // Check if 2/3 + 1 of validators voted for the same block
        let mut vote_counts: HashMap<String, usize> = HashMap::new();
        for vote in &votes {
            *vote_counts.entry(vote.hash.clone()).or_insert(0) += 1;
        }

        let max_votes = vote_counts.values().max().unwrap_or(&0);
        if *max_votes < self.config.required_votes {
            return Ok(FinalityResult {
                success: false,
                finalized_block: None,
                slashing_events: Vec::new(),
                error: Some("No block received sufficient votes".to_string()),
            });
        }

        // Find the block with most votes
        let finalized_hash = vote_counts
            .iter()
            .max_by_key(|(_, count)| *count)
            .map(|(hash, _)| hash.clone())
            .unwrap();

        // Create finalized block
        let finalized_block = FinalizedBlock {
            height: block_height,
            hash: finalized_hash.clone(),
            votes: votes.clone(),
            finalized_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            finality_round: 1, // Simplified
        };

        // Store finalized block
        self.finalized_blocks.insert(block_height, finalized_block.clone());

        // Remove from pending votes
        self.pending_votes.remove(&block_height);

        Ok(FinalityResult {
            success: true,
            finalized_block: Some(finalized_block),
            slashing_events: Vec::new(),
            error: None,
        })
    }

    /// Validate finality vote
    fn validate_vote(
        &self,
        vote: &FinalityVote,
        _validators: &HashMap<String, ValidatorInfo>,
    ) -> Result<bool> {
        // Check if validator exists and is active
        if let Some(validator) = _validators.get(&vote.voter) {
            if validator.status != ValidatorStatus::Active {
                return Ok(false);
            }
        } else {
            return Ok(false);
        }

        // Check vote timestamp (not too old)
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if now - vote.timestamp > self.config.finality_timeout {
            return Ok(false);
        }

        // Verify signature (simplified)
        // In production, you'd verify the cryptographic signature
        if vote.signature.is_empty() {
            return Ok(false);
        }

        Ok(true)
    }

    /// Check for double signing
    async fn check_double_signing(
        &mut self,
        vote: &FinalityVote,
        validators: &HashMap<String, ValidatorInfo>,
    ) -> Result<Vec<SlashingEvent>> {
        let mut slashing_events = Vec::new();

        // Check if validator voted for different blocks at same height
        if let Some(existing_votes) = self.pending_votes.get(&vote.height) {
            for existing_vote in existing_votes {
                if existing_vote.voter == vote.voter && existing_vote.hash != vote.hash {
                    // Double signing detected!
                    let slashing_event = SlashingEvent {
                        event_id: self.generate_slashing_event_id(),
                        slashing_type: SlashingType::DoubleSign,
                        penalty_amount: self.calculate_slashing_penalty(&vote.voter, validators)?,
                        block_height: vote.height,
                        timestamp: SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs(),
                        evidence: format!("Double vote: {} and {}", existing_vote.hash, vote.hash),
                    };

                    slashing_events.push(slashing_event.clone());

                    // Update validator history
                    if let Some(history) = self.validator_finality.get_mut(&vote.voter) {
                        history.slashing_events.push(slashing_event);
                        history.incorrect_votes += 1;
                        // Calculate reputation score separately to avoid borrow conflicts
                        let total_votes = history.total_votes;
                        let correct_votes = history.correct_votes;
                        let incorrect_votes = history.incorrect_votes;
                        let slashing_events = history.slashing_events.clone();
                        let last_activity = history.last_activity;
                        // Calculate reputation score without borrowing self
                        let reputation_score = Self::calculate_reputation_score_static(&ValidatorFinalityHistory {
                            validator: vote.voter.clone(),
                            total_votes,
                            correct_votes,
                            incorrect_votes,
                            slashing_events,
                            last_activity,
                            reputation_score: 1.0, // Use default value to avoid borrow conflict
                        });
                        history.reputation_score = reputation_score;
                    }
                }
            }
        }

        Ok(slashing_events)
    }

    /// Calculate slashing penalty
    fn calculate_slashing_penalty(
        &self,
        validator_address: &str,
        validators: &HashMap<String, ValidatorInfo>,
    ) -> Result<u64> {
        if let Some(validator) = validators.get(validator_address) {
            let penalty_rate = self.slashing_conditions
                .iter()
                .find(|c| c.condition_type == SlashingType::DoubleSign)
                .map(|c| c.penalty_rate)
                .unwrap_or(0.05);

            Ok((validator.stake as f64 * penalty_rate) as u64)
        } else {
            Ok(0)
        }
    }

    /// Update validator history
    async fn update_validator_history(
        &mut self,
        vote: &FinalityVote,
        was_correct: bool,
    ) -> Result<()> {
        let history = self.validator_finality
            .entry(vote.voter.clone())
            .or_insert_with(|| ValidatorFinalityHistory {
                validator: vote.voter.clone(),
                total_votes: 0,
                correct_votes: 0,
                incorrect_votes: 0,
                slashing_events: Vec::new(),
                last_activity: vote.timestamp,
                reputation_score: 1.0,
            });

        history.total_votes += 1;
        if was_correct {
            history.correct_votes += 1;
        } else {
            history.incorrect_votes += 1;
        }
        history.last_activity = vote.timestamp;
        // Calculate reputation score separately to avoid borrow conflicts
        let total_votes = history.total_votes;
        let correct_votes = history.correct_votes;
        let incorrect_votes = history.incorrect_votes;
        let slashing_events = history.slashing_events.clone();
        let last_activity = history.last_activity;
        let reputation_score = Self::calculate_reputation_score_static(&ValidatorFinalityHistory {
            validator: vote.voter.clone(),
            total_votes,
            correct_votes,
            incorrect_votes,
            slashing_events,
            last_activity,
            reputation_score: 1.0, // Use default value to avoid borrow conflict
        });
        history.reputation_score = reputation_score;

        Ok(())
    }

    /// Calculate reputation score (static version to avoid borrow conflicts)
    fn calculate_reputation_score_static(history: &ValidatorFinalityHistory) -> f64 {
        let total_votes = history.total_votes as f64;
        if total_votes == 0.0 {
            return 1.0;
        }

        let correct_ratio = history.correct_votes as f64 / total_votes;
        let slashing_penalty = history.slashing_events.len() as f64 * 0.1;
        
        (correct_ratio - slashing_penalty).max(0.0).min(1.0)
    }

    /// Calculate reputation score
    fn calculate_reputation_score(&self, history: &ValidatorFinalityHistory) -> f64 {
        if history.total_votes == 0 {
            return 1.0;
        }

        let correct_rate = history.correct_votes as f64 / history.total_votes as f64;
        let slashing_penalty = history.slashing_events.len() as f64 * 0.1; // 10% penalty per slashing

        (correct_rate - slashing_penalty).max(0.0).min(1.0)
    }

    /// Get finalized blocks
    pub fn get_finalized_blocks(&self) -> Vec<FinalizedBlock> {
        self.finalized_blocks.values().cloned().collect()
    }

    /// Get validator finality history
    pub fn get_validator_history(&self, validator_address: &str) -> Option<&ValidatorFinalityHistory> {
        self.validator_finality.get(validator_address)
    }

    /// Get finality statistics
    pub fn get_finality_stats(&self) -> FinalityStats {
        let total_finalized = self.finalized_blocks.len();
        let total_validators = self.validator_finality.len();
        let slashed_validators = self.validator_finality
            .values()
            .filter(|h| !h.slashing_events.is_empty())
            .count();

        let avg_reputation: f64 = if total_validators > 0 {
            self.validator_finality
                .values()
                .map(|h| h.reputation_score)
                .sum::<f64>() / total_validators as f64
        } else {
            0.0
        };

        FinalityStats {
            total_finalized_blocks: total_finalized,
            total_validators,
            slashed_validators,
            average_reputation: avg_reputation,
            finality_rate: if total_finalized > 0 { 1.0 } else { 0.0 }, // Simplified
        }
    }

    /// Generate slashing event ID
    fn generate_slashing_event_id(&self) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_be_bytes());
        format!("{:x}", hasher.finalize())
    }
}

/// Finality statistics
#[derive(Debug, Clone)]
pub struct FinalityStats {
    pub total_finalized_blocks: usize,
    pub total_validators: usize,
    pub slashed_validators: usize,
    pub average_reputation: f64,
    pub finality_rate: f64,
}

impl Default for FinalityConfig {
    fn default() -> Self {
        Self {
            required_votes: 3, // 2/3 + 1 of validators
            finality_timeout: 30, // 30 seconds
            slashing_penalty_rate: 0.05, // 5%
            unbonding_period: 100, // 100 blocks
            enabled: true,
        }
    }
}
