// Security module for Raziqon blockchain
// Handles input validation, Vault integration, and security utilities

pub mod input_validation;
pub mod vault_client;

pub use input_validation::*;
pub use vault_client::*;

/// Security configuration
#[derive(Debug, Clone)]
pub struct SecurityConfig {
    pub vault_enabled: bool,
    pub input_validation_enabled: bool,
    pub rate_limiting_enabled: bool,
    pub audit_logging_enabled: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            vault_enabled: true,
            input_validation_enabled: true,
            rate_limiting_enabled: true,
            audit_logging_enabled: true,
        }
    }
}

/// Security error types
#[derive(Debug, thiserror::Error)]
pub enum SecurityError {
    #[error("Input validation failed: {0}")]
    ValidationError(String),
    
    #[error("Vault error: {0}")]
    VaultError(String),
    
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),
    
    #[error("Authorization failed: {0}")]
    AuthorizationError(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Security policy violation: {0}")]
    PolicyViolation(String),
}

pub type SecurityResult<T> = Result<T, SecurityError>;
