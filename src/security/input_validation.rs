use crate::security::{SecurityError, SecurityResult};
use regex::Regex;

/// Input validation utilities for blockchain operations
pub struct InputValidator {
    address_regex: Regex,
    hash_regex: Regex,
    max_message_size: usize,
    max_contract_size: usize,
}

impl Default for InputValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl InputValidator {
    pub fn new() -> Self {
        Self {
            // Ed25519 public key as hex (64 characters)
            address_regex: Regex::new(r"^[a-fA-F0-9]{64}$").unwrap(),
            // SHA-256 hash as hex (64 characters)
            hash_regex: Regex::new(r"^[a-fA-F0-9]{64}$").unwrap(),
            max_message_size: 1024 * 1024, // 1MB
            max_contract_size: 10 * 1024 * 1024, // 10MB
        }
    }

    /// Validate blockchain address format
    pub fn validate_address(&self, address: &str) -> SecurityResult<()> {
        if address.is_empty() {
            return Err(SecurityError::ValidationError("Address cannot be empty".to_string()));
        }

        if address.len() != 64 {
            return Err(SecurityError::ValidationError(
                "Address must be 64 characters long".to_string()
            ));
        }

        if !self.address_regex.is_match(address) {
            return Err(SecurityError::ValidationError(
                "Address must be valid hex string".to_string()
            ));
        }

        Ok(())
    }

    /// Validate transaction hash format
    pub fn validate_hash(&self, hash: &str) -> SecurityResult<()> {
        if hash.is_empty() {
            return Err(SecurityError::ValidationError("Hash cannot be empty".to_string()));
        }

        if hash.len() != 64 {
            return Err(SecurityError::ValidationError(
                "Hash must be 64 characters long".to_string()
            ));
        }

        if !self.hash_regex.is_match(hash) {
            return Err(SecurityError::ValidationError(
                "Hash must be valid hex string".to_string()
            ));
        }

        Ok(())
    }

    /// Validate transaction amount (prevent overflow and negative values)
    pub fn validate_amount(&self, amount: u64) -> SecurityResult<()> {
        if amount == 0 {
            return Err(SecurityError::ValidationError(
                "Amount must be greater than zero".to_string()
            ));
        }

        // Check for reasonable upper bound (total supply is 1B tokens)
        if amount > 1_000_000_000_000_000 {
            return Err(SecurityError::ValidationError(
                "Amount exceeds maximum allowed value".to_string()
            ));
        }

        Ok(())
    }

    /// Validate network message size and content
    pub fn validate_network_message(&self, message: &[u8]) -> SecurityResult<()> {
        if message.is_empty() {
            return Err(SecurityError::ValidationError(
                "Message cannot be empty".to_string()
            ));
        }

        if message.len() > self.max_message_size {
            return Err(SecurityError::ValidationError(
                format!("Message size {} exceeds maximum {}", message.len(), self.max_message_size)
            ));
        }

        // Check for null bytes (potential injection attack)
        if message.contains(&0) {
            return Err(SecurityError::ValidationError(
                "Message contains null bytes".to_string()
            ));
        }

        Ok(())
    }

    /// Validate smart contract bytecode
    pub fn validate_contract_bytecode(&self, bytecode: &[u8]) -> SecurityResult<()> {
        if bytecode.is_empty() {
            return Err(SecurityError::ValidationError(
                "Contract bytecode cannot be empty".to_string()
            ));
        }

        if bytecode.len() > self.max_contract_size {
            return Err(SecurityError::ValidationError(
                format!("Contract size {} exceeds maximum {}", bytecode.len(), self.max_contract_size)
            ));
        }

        // Basic bytecode validation (check for valid instruction patterns)
        self.validate_bytecode_structure(bytecode)?;

        Ok(())
    }

    /// Validate node ID format
    pub fn validate_node_id(&self, node_id: &str) -> SecurityResult<()> {
        if node_id.is_empty() {
            return Err(SecurityError::ValidationError("Node ID cannot be empty".to_string()));
        }

        if node_id.len() < 8 || node_id.len() > 128 {
            return Err(SecurityError::ValidationError(
                "Node ID must be between 8 and 128 characters".to_string()
            ));
        }

        // Check for valid characters (alphanumeric and hyphens)
        let valid_chars = Regex::new(r"^[a-zA-Z0-9\-_]+$").unwrap();
        if !valid_chars.is_match(node_id) {
            return Err(SecurityError::ValidationError(
                "Node ID contains invalid characters".to_string()
            ));
        }

        Ok(())
    }

    /// Validate IP address format
    pub fn validate_ip_address(&self, ip: &str) -> SecurityResult<()> {
        use std::net::IpAddr;
        
        ip.parse::<IpAddr>()
            .map_err(|_| SecurityError::ValidationError("Invalid IP address format".to_string()))?;
        
        Ok(())
    }

    /// Validate port number
    pub fn validate_port(&self, port: u16) -> SecurityResult<()> {
        if port < 1024 {
            return Err(SecurityError::ValidationError(
                "Port number must be >= 1024".to_string()
            ));
        }

        if port > 65535 {
            return Err(SecurityError::ValidationError(
                "Port number must be <= 65535".to_string()
            ));
        }

        Ok(())
    }

