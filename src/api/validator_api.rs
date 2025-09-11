// Validator API endpoints for REST interface
// Provides validator management, staking, and monitoring endpoints

use actix_web::{web, HttpResponse, Result as ActixResult, HttpRequest};
use serde::{Serialize, Deserialize};
use std::sync::Arc;
use crate::consensus::validator_registry::{ValidatorRegistry, ValidatorInfo, ValidatorMetadata, StakingType};
use crate::crypto::wallet::Wallet;

/// Validator API handler
#[derive(Clone)]
pub struct ValidatorApi {
    validator_registry: Arc<ValidatorRegistry>,
}

impl ValidatorApi {
    pub fn new(validator_registry: Arc<ValidatorRegistry>) -> Self {
        Self { validator_registry }
    }
}

/// Validator registration request
#[derive(Deserialize)]
pub struct ValidatorRegistrationRequest {
    pub public_key: String,
    pub commission_rate: f64,
    pub metadata: ValidatorMetadata,
}

/// Staking request
#[derive(Deserialize)]
pub struct StakingRequest {
    pub delegator: String,
    pub validator: String,
    pub amount: u64,
    pub tx_type: StakingType,
}

/// Validator response
#[derive(Serialize)]
pub struct ValidatorResponse {
    pub validator: ValidatorInfo,
    pub status: String,
}

/// Staking response
#[derive(Serialize)]
pub struct StakingResponse {
    pub transaction_hash: String,
    pub status: String,
    pub message: String,
}

/// Validator list response
#[derive(Serialize)]
pub struct ValidatorListResponse {
    pub validators: Vec<ValidatorInfo>,
    pub total_count: usize,
    pub active_count: usize,
}

/// Validator statistics response
#[derive(Serialize)]
pub struct ValidatorStatsResponse {
    pub total_validators: usize,
    pub active_validators: usize,
    pub total_stake: u64,
    pub average_stake: u64,
    pub min_stake: u64,
    pub max_stake: u64,
}

