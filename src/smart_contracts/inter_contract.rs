// Raziqon Inter-Contract Call System
// Handles contract-to-contract communication and delegation

use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::smart_contracts::vm::Value;
use crate::smart_contracts::contract::SmartContract;
use crate::smart_contracts::contract::ExecutionContext;

/// Inter-contract call manager
#[derive(Debug, Clone)]
pub struct InterContractManager {
    /// Registry of deployed contracts
    contract_registry: Arc<RwLock<HashMap<String, SmartContract>>>,
    /// Call stack for nested calls
    call_stack: Arc<RwLock<Vec<CallFrame>>>,
    /// Call history for debugging
    call_history: Arc<RwLock<Vec<CallRecord>>>,
    /// Maximum call depth
    max_call_depth: usize,
    /// Gas limit for inter-contract calls
    gas_limit: u64,
}

/// Call frame for inter-contract calls
#[derive(Debug, Clone)]
pub struct CallFrame {
    /// Calling contract address
    pub caller: String,
    /// Target contract address
    pub target: String,
    /// Function being called
    pub function: String,
    /// Arguments passed
    pub arguments: Vec<Value>,
    /// Gas allocated for this call
    pub gas_allocated: u64,
    /// Gas used so far
    pub gas_used: u64,
    /// Return value
    pub return_value: Option<Value>,
    /// Call type
    pub call_type: CallType,
    /// Call depth
    pub depth: usize,
}

/// Call types
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CallType {
    /// Regular contract call
    Call,
    /// Delegate call (executes in caller's context)
    DelegateCall,
    /// Static call (read-only)
    StaticCall,
    /// Create new contract
    Create,
}

/// Call record for history tracking
#[derive(Debug, Clone)]
pub struct CallRecord {
    /// Call ID
    pub call_id: String,
    /// Caller contract
    pub caller: String,
    /// Target contract
    pub target: String,
    /// Function called
    pub function: String,
    /// Arguments
    pub arguments: Vec<Value>,
    /// Return value
    pub return_value: Option<Value>,
    /// Gas used
    pub gas_used: u64,
    /// Success status
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Timestamp
    pub timestamp: u64,
    /// Call type
    pub call_type: CallType,
}

/// Call result
#[derive(Debug, Clone)]
pub struct CallResult {
    /// Return value
    pub return_value: Option<Value>,
    /// Gas used
    pub gas_used: u64,
    /// Success status
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Events emitted during call
    pub events: Vec<String>,
}

impl InterContractManager {
    pub fn new(max_call_depth: usize, gas_limit: u64) -> Self {
        Self {
            contract_registry: Arc::new(RwLock::new(HashMap::new())),
            call_stack: Arc::new(RwLock::new(Vec::new())),
            call_history: Arc::new(RwLock::new(Vec::new())),
            max_call_depth,
            gas_limit,
        }
    }

    /// Register a deployed contract
    pub async fn register_contract(&self, contract: SmartContract) -> Result<()> {
        let mut registry = self.contract_registry.write().await;
        registry.insert(contract.address.clone(), contract);
        Ok(())
    }

    /// Get contract by address
    pub async fn get_contract(&self, address: &str) -> Result<Option<SmartContract>> {
        let registry = self.contract_registry.read().await;
        Ok(registry.get(address).cloned())
    }

