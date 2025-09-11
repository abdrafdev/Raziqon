#!/usr/bin/env python3
"""
Genesis Block Generator for Raziqon Blockchain
Generates deterministic genesis blocks with validator configurations
"""

import json
import hashlib
import secrets
import argparse
import sys
import os
from datetime import datetime, timezone
from typing import Dict, List, Optional, Any
from pathlib import Path

# Configuration constants
DEFAULT_CHAIN_ID = "raziqon-mainnet-1"
DEFAULT_NETWORK_ID = "1"
DEFAULT_BLOCK_TIME = 12
DEFAULT_EPOCH_LENGTH = 30000
DEFAULT_VALIDATOR_SET_SIZE = 21
DEFAULT_MIN_STAKE = "1000000000000000000000"  # 1000 tokens with 18 decimals
DEFAULT_TOTAL_SUPPLY = "1000000000000000000000000000"  # 1 billion tokens
DEFAULT_DIFFICULTY = "0x1000000"
DEFAULT_GAS_LIMIT = "0x8000000"

class GenesisGenerator:
    """Genesis block generator with deterministic output"""
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.validators = []
        self.allocations = {}
        
    def add_validator(self, public_key: str, address: str, stake: str, commission: float = 0.05):
        """Add a validator to the genesis block"""
        if not self._validate_public_key(public_key):
            raise ValueError(f"Invalid public key format: {public_key}")
        
        if not self._validate_address(address):
            raise ValueError(f"Invalid address format: {address}")
            
        if int(stake) < int(DEFAULT_MIN_STAKE):
            raise ValueError(f"Stake {stake} is below minimum {DEFAULT_MIN_STAKE}")
            
        validator = {
            "address": address,
            "publicKey": public_key,
            "stake": stake,
            "commission": commission,
            "status": "active",
            "registrationHeight": 0,
            "lastActivityHeight": 0,
            "missedBlocks": 0,
            "proposedBlocks": 0,
            "slashingEvents": []
        }
        
        self.validators.append(validator)
        
        # Add validator stake to allocations
        if address not in self.allocations:
            self.allocations[address] = "0"
        
        current_balance = int(self.allocations[address])
        self.allocations[address] = str(current_balance + int(stake))
        
    def add_allocation(self, address: str, amount: str):
        """Add token allocation to genesis"""
        if not self._validate_address(address):
            raise ValueError(f"Invalid address format: {address}")
            
        if address not in self.allocations:
            self.allocations[address] = "0"
            
        current_balance = int(self.allocations[address])
        self.allocations[address] = str(current_balance + int(amount))
        
    def _validate_public_key(self, public_key: str) -> bool:
        """Validate Ed25519 public key format"""
        try:
            # Remove 0x prefix if present
            if public_key.startswith('0x'):
                public_key = public_key[2:]
            
            # Ed25519 public keys are 32 bytes (64 hex characters)
            if len(public_key) != 64:
                return False
                
            # Check if it's valid hex
            int(public_key, 16)
            return True
        except ValueError:
            return False
            
    def _validate_address(self, address: str) -> bool:
        """Validate blockchain address format"""
        try:
            # Remove 0x prefix if present
            if address.startswith('0x'):
                address = address[2:]
            
            # Addresses are 32 bytes (64 hex characters)
            if len(address) != 64:
                return False
                
            # Check if it's valid hex
            int(address, 16)
            return True
        except ValueError:
            return False
            
    def _calculate_merkle_root(self, transactions: List[str]) -> str:
        """Calculate Merkle root of transactions"""
        if not transactions:
            return "0" * 64
            
        # For genesis block, we'll use a simple hash of all transactions
        combined = "".join(sorted(transactions))
        return hashlib.sha256(combined.encode()).hexdigest()
        
    def _generate_genesis_hash(self, genesis_data: Dict[str, Any]) -> str:
        """Generate deterministic hash for genesis block"""
        # Create a canonical representation
        canonical = json.dumps(genesis_data, sort_keys=True, separators=(',', ':'))
        return hashlib.sha256(canonical.encode()).hexdigest()
        
    def generate_genesis(self) -> Dict[str, Any]:
        """Generate the complete genesis block"""
        timestamp = int(datetime.now(timezone.utc).timestamp())
        
        # Sort validators by stake (descending) then by address (ascending) for determinism
        sorted_validators = sorted(
            self.validators, 
            key=lambda v: (-int(v["stake"]), v["address"])
        )
        
        # Limit to validator set size
        max_validators = self.config.get("validatorSetSize", DEFAULT_VALIDATOR_SET_SIZE)
        active_validators = sorted_validators[:max_validators]
        
        # Calculate total supply
        total_allocated = sum(int(amount) for amount in self.allocations.values())
        total_supply = self.config.get("totalSupply", DEFAULT_TOTAL_SUPPLY)
        
        if total_allocated > int(total_supply):
            raise ValueError(f"Total allocated ({total_allocated}) exceeds total supply ({total_supply})")
        
        # Genesis transactions (validator registrations)
        genesis_transactions = []
        for i, validator in enumerate(active_validators):
            tx = {
                "hash": hashlib.sha256(f"genesis_validator_{i}_{validator['address']}".encode()).hexdigest(),
                "type": "validator_registration",
                "validator": validator["address"],
                "publicKey": validator["publicKey"],
                "stake": validator["stake"],
                "commission": validator["commission"],
                "nonce": 0,
                "gasLimit": "21000",
                "gasPrice": "0",
                "signature": "genesis_signature"
            }
            genesis_transactions.append(tx)
        
        # Create genesis block structure
        genesis = {
            "config": {
                "chainId": self.config.get("chainId", DEFAULT_CHAIN_ID),
                "networkId": self.config.get("networkId", DEFAULT_NETWORK_ID),
                "blockTime": self.config.get("blockTime", DEFAULT_BLOCK_TIME),
                "epochLength": self.config.get("epochLength", DEFAULT_EPOCH_LENGTH),
                "validatorSetSize": max_validators,
                "minStakeAmount": self.config.get("minStakeAmount", DEFAULT_MIN_STAKE),
                "totalSupply": total_supply,
                "consensusEngine": "pos_enhanced",
                "forkConfig": {
                    "byzantiumBlock": 0,
                    "constantinopleBlock": 0,
                    "petersburgBlock": 0,
                    "istanbulBlock": 0,
                    "berlinBlock": 0,
                    "londonBlock": 0
                },
                "slashingConfig": {
                    "downtime": {
                        "threshold": 0.05,
                        "penalty": 0.01,
                        "jailDuration": 86400  # 24 hours
                    },
                    "doubleSign": {
                        "penalty": 0.05,
                        "jailDuration": 604800  # 7 days
                    },
                    "invalidProposal": {
                        "penalty": 0.001,
                        "jailDuration": 3600  # 1 hour
                    }
                },
                "governanceConfig": {
                    "votingPeriod": 604800,  # 7 days
                    "executionDelay": 172800,  # 2 days
                    "proposalThreshold": "100000000000000000000000",  # 100k tokens
                    "quorumThreshold": 0.4,
                    "passingThreshold": 0.5
                }
            },
            "timestamp": timestamp,
            "difficulty": self.config.get("difficulty", DEFAULT_DIFFICULTY),
            "gasLimit": self.config.get("gasLimit", DEFAULT_GAS_LIMIT),
            "alloc": self.allocations,
            "validators": active_validators,
            "transactions": genesis_transactions,
            "extraData": {
                "generator": "raziqon-genesis-generator",
                "version": "1.0.0",
                "generatedAt": datetime.now(timezone.utc).isoformat(),
                "totalValidators": len(active_validators),
                "totalAllocations": len(self.allocations),
                "totalSupply": total_supply
            }
        }
        
        # Calculate block hash
        block_data = {
            "index": 0,
            "previousHash": "0" * 64,
            "timestamp": timestamp,
            "transactions": [tx["hash"] for tx in genesis_transactions],
            "merkleRoot": self._calculate_merkle_root([tx["hash"] for tx in genesis_transactions]),
            "difficulty": genesis["difficulty"],
            "nonce": 0
        }
        
        genesis["hash"] = self._generate_genesis_hash(block_data)
        genesis["block"] = block_data
        
        return genesis
        
    def validate_genesis(self, genesis: Dict[str, Any]) -> List[str]:
        """Validate genesis block for common issues"""
        issues = []
        
        # Check required fields
        required_fields = ["config", "timestamp", "alloc", "validators", "hash"]
        for field in required_fields:
            if field not in genesis:
                issues.append(f"Missing required field: {field}")
        
        # Validate config
        if "config" in genesis:
            config = genesis["config"]
            if "chainId" not in config:
                issues.append("Missing chainId in config")
            if "minStakeAmount" not in config:
                issues.append("Missing minStakeAmount in config")
        
        # Validate validators
        if "validators" in genesis:
            validators = genesis["validators"]
            if len(validators) == 0:
                issues.append("No validators in genesis block")
            
            addresses = set()
            public_keys = set()
            
            for i, validator in enumerate(validators):
                # Check for duplicates
                if validator["address"] in addresses:
                    issues.append(f"Duplicate validator address: {validator['address']}")
                addresses.add(validator["address"])
                
                if validator["publicKey"] in public_keys:
                    issues.append(f"Duplicate validator public key: {validator['publicKey']}")
                public_keys.add(validator["publicKey"])
                
                # Validate stake
                try:
                    stake = int(validator["stake"])
                    min_stake = int(genesis["config"]["minStakeAmount"])
                    if stake < min_stake:
                        issues.append(f"Validator {validator['address']} stake {stake} below minimum {min_stake}")
                except ValueError:
                    issues.append(f"Invalid stake amount for validator {validator['address']}")
        
        # Validate allocations
        if "alloc" in genesis:
            total_allocated = 0
            for address, amount in genesis["alloc"].items():
                try:
                    balance = int(amount)
                    if balance < 0:
                        issues.append(f"Negative balance for address {address}")
                    total_allocated += balance
                except ValueError:
                    issues.append(f"Invalid balance amount for address {address}")
            
            # Check against total supply
            if "config" in genesis and "totalSupply" in genesis["config"]:
                try:
                    total_supply = int(genesis["config"]["totalSupply"])
                    if total_allocated > total_supply:
                        issues.append(f"Total allocated ({total_allocated}) exceeds total supply ({total_supply})")
                except ValueError:
                    issues.append("Invalid total supply amount")
        
        return issues

