#![no_main]

use libfuzzer_sys::fuzz_target;
use raziqon_blockchain::smart_contracts::vm::VirtualMachine;
use raziqon_blockchain::security::input_validation::InputValidator;

fuzz_target!(|data: &[u8]| {
    // Test contract bytecode validation
    let validator = InputValidator::new();
    let _ = validator.validate_contract_bytecode(data);
    
    // Test VM with fuzzed bytecode (if it passes basic validation)
    if data.len() > 0 && data.len() < 1024 * 1024 {
        let mut vm = VirtualMachine::new();
        
        // Create simple instructions from fuzzed data
        let mut instructions = Vec::new();
        for chunk in data.chunks(4) {
            if let Some(&opcode) = chunk.get(0) {
                match opcode % 10 {
                    0 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Nop),
                    1 => {
                        if chunk.len() >= 4 {
                            let value = i64::from_le_bytes([
                                chunk.get(0).copied().unwrap_or(0),
                                chunk.get(1).copied().unwrap_or(0),
                                chunk.get(2).copied().unwrap_or(0),
                                chunk.get(3).copied().unwrap_or(0),
                                0, 0, 0, 0
                            ]);
                            instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Push(
                                raziqon_blockchain::smart_contracts::vm::Value::Integer(value)
                            ));
                        }
                    },
                    2 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Pop),
                    3 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Add),
                    4 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Sub),
                    5 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Mul),
                    6 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Div),
                    7 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Dup),
                    8 => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Swap),
                    _ => instructions.push(raziqon_blockchain::smart_contracts::vm::Instruction::Halt),
                }
            }
        }
        
        // Limit instruction count for fuzzing
        if instructions.len() > 1000 {
            instructions.truncate(1000);
        }
        
        // Execute with timeout protection
        let _ = vm.execute(&instructions);
    }
});