    /// Validate gas limit for smart contract execution
    pub fn validate_gas_limit(&self, gas_limit: u64) -> SecurityResult<()> {
        if gas_limit == 0 {
            return Err(SecurityError::ValidationError(
                "Gas limit must be greater than zero".to_string()
            ));
        }

        // Maximum gas limit per transaction (10M gas)
        if gas_limit > 10_000_000 {
            return Err(SecurityError::ValidationError(
                "Gas limit exceeds maximum allowed value".to_string()
            ));
        }

        Ok(())
    }

    /// Private helper to validate bytecode structure
    fn validate_bytecode_structure(&self, bytecode: &[u8]) -> SecurityResult<()> {
        // Basic validation: check for common malicious patterns
        
        // Check for excessive jump instructions (potential infinite loops)
        let jump_count = bytecode.windows(1).filter(|&window| {
            // Assuming jump opcodes are represented by specific bytes
            matches!(window[0], 0x56 | 0x57 | 0x58) // Example jump opcodes
        }).count();

        if jump_count > bytecode.len() / 4 {
            return Err(SecurityError::ValidationError(
                "Excessive jump instructions detected".to_string()
            ));
        }

        // Check for valid bytecode header/magic number if applicable
        if bytecode.len() >= 4 {
            let header = &bytecode[0..4];
            // Example: check for valid contract header
            if header == [0xFF, 0xFF, 0xFF, 0xFF] {
                return Err(SecurityError::ValidationError(
                    "Invalid contract header detected".to_string()
                ));
            }
        }

        Ok(())
    }
}

/// Sanitize user input strings
pub fn sanitize_string(input: &str, max_length: usize) -> SecurityResult<String> {
    if input.is_empty() {
        return Err(SecurityError::ValidationError("Input cannot be empty".to_string()));
    }

    if input.len() > max_length {
        return Err(SecurityError::ValidationError(
            format!("Input length {} exceeds maximum {}", input.len(), max_length)
        ));
    }

    // Remove null bytes and control characters
    let sanitized: String = input
        .chars()
        .filter(|c| !c.is_control() && *c != '\0')
        .collect();

    if sanitized.is_empty() {
        return Err(SecurityError::ValidationError(
            "Input contains only invalid characters".to_string()
        ));
    }

    Ok(sanitized)
}

/// Validate JSON input for API endpoints
pub fn validate_json_size(json_str: &str, max_size: usize) -> SecurityResult<()> {
    if json_str.len() > max_size {
        return Err(SecurityError::ValidationError(
            format!("JSON size {} exceeds maximum {}", json_str.len(), max_size)
        ));
    }

    // Check for deeply nested objects (potential DoS attack)
    let depth = count_json_depth(json_str);
    if depth > 10 {
        return Err(SecurityError::ValidationError(
            "JSON nesting depth exceeds maximum allowed".to_string()
        ));
    }

    Ok(())
}

/// Count JSON nesting depth
fn count_json_depth(json_str: &str) -> usize {
    let mut depth: usize = 0;
    let mut max_depth: usize = 0;

    for ch in json_str.chars() {
        match ch {
            '{' | '[' => {
                depth += 1;
                max_depth = max_depth.max(depth);
            }
            '}' | ']' => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }

    max_depth
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_address() {
        let validator = InputValidator::new();
        
        // Valid address
        let valid_addr = "a".repeat(64);
        assert!(validator.validate_address(&valid_addr).is_ok());
        
        // Invalid length
        assert!(validator.validate_address("short").is_err());
        
        // Invalid characters
        assert!(validator.validate_address(&"g".repeat(64)).is_err());
        
        // Empty address
        assert!(validator.validate_address("").is_err());
    }

    #[test]
    fn test_validate_amount() {
        let validator = InputValidator::new();
        
        // Valid amount
        assert!(validator.validate_amount(100).is_ok());
        
        // Zero amount
        assert!(validator.validate_amount(0).is_err());
        
        // Excessive amount
        assert!(validator.validate_amount(u64::MAX).is_err());
    }

    #[test]
    fn test_sanitize_string() {
        // Valid string
        assert_eq!(sanitize_string("hello", 10).unwrap(), "hello");
        
        // String with control characters
        assert_eq!(sanitize_string("hello\x00world", 20).unwrap(), "helloworld");
        
        // Empty string
        assert!(sanitize_string("", 10).is_err());
        
        // Too long string
        assert!(sanitize_string("a".repeat(100).as_str(), 10).is_err());
    }

    #[test]
    fn test_json_depth_validation() {
        // Simple JSON
        assert!(validate_json_size("{\"key\": \"value\"}", 1000).is_ok());
        
        // Deeply nested JSON
        let deep_json = "{".repeat(20) + &"}".repeat(20);
        assert!(validate_json_size(&deep_json, 1000).is_err());
        
        // Large JSON
        let large_json = "a".repeat(10000);
        assert!(validate_json_size(&large_json, 1000).is_err());
    }
}