    /// Execute inter-contract call
    pub async fn call_contract(
        &self,
        caller: String,
        target: String,
        function: String,
        arguments: Vec<Value>,
        call_type: CallType,
        gas_limit: u64,
    ) -> Result<CallResult> {
        // Check call depth
        let call_stack = self.call_stack.read().await;
        if call_stack.len() >= self.max_call_depth {
            return Ok(CallResult {
                return_value: None,
                gas_used: 0,
                success: false,
                error: Some("Maximum call depth exceeded".to_string()),
                events: Vec::new(),
            });
        }
        drop(call_stack);

        // Get target contract
        let target_contract = match self.get_contract(&target).await? {
            Some(contract) => contract,
            None => {
                return Ok(CallResult {
                    return_value: None,
                    gas_used: 0,
                    success: false,
                    error: Some(format!("Contract not found: {}", target)),
                    events: Vec::new(),
                });
            }
        };

        // Create call frame
        let call_id = self.generate_call_id(&caller, &target, &function);
        let call_frame = CallFrame {
            caller: caller.clone(),
            target: target.clone(),
            function: function.clone(),
            arguments: arguments.clone(),
            gas_allocated: gas_limit,
            gas_used: 0,
            return_value: None,
            call_type: call_type.clone(),
            depth: self.call_stack.read().await.len(),
        };

        // Add to call stack
        {
            let mut call_stack = self.call_stack.write().await;
            call_stack.push(call_frame);
        }

        // Execute the call
        let result = match call_type {
            CallType::Call => {
            let mut contract = target_contract.clone();
            self.execute_call(&mut contract, &function, &arguments, gas_limit).await
        },
            CallType::DelegateCall => self.execute_delegate_call(&target_contract, &function, &arguments, gas_limit).await,
            CallType::StaticCall => self.execute_static_call(&target_contract, &function, &arguments, gas_limit).await,
            CallType::Create => self.execute_create(&target_contract, &arguments, gas_limit).await,
        };

        // Remove from call stack
        {
            let mut call_stack = self.call_stack.write().await;
            call_stack.pop();
        }

        // Record call history
        let call_record = CallRecord {
            call_id,
            caller,
            target,
            function,
            arguments,
            return_value: result.as_ref().ok().and_then(|r| r.return_value.clone()),
            gas_used: result.as_ref().map(|r| r.gas_used).unwrap_or(0),
            success: result.is_ok(),
            error: result.as_ref().err().map(|e| e.to_string()),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            call_type,
        };

        {
            let mut call_history = self.call_history.write().await;
            call_history.push(call_record);
        }

        result
    }

