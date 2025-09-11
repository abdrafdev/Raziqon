use anyhow::{Result, anyhow};
use std::collections::HashMap;

#[allow(dead_code)]

/// Gas meter for tracking execution costs
#[derive(Debug, Clone)]
pub struct GasMeter {
    pub gas_limit: u64,
    pub gas_used: u64,
    pub gas_price: u64, // Gas price in RZQ tokens
    pub refunds: u64,
}

/// Gas costs for different operations
#[derive(Debug, Clone)]
pub struct GasCosts {
    pub base_cost: u64,
    pub instruction_costs: HashMap<String, u64>,
    pub memory_costs: HashMap<String, u64>,
    pub storage_costs: HashMap<String, u64>,
}

impl GasMeter {
    pub fn new(gas_limit: u64, gas_price: u64) -> Self {
        Self {
            gas_limit,
            gas_used: 0,
            gas_price,
            refunds: 0,
        }
    }

    /// Consume gas for an operation
    pub fn consume_gas(&mut self, amount: u64) -> Result<()> {
        if self.gas_used + amount > self.gas_limit {
            return Err(anyhow!("Out of gas: used {}, limit {}", self.gas_used + amount, self.gas_limit));
        }
        
        self.gas_used += amount;
        Ok(())
    }

    /// Refund gas (for storage operations)
    pub fn refund_gas(&mut self, amount: u64) {
        self.refunds += amount;
        if self.gas_used >= amount {
            self.gas_used -= amount;
        } else {
            self.gas_used = 0;
        }
    }

    /// Get remaining gas
    pub fn remaining_gas(&self) -> u64 {
        self.gas_limit.saturating_sub(self.gas_used)
    }

    /// Check if we have enough gas
    pub fn has_gas(&self, amount: u64) -> bool {
        self.remaining_gas() >= amount
    }

    /// Calculate total cost in RZQ tokens
    pub fn total_cost(&self) -> u64 {
        self.gas_used * self.gas_price
    }

    /// Reset gas meter
    pub fn reset(&mut self) {
        self.gas_used = 0;
        self.refunds = 0;
    }
}

impl GasCosts {
    pub fn new() -> Self {
        let mut instruction_costs = HashMap::new();
        let mut memory_costs = HashMap::new();
        let mut storage_costs = HashMap::new();

        // Instruction costs
        instruction_costs.insert("push".to_string(), 3);
        instruction_costs.insert("pop".to_string(), 2);
        instruction_costs.insert("dup".to_string(), 3);
        instruction_costs.insert("swap".to_string(), 3);
        instruction_costs.insert("add".to_string(), 3);
        instruction_costs.insert("sub".to_string(), 3);
        instruction_costs.insert("mul".to_string(), 5);
        instruction_costs.insert("div".to_string(), 5);
        instruction_costs.insert("mod".to_string(), 5);
        instruction_costs.insert("eq".to_string(), 3);
        instruction_costs.insert("ne".to_string(), 3);
        instruction_costs.insert("lt".to_string(), 3);
        instruction_costs.insert("le".to_string(), 3);
        instruction_costs.insert("gt".to_string(), 3);
        instruction_costs.insert("ge".to_string(), 3);
        instruction_costs.insert("and".to_string(), 3);
        instruction_costs.insert("or".to_string(), 3);
        instruction_costs.insert("not".to_string(), 3);
        instruction_costs.insert("load".to_string(), 3);
        instruction_costs.insert("store".to_string(), 5);
        instruction_costs.insert("jump".to_string(), 8);
        instruction_costs.insert("jump_if".to_string(), 10);
        instruction_costs.insert("jump_if_not".to_string(), 10);
        instruction_costs.insert("call".to_string(), 40);
        instruction_costs.insert("return".to_string(), 0);
        instruction_costs.insert("get_balance".to_string(), 400);
        instruction_costs.insert("transfer".to_string(), 21000);
        instruction_costs.insert("get_block_height".to_string(), 2);
        instruction_costs.insert("get_timestamp".to_string(), 2);
        instruction_costs.insert("get_caller".to_string(), 2);
        instruction_costs.insert("get_value".to_string(), 2);
        instruction_costs.insert("emit_event".to_string(), 375);
        instruction_costs.insert("halt".to_string(), 0);
        instruction_costs.insert("nop".to_string(), 0);

        // Memory costs
        memory_costs.insert("word".to_string(), 3); // 32 bytes
        memory_costs.insert("byte".to_string(), 1); // 1 byte
        memory_costs.insert("page".to_string(), 1024); // 4KB page

        // Storage costs
        storage_costs.insert("set".to_string(), 20000);
        storage_costs.insert("reset".to_string(), 5000);
        storage_costs.insert("refund".to_string(), 15000);

        Self {
            base_cost: 21000, // Base transaction cost
            instruction_costs,
            memory_costs,
            storage_costs,
        }
    }

    /// Get cost for an instruction
    pub fn get_instruction_cost(&self, instruction: &str) -> u64 {
        self.instruction_costs.get(instruction).copied().unwrap_or(self.base_cost)
    }

    /// Get cost for memory allocation
    pub fn get_memory_cost(&self, size: usize) -> u64 {
        let words = (size + 31) / 32; // Round up to nearest word
        words as u64 * self.memory_costs.get("word").copied().unwrap_or(3)
    }

    /// Get cost for storage operation
    pub fn get_storage_cost(&self, operation: &str) -> u64 {
        self.storage_costs.get(operation).copied().unwrap_or(20000)
    }

    /// Calculate total gas cost for a contract execution
    pub fn calculate_execution_cost(&self, instructions: &[String], memory_size: usize, storage_ops: usize) -> u64 {
        let mut total_cost = self.base_cost;
        
        // Instruction costs
        for instruction in instructions {
            total_cost += self.get_instruction_cost(instruction);
        }
        
        // Memory costs
        total_cost += self.get_memory_cost(memory_size);
        
        // Storage costs
        total_cost += storage_ops as u64 * self.get_storage_cost("set");
        
        total_cost
    }
}

impl Default for GasCosts {
    fn default() -> Self {
        Self::new()
    }
}

/// Gas estimation for contract execution
pub struct GasEstimator {
    pub gas_costs: GasCosts,
}

impl GasEstimator {
    pub fn new() -> Self {
        Self {
            gas_costs: GasCosts::new(),
        }
    }

    /// Estimate gas for a simple transfer
    pub fn estimate_transfer(&self) -> u64 {
        self.gas_costs.base_cost + self.gas_costs.get_instruction_cost("transfer")
    }

    /// Estimate gas for a contract deployment
    pub fn estimate_deployment(&self, code_size: usize) -> u64 {
        self.gas_costs.base_cost + 
        self.gas_costs.get_memory_cost(code_size) + 
        20000 // Additional deployment cost
    }

    /// Estimate gas for a contract call
    pub fn estimate_contract_call(&self, instruction_count: usize, memory_size: usize) -> u64 {
        self.gas_costs.base_cost + 
        (instruction_count as u64 * 10) + // Average instruction cost
        self.gas_costs.get_memory_cost(memory_size)
    }

    /// Estimate gas for a complex operation
    pub fn estimate_complex_operation(&self, 
                                    instruction_count: usize, 
                                    memory_size: usize, 
                                    storage_operations: usize) -> u64 {
        self.gas_costs.base_cost + 
        (instruction_count as u64 * 15) + // Higher average for complex ops
        self.gas_costs.get_memory_cost(memory_size) +
        (storage_operations as u64 * self.gas_costs.get_storage_cost("set"))
    }
}

impl Default for GasEstimator {
    fn default() -> Self {
        Self::new()
    }
}