impl ValidatorApi {
    /// Register a new validator
    pub async fn register_validator_impl(
        &self,
        req: ValidatorRegistrationRequest,
    ) -> ActixResult<HttpResponse> {
        // In a real implementation, you would validate the signature
        // and create a wallet from the public key
        
        match self.validator_registry.register_validator(
            &Wallet::new(), // This should be created from the public key
            req.commission_rate,
            req.metadata.clone(),
        ).await {
            Ok(validator_address) => {
                Ok(HttpResponse::Ok().json(ValidatorResponse {
                    validator: self.validator_registry
                        .get_validator(&validator_address)
                        .await
                        .unwrap()
                        .unwrap(),
                    status: "success".to_string(),
                }))
            }
            Err(e) => {
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get all validators
    pub async fn get_validators_impl(&self) -> ActixResult<HttpResponse> {
        match self.validator_registry.get_all_validators().await {
            Ok(validators) => {
                let active_count = validators.iter()
                    .filter(|v| v.status == crate::consensus::validator_registry::ValidatorStatus::Active)
                    .count();

                let total_count = validators.len();
                Ok(HttpResponse::Ok().json(ValidatorListResponse {
                    validators,
                    total_count,
                    active_count,
                }))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get active validators
    pub async fn get_active_validators_impl(&self) -> ActixResult<HttpResponse> {
        match self.validator_registry.get_active_validators().await {
            Ok(validators) => {
                let total_count = validators.len();
                Ok(HttpResponse::Ok().json(ValidatorListResponse {
                    validators,
                    total_count,
                    active_count: total_count,
                }))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get validator by address
    pub async fn get_validator_impl(
        &self,
        address: String,
    ) -> ActixResult<HttpResponse> {

        match self.validator_registry.get_validator(&address).await {
            Ok(Some(validator)) => {
                Ok(HttpResponse::Ok().json(ValidatorResponse {
                    validator,
                    status: "success".to_string(),
                }))
            }
            Ok(None) => {
                Ok(HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Validator not found",
                    "status": "error"
                })))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Delegate stake to validator
    pub async fn delegate_stake_impl(
        &self,
        req: StakingRequest,
    ) -> ActixResult<HttpResponse> {
        match self.validator_registry.delegate_stake(
            req.delegator.clone(),
            req.validator.clone(),
            req.amount,
        ).await {
            Ok(_) => {
                // In a real implementation, you would create a transaction hash
                let transaction_hash = format!("delegate_{}_{}_{}", 
                    req.delegator, req.validator, req.amount);

                Ok(HttpResponse::Ok().json(StakingResponse {
                    transaction_hash,
                    status: "success".to_string(),
                    message: format!("Successfully delegated {} tokens to {}", 
                        req.amount, req.validator),
                }))
            }
            Err(e) => {
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Undelegate stake from validator
    pub async fn undelegate_stake_impl(
        &self,
        req: StakingRequest,
    ) -> ActixResult<HttpResponse> {
        match self.validator_registry.undelegate_stake(
            req.delegator.clone(),
            req.validator.clone(),
            req.amount,
        ).await {
            Ok(_) => {
                let transaction_hash = format!("undelegate_{}_{}_{}", 
                    req.delegator, req.validator, req.amount);

                Ok(HttpResponse::Ok().json(StakingResponse {
                    transaction_hash,
                    status: "success".to_string(),
                    message: format!("Successfully undelegated {} tokens from {}", 
                        req.amount, req.validator),
                }))
            }
            Err(e) => {
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Activate validator
    pub async fn activate_validator_impl(
        &self,
        address: String,
    ) -> ActixResult<HttpResponse> {

        match self.validator_registry.activate_validator(address.clone()).await {
            Ok(_) => {
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "message": format!("Validator {} activated successfully", address),
                    "status": "success"
                })))
            }
            Err(e) => {
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get validator statistics
    pub async fn get_validator_stats_impl(&self) -> ActixResult<HttpResponse> {
        match self.validator_registry.get_all_validators().await {
            Ok(validators) => {
                let active_validators: Vec<_> = validators.iter()
                    .filter(|v| v.status == crate::consensus::validator_registry::ValidatorStatus::Active)
                    .collect();

                let total_stake: u64 = validators.iter().map(|v| v.total_stake).sum();
                let active_stake: u64 = active_validators.iter().map(|v| v.total_stake).sum();

                let average_stake = if !validators.is_empty() {
                    total_stake / validators.len() as u64
                } else {
                    0
                };

                let min_stake = validators.iter()
                    .map(|v| v.total_stake)
                    .min()
                    .unwrap_or(0);

                let max_stake = validators.iter()
                    .map(|v| v.total_stake)
                    .max()
                    .unwrap_or(0);

                Ok(HttpResponse::Ok().json(ValidatorStatsResponse {
                    total_validators: validators.len(),
                    active_validators: active_validators.len(),
                    total_stake,
                    average_stake,
                    min_stake,
                    max_stake,
                }))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get slashing history
    pub async fn get_slashing_history_impl(&self) -> ActixResult<HttpResponse> {
        match self.validator_registry.get_slashing_history().await {
            Ok(history) => {
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "slashing_events": history,
                    "total_events": history.len(),
                    "status": "success"
                })))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }

    /// Get current epoch
    pub async fn get_current_epoch_impl(&self) -> ActixResult<HttpResponse> {
        match self.validator_registry.get_current_epoch().await {
            Ok(epoch) => {
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "current_epoch": epoch,
                    "status": "success"
                })))
            }
            Err(e) => {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": e.to_string(),
                    "status": "error"
                })))
            }
        }
    }
}

// Handler functions for actix-web
pub async fn get_validators_handler(data: web::Data<ValidatorApi>) -> ActixResult<HttpResponse> {
    data.get_validators_impl().await
}

pub async fn get_active_validators_handler(data: web::Data<ValidatorApi>) -> ActixResult<HttpResponse> {
    data.get_active_validators_impl().await
}

pub async fn get_validator_stats_handler(data: web::Data<ValidatorApi>) -> ActixResult<HttpResponse> {
    data.get_validator_stats_impl().await
}

pub async fn get_current_epoch_handler(data: web::Data<ValidatorApi>) -> ActixResult<HttpResponse> {
    data.get_current_epoch_impl().await
}

pub async fn get_slashing_history_handler(data: web::Data<ValidatorApi>) -> ActixResult<HttpResponse> {
    data.get_slashing_history_impl().await
}

pub async fn register_validator_handler(
    data: web::Data<ValidatorApi>,
    req: web::Json<ValidatorRegistrationRequest>
) -> ActixResult<HttpResponse> {
    data.register_validator_impl(req.into_inner()).await
}

pub async fn delegate_stake_handler(
    data: web::Data<ValidatorApi>,
    req: web::Json<StakingRequest>
) -> ActixResult<HttpResponse> {
    data.delegate_stake_impl(req.into_inner()).await
}

pub async fn undelegate_stake_handler(
    data: web::Data<ValidatorApi>,
    req: web::Json<StakingRequest>
) -> ActixResult<HttpResponse> {
    data.undelegate_stake_impl(req.into_inner()).await
}

pub async fn get_validator_handler(
    data: web::Data<ValidatorApi>,
    path: web::Path<String>
) -> ActixResult<HttpResponse> {
    data.get_validator_impl(path.into_inner()).await
}

pub async fn activate_validator_handler(
    data: web::Data<ValidatorApi>,
    path: web::Path<String>
) -> ActixResult<HttpResponse> {
    data.activate_validator_impl(path.into_inner()).await
}

/// Configure validator API routes
pub fn configure_validator_routes(cfg: &mut web::ServiceConfig, validator_api: ValidatorApi) {
    cfg.service(
        web::scope("/api/v1/validators")
            .app_data(web::Data::new(validator_api.clone()))
            .route("", web::get().to(get_validators_handler))
            .route("/active", web::get().to(get_active_validators_handler))
            .route("/stats", web::get().to(get_validator_stats_handler))
            .route("/epoch", web::get().to(get_current_epoch_handler))
            .route("/slashing", web::get().to(get_slashing_history_handler))
            .route("/register", web::post().to(register_validator_handler))
            .route("/delegate", web::post().to(delegate_stake_handler))
            .route("/undelegate", web::post().to(undelegate_stake_handler))
            .route("/{address}", web::get().to(get_validator_handler))
            .route("/{address}/activate", web::post().to(activate_validator_handler))
    );
}