    /// Execute regular contract call
    async fn execute_call(
        &self,
        contract: &mut SmartContract,
        function: &str,
        arguments: &[Value],
        gas_limit: u64,
    ) -> Result<CallResult> {
        // Create execution context
        let context = ExecutionContext {
            caller: "inter_contract_caller".to_string(), // Would be actual caller
            value: 0,
            gas_limit,
            block_number: 1, // Would be actual block number
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            block_hash: "0x0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        };

        // Execute function
        match contract.execute_function(function, arguments.to_vec(), context) {
            Ok(return_value) => Ok(CallResult {
                return_value: Some(return_value),
                gas_used: gas_limit / 2, // Simplified gas calculation
                success: true,
                error: None,
                events: Vec::new(),
            }),
            Err(e) => Ok(CallResult {
                return_value: None,
                gas_used: gas_limit / 4,
                success: false,
                error: Some(e.to_string()),
                events: Vec::new(),
            }),
        }
    }

    /// Execute delegate call
    async fn execute_delegate_call(
        &self,
        contract: &SmartContract,
        function: &str,
        arguments: &[Value],
        gas_limit: u64,
    ) -> Result<CallResult> {
        // Delegate call executes in the caller's context
        // This means the target contract's code runs but with caller's storage
        
        // For now, treat it like a regular call
        // In a full implementation, you'd need to handle storage context switching
        let mut contract = contract.clone();
        self.execute_call(&mut contract, function, arguments, gas_limit).await
    }

    /// Execute static call (read-only)
    async fn execute_static_call(
        &self,
        contract: &SmartContract,
        function: &str,
        arguments: &[Value],
        gas_limit: u64,
    ) -> Result<CallResult> {
        // Static call is read-only, no state changes allowed
        // Check if function is view/pure
        let is_view_function = function.starts_with("get_") || function.starts_with("view_");
        
        if !is_view_function {
            return Ok(CallResult {
                return_value: None,
                gas_used: 0,
                success: false,
                error: Some("Static call can only call view/pure functions".to_string()),
                events: Vec::new(),
            });
        }

        let mut contract = contract.clone();
        self.execute_call(&mut contract, function, arguments, gas_limit).await
    }

    /// Execute contract creation
    async fn execute_create(
        &self,
        contract: &SmartContract,
        arguments: &[Value],
        gas_limit: u64,
    ) -> Result<CallResult> {
        // Create new contract instance
        let new_contract = SmartContract {
            address: self.generate_contract_address(&contract.address),
            name: contract.name.clone(),
            bytecode: contract.bytecode.clone(),
            abi: contract.abi.clone(),
            creator: contract.creator.clone(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            gas_limit: contract.gas_limit,
            storage: HashMap::new(),
            code_hash: contract.code_hash.clone(),
        };

        // Register the new contract
        self.register_contract(new_contract.clone()).await?;

        Ok(CallResult {
            return_value: Some(Value::Address(new_contract.address)),
            gas_used: gas_limit / 2,
            success: true,
            error: None,
            events: Vec::new(),
        })
    }

    /// Get call stack
    pub async fn get_call_stack(&self) -> Vec<CallFrame> {
        self.call_stack.read().await.clone()
    }

    /// Get call history
    pub async fn get_call_history(&self, limit: Option<usize>) -> Vec<CallRecord> {
        let history = self.call_history.read().await;
        if let Some(limit) = limit {
            history.iter().rev().take(limit).cloned().collect()
        } else {
            history.clone()
        }
    }

    /// Get call history for specific contract
    pub async fn get_contract_call_history(&self, contract_address: &str, limit: Option<usize>) -> Vec<CallRecord> {
        let history = self.call_history.read().await;
        let filtered: Vec<CallRecord> = history
            .iter()
            .filter(|record| record.target == contract_address || record.caller == contract_address)
            .cloned()
            .collect();

        if let Some(limit) = limit {
            filtered.iter().rev().take(limit).cloned().collect()
        } else {
            filtered
        }
    }

    /// Get call statistics
    pub async fn get_call_stats(&self) -> Result<CallStats> {
        let history = self.call_history.read().await;
        let registry = self.contract_registry.read().await;

        let total_calls = history.len();
        let successful_calls = history.iter().filter(|r| r.success).count();
        let failed_calls = total_calls - successful_calls;

        let mut calls_by_contract = HashMap::new();
        for record in history.iter() {
            *calls_by_contract.entry(record.target.clone()).or_insert(0) += 1;
        }

        let mut calls_by_type = HashMap::new();
        for record in history.iter() {
            *calls_by_type.entry(record.call_type.clone()).or_insert(0) += 1;
        }

        let total_gas_used: u64 = history.iter().map(|r| r.gas_used).sum();

        Ok(CallStats {
            total_calls,
            successful_calls,
            failed_calls,
            total_contracts: registry.len(),
            calls_by_contract,
            calls_by_type,
            total_gas_used,
        })
    }

    /// Generate call ID
    fn generate_call_id(&self, caller: &str, target: &str, function: &str) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(caller.as_bytes());
        hasher.update(target.as_bytes());
        hasher.update(function.as_bytes());
        hasher.update(&std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_be_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Generate contract address
    fn generate_contract_address(&self, creator: &str) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(creator.as_bytes());
        hasher.update(&std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_be_bytes());
        format!("{:x}", hasher.finalize())
    }
}

/// Call statistics
#[derive(Debug, Clone)]
pub struct CallStats {
    pub total_calls: usize,
    pub successful_calls: usize,
    pub failed_calls: usize,
    pub total_contracts: usize,
    pub calls_by_contract: HashMap<String, usize>,
    pub calls_by_type: HashMap<CallType, usize>,
    pub total_gas_used: u64,
}

impl Default for InterContractManager {
    fn default() -> Self {
        Self::new(10, 1000000) // Max 10 call depth, 1M gas limit
    }
}