def load_config_file(config_path: str) -> Dict[str, Any]:
    """Load configuration from JSON file"""
    try:
        with open(config_path, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        print(f"Error: Configuration file not found: {config_path}")
        sys.exit(1)
    except json.JSONDecodeError as e:
        print(f"Error: Invalid JSON in configuration file: {e}")
        sys.exit(1)

def load_validators_file(validators_path: str) -> List[Dict[str, Any]]:
    """Load validators from JSON file"""
    try:
        with open(validators_path, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        print(f"Error: Validators file not found: {validators_path}")
        sys.exit(1)
    except json.JSONDecodeError as e:
        print(f"Error: Invalid JSON in validators file: {e}")
        sys.exit(1)

def load_allocations_file(allocations_path: str) -> Dict[str, str]:
    """Load token allocations from JSON file"""
    try:
        with open(allocations_path, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        print(f"Error: Allocations file not found: {allocations_path}")
        sys.exit(1)
    except json.JSONDecodeError as e:
        print(f"Error: Invalid JSON in allocations file: {e}")
        sys.exit(1)

def main():
    parser = argparse.ArgumentParser(description='Generate Raziqon Blockchain Genesis Block')
    parser.add_argument('--config', '-c', help='Configuration file (JSON)', default='genesis-config.json')
    parser.add_argument('--validators', '-v', help='Validators file (JSON)', required=True)
    parser.add_argument('--allocations', '-a', help='Token allocations file (JSON)')
    parser.add_argument('--output', '-o', help='Output file for genesis block', default='genesis.json')
    parser.add_argument('--chain-id', help='Override chain ID')
    parser.add_argument('--network-id', help='Override network ID')
    parser.add_argument('--validate', action='store_true', help='Validate genesis block after generation')
    parser.add_argument('--pretty', action='store_true', help='Pretty print JSON output')
    
    args = parser.parse_args()
    
    # Load configuration
    config = {}
    if os.path.exists(args.config):
        config = load_config_file(args.config)
    
    # Override with command line arguments
    if args.chain_id:
        config['chainId'] = args.chain_id
    if args.network_id:
        config['networkId'] = args.network_id
    
    # Initialize generator
    generator = GenesisGenerator(config)
    
    # Load validators
    validators_data = load_validators_file(args.validators)
    for validator in validators_data:
        generator.add_validator(
            public_key=validator['publicKey'],
            address=validator['address'],
            stake=validator['stake'],
            commission=validator.get('commission', 0.05)
        )
    
    # Load allocations if provided
    if args.allocations and os.path.exists(args.allocations):
        allocations_data = load_allocations_file(args.allocations)
        for address, amount in allocations_data.items():
            generator.add_allocation(address, amount)
    
    try:
        # Generate genesis block
        genesis = generator.generate_genesis()
        
        # Validate if requested
        if args.validate:
            issues = generator.validate_genesis(genesis)
            if issues:
                print("Validation issues found:")
                for issue in issues:
                    print(f"  - {issue}")
                sys.exit(1)
            else:
                print("Genesis block validation passed")
        
        # Write to output file
        with open(args.output, 'w') as f:
            if args.pretty:
                json.dump(genesis, f, indent=2, sort_keys=True)
            else:
                json.dump(genesis, f, separators=(',', ':'))
        
        print(f"Genesis block generated successfully: {args.output}")
        print(f"Chain ID: {genesis['config']['chainId']}")
        print(f"Network ID: {genesis['config']['networkId']}")
        print(f"Genesis Hash: {genesis['hash']}")
        print(f"Validators: {len(genesis['validators'])}")
        print(f"Total Allocations: {len(genesis['alloc'])}")
        
        # Calculate total supply allocated
        total_allocated = sum(int(amount) for amount in genesis['alloc'].values())
        print(f"Total Supply Allocated: {total_allocated}")
        
    except Exception as e:
        print(f"Error generating genesis block: {e}")
        sys.exit(1)

if __name__ == '__main__':
    main()
