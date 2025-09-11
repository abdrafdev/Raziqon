#!/usr/bin/env python3
"""
Validator Management System for Raziqon Blockchain
Handles validator registration, staking, and lifecycle management
"""

import json
import hashlib
import secrets
import argparse
import sys
import os
import subprocess
import time
from datetime import datetime, timezone
from typing import Dict, List, Optional, Any, Tuple
from pathlib import Path
import requests
from dataclasses import dataclass, asdict

@dataclass
class ValidatorInfo:
    """Validator information structure"""
    address: str
    public_key: str
    stake: str
    commission: float
    status: str
    registration_height: int
    last_activity_height: int
    missed_blocks: int
    proposed_blocks: int
    slashing_events: List[Dict[str, Any]]
    
    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)

@dataclass
class StakingTransaction:
    """Staking transaction structure"""
    validator_address: str
    delegator_address: str
    amount: str
    transaction_type: str  # stake, unstake, redelegate
    timestamp: int
    transaction_hash: Optional[str] = None

class ValidatorManager:
    """Comprehensive validator management system"""
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.validators_file = config.get('validators_file', 'validators.json')
        self.api_endpoint = config.get('api_endpoint', 'http://localhost:8080/api/v1')
        self.chain_id = config.get('chain_id', 'raziqon-mainnet-1')
        self.min_stake = int(config.get('min_stake', '1000000000000000000000'))
        self.max_validators = config.get('max_validators', 21)
        
    def generate_validator_keys(self) -> Tuple[str, str, str]:
        """Generate Ed25519 key pair for validator"""
        try:
            # Generate private key (32 bytes)
            private_key = secrets.token_bytes(32)
            private_key_hex = private_key.hex()
            
            # For Ed25519, we'll simulate public key generation
            # In production, this would use proper Ed25519 crypto library
            public_key_bytes = hashlib.sha256(private_key).digest()
            public_key_hex = public_key_bytes.hex()
            
            # Generate address from public key
            address_bytes = hashlib.sha256(public_key_bytes).digest()
            address_hex = address_bytes.hex()
            
            return private_key_hex, public_key_hex, address_hex
            
        except Exception as e:
            raise Exception(f"Failed to generate validator keys: {e}")
    
    def load_validators(self) -> List[ValidatorInfo]:
        """Load validators from storage"""
        if not os.path.exists(self.validators_file):
            return []
        
        try:
            with open(self.validators_file, 'r') as f:
                data = json.load(f)
                validators = []
                for v_data in data:
                    validators.append(ValidatorInfo(**v_data))
                return validators
        except Exception as e:
            print(f"Error loading validators: {e}")
            return []
    
    def save_validators(self, validators: List[ValidatorInfo]):
        """Save validators to storage"""
        try:
            data = [v.to_dict() for v in validators]
            with open(self.validators_file, 'w') as f:
                json.dump(data, f, indent=2)
        except Exception as e:
            raise Exception(f"Failed to save validators: {e}")
    
    def register_validator(self, public_key: str, stake: str, commission: float = 0.05, 
                          moniker: str = "", website: str = "", details: str = "") -> ValidatorInfo:
        """Register a new validator"""
        
        # Validate inputs
        if not self._validate_public_key(public_key):
            raise ValueError("Invalid public key format")
        
        stake_amount = int(stake)
        if stake_amount < self.min_stake:
            raise ValueError(f"Stake amount {stake} is below minimum {self.min_stake}")
        
        if not (0 <= commission <= 1):
            raise ValueError("Commission must be between 0 and 1")
        
        # Generate address from public key
        address = self._public_key_to_address(public_key)
        
        # Check if validator already exists
        validators = self.load_validators()
        for validator in validators:
            if validator.address == address:
                raise ValueError(f"Validator with address {address} already exists")
            if validator.public_key == public_key:
                raise ValueError(f"Validator with public key {public_key} already exists")
        
        # Create new validator
        validator = ValidatorInfo(
            address=address,
            public_key=public_key,
            stake=stake,
            commission=commission,
            status="pending",
            registration_height=0,
            last_activity_height=0,
            missed_blocks=0,
            proposed_blocks=0,
            slashing_events=[]
        )
        
        # Add to validators list
        validators.append(validator)
        self.save_validators(validators)
        
        print(f"Validator registered successfully:")
        print(f"  Address: {address}")
        print(f"  Public Key: {public_key}")
        print(f"  Stake: {stake}")
        print(f"  Commission: {commission}")
        
        return validator
    
    def stake_tokens(self, validator_address: str, delegator_address: str, amount: str) -> StakingTransaction:
        """Stake tokens to a validator"""
        
        # Validate inputs
        if not self._validate_address(validator_address):
            raise ValueError("Invalid validator address")
        
        if not self._validate_address(delegator_address):
            raise ValueError("Invalid delegator address")
        
        stake_amount = int(amount)
        if stake_amount <= 0:
            raise ValueError("Stake amount must be positive")
        
        # Check if validator exists
        validators = self.load_validators()
        validator = None
        for v in validators:
            if v.address == validator_address:
                validator = v
                break
        
        if not validator:
            raise ValueError(f"Validator {validator_address} not found")
        
        if validator.status not in ["active", "pending"]:
            raise ValueError(f"Cannot stake to validator with status: {validator.status}")
        
        # Create staking transaction
        transaction = StakingTransaction(
            validator_address=validator_address,
            delegator_address=delegator_address,
            amount=amount,
            transaction_type="stake",
            timestamp=int(datetime.now(timezone.utc).timestamp())
        )
        
        # Update validator stake if self-staking
        if delegator_address == validator_address:
            current_stake = int(validator.stake)
            validator.stake = str(current_stake + stake_amount)
            self.save_validators(validators)
        
        print(f"Staking transaction created:")
        print(f"  Validator: {validator_address}")
        print(f"  Delegator: {delegator_address}")
        print(f"  Amount: {amount}")
        print(f"  Type: stake")
        
        return transaction
    
    def unstake_tokens(self, validator_address: str, delegator_address: str, amount: str) -> StakingTransaction:
        """Unstake tokens from a validator"""
        
        # Validate inputs
        if not self._validate_address(validator_address):
            raise ValueError("Invalid validator address")
        
        if not self._validate_address(delegator_address):
            raise ValueError("Invalid delegator address")
        
        unstake_amount = int(amount)
        if unstake_amount <= 0:
            raise ValueError("Unstake amount must be positive")
        
        # Check if validator exists
        validators = self.load_validators()
        validator = None
        for v in validators:
            if v.address == validator_address:
                validator = v
                break
        
        if not validator:
            raise ValueError(f"Validator {validator_address} not found")
        
        # Create unstaking transaction
        transaction = StakingTransaction(
            validator_address=validator_address,
            delegator_address=delegator_address,
            amount=amount,
            transaction_type="unstake",
            timestamp=int(datetime.now(timezone.utc).timestamp())
        )
        
        # Update validator stake if self-unstaking
        if delegator_address == validator_address:
            current_stake = int(validator.stake)
            new_stake = current_stake - unstake_amount
            
            if new_stake < 0:
                raise ValueError("Cannot unstake more than current stake")
            
            if new_stake < self.min_stake:
                print(f"Warning: Remaining stake {new_stake} is below minimum {self.min_stake}")
                validator.status = "inactive"
            
            validator.stake = str(new_stake)
            self.save_validators(validators)
        
        print(f"Unstaking transaction created:")
        print(f"  Validator: {validator_address}")
        print(f"  Delegator: {delegator_address}")
        print(f"  Amount: {amount}")
        print(f"  Type: unstake")
        
        return transaction
    
    def update_validator_commission(self, validator_address: str, new_commission: float):
        """Update validator commission rate"""
        
        if not (0 <= new_commission <= 1):
            raise ValueError("Commission must be between 0 and 1")
        
        validators = self.load_validators()
        validator = None
        for v in validators:
            if v.address == validator_address:
                validator = v
                break
        
        if not validator:
            raise ValueError(f"Validator {validator_address} not found")
        
        old_commission = validator.commission
        validator.commission = new_commission
        self.save_validators(validators)
        
        print(f"Commission updated for validator {validator_address}")
        print(f"  Old commission: {old_commission}")
        print(f"  New commission: {new_commission}")
    
    def get_validator_info(self, validator_address: str) -> Optional[ValidatorInfo]:
        """Get detailed validator information"""
        validators = self.load_validators()
        for validator in validators:
            if validator.address == validator_address:
                return validator
        return None
    
    def list_validators(self, status_filter: Optional[str] = None) -> List[ValidatorInfo]:
        """List all validators with optional status filter"""
        validators = self.load_validators()
        
        if status_filter:
            validators = [v for v in validators if v.status == status_filter]
        
        # Sort by stake descending
        validators.sort(key=lambda v: int(v.stake), reverse=True)
        
        return validators
    
    def get_validator_set(self) -> List[ValidatorInfo]:
        """Get current active validator set"""
        validators = self.list_validators("active")
        return validators[:self.max_validators]
    
    def slash_validator(self, validator_address: str, reason: str, penalty_rate: float):
        """Slash a validator for misbehavior"""
        
        if not (0 <= penalty_rate <= 1):
            raise ValueError("Penalty rate must be between 0 and 1")
        
        validators = self.load_validators()
        validator = None
        for v in validators:
            if v.address == validator_address:
                validator = v
                break
        
        if not validator:
            raise ValueError(f"Validator {validator_address} not found")
        
        # Calculate penalty
        current_stake = int(validator.stake)
        penalty_amount = int(current_stake * penalty_rate)
        new_stake = current_stake - penalty_amount
        
        # Create slashing event
        slashing_event = {
            "timestamp": int(datetime.now(timezone.utc).timestamp()),
            "reason": reason,
            "penalty_rate": penalty_rate,
            "penalty_amount": str(penalty_amount),
            "stake_before": str(current_stake),
            "stake_after": str(new_stake)
        }
        
        # Update validator
        validator.stake = str(new_stake)
        validator.slashing_events.append(slashing_event)
        
        # Check if validator should be jailed
        if new_stake < self.min_stake or penalty_rate > 0.1:
            validator.status = "jailed"
        
        self.save_validators(validators)
        
        print(f"Validator {validator_address} slashed:")
        print(f"  Reason: {reason}")
        print(f"  Penalty rate: {penalty_rate}")
        print(f"  Penalty amount: {penalty_amount}")
        print(f"  New stake: {new_stake}")
        print(f"  Status: {validator.status}")
    
    def unjail_validator(self, validator_address: str):
        """Unjail a validator"""
        validators = self.load_validators()
        validator = None
        for v in validators:
            if v.address == validator_address:
                validator = v
                break
        
        if not validator:
            raise ValueError(f"Validator {validator_address} not found")
        
        if validator.status != "jailed":
            raise ValueError(f"Validator {validator_address} is not jailed")
        
        # Check if validator meets requirements to be unjailed
        current_stake = int(validator.stake)
        if current_stake < self.min_stake:
            raise ValueError(f"Validator stake {current_stake} is below minimum {self.min_stake}")
        
        validator.status = "active"
        self.save_validators(validators)
        
        print(f"Validator {validator_address} unjailed and reactivated")
    
    def export_genesis_validators(self, output_file: str):
        """Export validators for genesis block"""
        active_validators = self.list_validators("active")
        
        # Limit to max validators for genesis
        genesis_validators = active_validators[:self.max_validators]
        
        # Format for genesis
        genesis_data = []
        for validator in genesis_validators:
            genesis_data.append({
                "address": validator.address,
                "publicKey": validator.public_key,
                "stake": validator.stake,
                "commission": validator.commission,
                "status": "active"
            })
        
        with open(output_file, 'w') as f:
            json.dump(genesis_data, f, indent=2)
        
        print(f"Exported {len(genesis_data)} validators to {output_file}")
    
    def sync_with_blockchain(self):
        """Sync validator information with blockchain state"""
        try:
            # Get current validator set from blockchain
            response = requests.get(f"{self.api_endpoint}/validators")
            if response.status_code != 200:
                raise Exception(f"Failed to fetch validators from blockchain: {response.status_code}")
            
            blockchain_validators = response.json()
            local_validators = self.load_validators()
            
            # Update local validators with blockchain data
            updated = False
            for bc_validator in blockchain_validators:
                for local_validator in local_validators:
                    if local_validator.address == bc_validator["address"]:
                        # Update fields from blockchain
                        if local_validator.last_activity_height != bc_validator.get("lastActivityHeight", 0):
                            local_validator.last_activity_height = bc_validator.get("lastActivityHeight", 0)
                            updated = True
                        
                        if local_validator.missed_blocks != bc_validator.get("missedBlocks", 0):
                            local_validator.missed_blocks = bc_validator.get("missedBlocks", 0)
                            updated = True
                        
                        if local_validator.proposed_blocks != bc_validator.get("proposedBlocks", 0):
                            local_validator.proposed_blocks = bc_validator.get("proposedBlocks", 0)
                            updated = True
                        
                        if local_validator.status != bc_validator.get("status", "unknown"):
                            local_validator.status = bc_validator.get("status", "unknown")
                            updated = True
                        
                        break
            
            if updated:
                self.save_validators(local_validators)
                print("Validator information synced with blockchain")
            else:
                print("Validator information is up to date")
                
        except requests.RequestException as e:
            print(f"Failed to sync with blockchain: {e}")
        except Exception as e:
            print(f"Error during sync: {e}")
    
    def _validate_public_key(self, public_key: str) -> bool:
        """Validate Ed25519 public key format"""
        try:
            if public_key.startswith('0x'):
                public_key = public_key[2:]
            
            if len(public_key) != 64:
                return False
                
            int(public_key, 16)
            return True
        except ValueError:
            return False
    
    def _validate_address(self, address: str) -> bool:
        """Validate blockchain address format"""
        try:
            if address.startswith('0x'):
                address = address[2:]
            
            if len(address) != 64:
                return False
                
            int(address, 16)
            return True
        except ValueError:
            return False
    
    def _public_key_to_address(self, public_key: str) -> str:
        """Convert public key to blockchain address"""
        if public_key.startswith('0x'):
            public_key = public_key[2:]
        
        # Simple address derivation (in production, use proper cryptographic derivation)
        public_key_bytes = bytes.fromhex(public_key)
        address_bytes = hashlib.sha256(public_key_bytes).digest()
        return address_bytes.hex()

def main():
    parser = argparse.ArgumentParser(description='Raziqon Validator Management System')
    parser.add_argument('--config', '-c', help='Configuration file', default='validator-config.json')
    
    subparsers = parser.add_subparsers(dest='command', help='Available commands')
    
    # Generate keys
    keys_parser = subparsers.add_parser('generate-keys', help='Generate validator key pair')
    keys_parser.add_argument('--output', '-o', help='Output file for keys', default='validator-keys.json')
    
    # Register validator
    register_parser = subparsers.add_parser('register', help='Register new validator')
    register_parser.add_argument('--public-key', required=True, help='Validator public key')
    register_parser.add_argument('--stake', required=True, help='Initial stake amount')
    register_parser.add_argument('--commission', type=float, default=0.05, help='Commission rate (0-1)')
    register_parser.add_argument('--moniker', default='', help='Validator moniker')
    
    # Stake tokens
    stake_parser = subparsers.add_parser('stake', help='Stake tokens to validator')
    stake_parser.add_argument('--validator', required=True, help='Validator address')
    stake_parser.add_argument('--delegator', required=True, help='Delegator address')
    stake_parser.add_argument('--amount', required=True, help='Stake amount')
    
    # Unstake tokens
    unstake_parser = subparsers.add_parser('unstake', help='Unstake tokens from validator')
    unstake_parser.add_argument('--validator', required=True, help='Validator address')
    unstake_parser.add_argument('--delegator', required=True, help='Delegator address')
    unstake_parser.add_argument('--amount', required=True, help='Unstake amount')
    
    # Update commission
    commission_parser = subparsers.add_parser('update-commission', help='Update validator commission')
    commission_parser.add_argument('--validator', required=True, help='Validator address')
    commission_parser.add_argument('--commission', type=float, required=True, help='New commission rate (0-1)')
    
    # List validators
    list_parser = subparsers.add_parser('list', help='List validators')
    list_parser.add_argument('--status', help='Filter by status')
    list_parser.add_argument('--format', choices=['table', 'json'], default='table', help='Output format')
    
    # Get validator info
    info_parser = subparsers.add_parser('info', help='Get validator information')
    info_parser.add_argument('--validator', required=True, help='Validator address')
    
    # Slash validator
    slash_parser = subparsers.add_parser('slash', help='Slash validator')
    slash_parser.add_argument('--validator', required=True, help='Validator address')
    slash_parser.add_argument('--reason', required=True, help='Slashing reason')
    slash_parser.add_argument('--penalty', type=float, required=True, help='Penalty rate (0-1)')
    
    # Unjail validator
    unjail_parser = subparsers.add_parser('unjail', help='Unjail validator')
    unjail_parser.add_argument('--validator', required=True, help='Validator address')
    
    # Export genesis
    export_parser = subparsers.add_parser('export-genesis', help='Export validators for genesis')
    export_parser.add_argument('--output', '-o', required=True, help='Output file')
    
    # Sync with blockchain
    sync_parser = subparsers.add_parser('sync', help='Sync with blockchain state')
    
    args = parser.parse_args()
    
    if not args.command:
        parser.print_help()
        sys.exit(1)
    
    # Load configuration
    config = {}
    if os.path.exists(args.config):
        with open(args.config, 'r') as f:
            config = json.load(f)
    
    # Initialize manager
    manager = ValidatorManager(config)
    
    try:
        if args.command == 'generate-keys':
            private_key, public_key, address = manager.generate_validator_keys()
            
            keys_data = {
                "privateKey": private_key,
                "publicKey": public_key,
                "address": address,
                "generatedAt": datetime.now(timezone.utc).isoformat()
            }
            
            with open(args.output, 'w') as f:
                json.dump(keys_data, f, indent=2)
            
            print(f"Validator keys generated and saved to {args.output}")
            print(f"Address: {address}")
            print(f"Public Key: {public_key}")
            print("⚠️  Keep the private key secure and never share it!")
        
        elif args.command == 'register':
            validator = manager.register_validator(
                public_key=args.public_key,
                stake=args.stake,
                commission=args.commission,
                moniker=args.moniker
            )
        
        elif args.command == 'stake':
            transaction = manager.stake_tokens(
                validator_address=args.validator,
                delegator_address=args.delegator,
                amount=args.amount
            )
        
        elif args.command == 'unstake':
            transaction = manager.unstake_tokens(
                validator_address=args.validator,
                delegator_address=args.delegator,
                amount=args.amount
            )
        
        elif args.command == 'update-commission':
            manager.update_validator_commission(
                validator_address=args.validator,
                new_commission=args.commission
            )
        
        elif args.command == 'list':
            validators = manager.list_validators(args.status)
            
            if args.format == 'json':
                print(json.dumps([v.to_dict() for v in validators], indent=2))
            else:
                print(f"{'Address':<66} {'Status':<10} {'Stake':<20} {'Commission':<10} {'Blocks':<10}")
                print("-" * 120)
                for v in validators:
                    print(f"{v.address:<66} {v.status:<10} {v.stake:<20} {v.commission:<10.3f} {v.proposed_blocks:<10}")
        
        elif args.command == 'info':
            validator = manager.get_validator_info(args.validator)
            if validator:
                print(json.dumps(validator.to_dict(), indent=2))
            else:
                print(f"Validator {args.validator} not found")
                sys.exit(1)
        
        elif args.command == 'slash':
            manager.slash_validator(
                validator_address=args.validator,
                reason=args.reason,
                penalty_rate=args.penalty
            )
        
        elif args.command == 'unjail':
            manager.unjail_validator(args.validator)
        
        elif args.command == 'export-genesis':
            manager.export_genesis_validators(args.output)
        
        elif args.command == 'sync':
            manager.sync_with_blockchain()
    
    except Exception as e:
        print(f"Error: {e}")
        sys.exit(1)

if __name__ == '__main__':
    main()
