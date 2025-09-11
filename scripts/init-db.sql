-- Database initialization script for Raziqon Blockchain
-- This script sets up the basic database schema for PostgreSQL

-- Create database extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- Create schemas
CREATE SCHEMA IF NOT EXISTS blockchain;
CREATE SCHEMA IF NOT EXISTS metrics;
CREATE SCHEMA IF NOT EXISTS audit;

-- Set search path
SET search_path TO blockchain, public;

-- Blocks table
CREATE TABLE IF NOT EXISTS blockchain.blocks (
    id SERIAL PRIMARY KEY,
    block_index INTEGER NOT NULL UNIQUE,
    hash VARCHAR(64) NOT NULL UNIQUE,
    previous_hash VARCHAR(64) NOT NULL,
    merkle_root VARCHAR(64),
    timestamp BIGINT NOT NULL,
    nonce BIGINT DEFAULT 0,
    difficulty INTEGER DEFAULT 1,
    transaction_count INTEGER DEFAULT 0,
    size_bytes INTEGER,
    miner_address VARCHAR(64),
    block_reward BIGINT DEFAULT 0,
    total_fees BIGINT DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_hash CHECK (length(hash) = 64),
    CONSTRAINT valid_previous_hash CHECK (length(previous_hash) = 64 OR previous_hash = '0'),
    CONSTRAINT valid_timestamp CHECK (timestamp > 0),
    CONSTRAINT valid_difficulty CHECK (difficulty > 0)
);

-- Transactions table
CREATE TABLE IF NOT EXISTS blockchain.transactions (
    id SERIAL PRIMARY KEY,
    hash VARCHAR(64) NOT NULL UNIQUE,
    block_id INTEGER REFERENCES blockchain.blocks(id) ON DELETE CASCADE,
    block_index INTEGER,
    transaction_index INTEGER,
    from_address VARCHAR(64) NOT NULL,
    to_address VARCHAR(64) NOT NULL,
    amount BIGINT NOT NULL,
    fee BIGINT DEFAULT 0,
    gas_limit BIGINT,
    gas_used BIGINT,
    gas_price BIGINT,
    signature TEXT,
    nonce BIGINT,
    timestamp BIGINT NOT NULL,
    status VARCHAR(20) DEFAULT 'pending',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_hash CHECK (length(hash) = 64),
    CONSTRAINT valid_amount CHECK (amount >= 0),
    CONSTRAINT valid_fee CHECK (fee >= 0),
    CONSTRAINT valid_status CHECK (status IN ('pending', 'confirmed', 'failed')),
    CONSTRAINT valid_timestamp CHECK (timestamp > 0)
);

-- UTXO table
CREATE TABLE IF NOT EXISTS blockchain.utxos (
    id SERIAL PRIMARY KEY,
    utxo_id VARCHAR(128) NOT NULL UNIQUE,
    transaction_hash VARCHAR(64) NOT NULL,
    output_index INTEGER NOT NULL,
    address VARCHAR(64) NOT NULL,
    amount BIGINT NOT NULL,
    script_pubkey TEXT,
    is_spent BOOLEAN DEFAULT FALSE,
    spent_in_tx VARCHAR(64),
    block_height INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    spent_at TIMESTAMP WITH TIME ZONE,
    
    CONSTRAINT valid_amount CHECK (amount > 0),
    CONSTRAINT valid_output_index CHECK (output_index >= 0),
    CONSTRAINT valid_address CHECK (length(address) = 64)
);

-- Addresses table (for balance tracking)
CREATE TABLE IF NOT EXISTS blockchain.addresses (
    id SERIAL PRIMARY KEY,
    address VARCHAR(64) NOT NULL UNIQUE,
    balance BIGINT DEFAULT 0,
    transaction_count INTEGER DEFAULT 0,
    first_seen_block INTEGER,
    last_activity_block INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_address CHECK (length(address) = 64),
    CONSTRAINT valid_balance CHECK (balance >= 0),
    CONSTRAINT valid_tx_count CHECK (transaction_count >= 0)
);

-- Smart contracts table
CREATE TABLE IF NOT EXISTS blockchain.smart_contracts (
    id SERIAL PRIMARY KEY,
    address VARCHAR(64) NOT NULL UNIQUE,
    creator_address VARCHAR(64) NOT NULL,
    deployment_tx VARCHAR(64) NOT NULL,
    bytecode TEXT NOT NULL,
    abi TEXT,
    source_code TEXT,
    compiler_version VARCHAR(50),
    deployment_block INTEGER,
    gas_used BIGINT,
    status VARCHAR(20) DEFAULT 'active',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_address CHECK (length(address) = 64),
    CONSTRAINT valid_creator CHECK (length(creator_address) = 64),
    CONSTRAINT valid_status CHECK (status IN ('active', 'destroyed', 'paused'))
);

-- Contract events table
CREATE TABLE IF NOT EXISTS blockchain.contract_events (
    id SERIAL PRIMARY KEY,
    contract_address VARCHAR(64) NOT NULL,
    transaction_hash VARCHAR(64) NOT NULL,
    block_number INTEGER NOT NULL,
    event_name VARCHAR(100) NOT NULL,
    event_signature VARCHAR(64),
    topics TEXT[],
    data JSONB,
    log_index INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_contract_address CHECK (length(contract_address) = 64),
    CONSTRAINT valid_tx_hash CHECK (length(transaction_hash) = 64)
);

-- Validators table (for PoS)
CREATE TABLE IF NOT EXISTS blockchain.validators (
    id SERIAL PRIMARY KEY,
    address VARCHAR(64) NOT NULL UNIQUE,
    public_key VARCHAR(128) NOT NULL,
    stake_amount BIGINT NOT NULL,
    commission_rate DECIMAL(5,4) DEFAULT 0.05,
    status VARCHAR(20) DEFAULT 'active',
    blocks_proposed INTEGER DEFAULT 0,
    blocks_signed INTEGER DEFAULT 0,
    slashing_count INTEGER DEFAULT 0,
    last_activity_block INTEGER,
    registration_block INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_address CHECK (length(address) = 64),
    CONSTRAINT valid_public_key CHECK (length(public_key) = 128),
    CONSTRAINT valid_stake CHECK (stake_amount >= 0),
    CONSTRAINT valid_commission CHECK (commission_rate >= 0 AND commission_rate <= 1),
    CONSTRAINT valid_status CHECK (status IN ('active', 'inactive', 'slashed', 'jailed'))
);

-- Peers table (for network monitoring)
CREATE TABLE IF NOT EXISTS blockchain.peers (
    id SERIAL PRIMARY KEY,
    node_id VARCHAR(128) NOT NULL UNIQUE,
    ip_address INET NOT NULL,
    port INTEGER NOT NULL,
    version VARCHAR(50),
    user_agent VARCHAR(200),
    services BIGINT DEFAULT 0,
    last_seen TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    connection_count INTEGER DEFAULT 0,
    is_bootstrap BOOLEAN DEFAULT FALSE,
    reputation_score INTEGER DEFAULT 0,
    ban_until TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_port CHECK (port > 0 AND port <= 65535),
    CONSTRAINT valid_reputation CHECK (reputation_score >= -100 AND reputation_score <= 100)
);

-- Metrics tables
CREATE TABLE IF NOT EXISTS metrics.blockchain_stats (
    id SERIAL PRIMARY KEY,
    metric_name VARCHAR(100) NOT NULL,
    metric_value BIGINT NOT NULL,
    block_height INTEGER,
    timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    INDEX idx_metric_timestamp (metric_name, timestamp)
);

CREATE TABLE IF NOT EXISTS metrics.performance_metrics (
    id SERIAL PRIMARY KEY,
    operation VARCHAR(100) NOT NULL,
    duration_ms INTEGER NOT NULL,
    block_height INTEGER,
    transaction_count INTEGER,
    timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_duration CHECK (duration_ms >= 0)
);

-- Audit tables
CREATE TABLE IF NOT EXISTS audit.transaction_history (
    id SERIAL PRIMARY KEY,
    transaction_hash VARCHAR(64) NOT NULL,
    from_address VARCHAR(64) NOT NULL,
    to_address VARCHAR(64) NOT NULL,
    amount BIGINT NOT NULL,
    block_height INTEGER,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    audit_timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    CONSTRAINT valid_tx_hash CHECK (length(transaction_hash) = 64)
);

-- Create indexes for performance
CREATE INDEX IF NOT EXISTS idx_blocks_hash ON blockchain.blocks(hash);
CREATE INDEX IF NOT EXISTS idx_blocks_height ON blockchain.blocks(block_index);
CREATE INDEX IF NOT EXISTS idx_blocks_timestamp ON blockchain.blocks(timestamp);
CREATE INDEX IF NOT EXISTS idx_blocks_miner ON blockchain.blocks(miner_address);

CREATE INDEX IF NOT EXISTS idx_transactions_hash ON blockchain.transactions(hash);
CREATE INDEX IF NOT EXISTS idx_transactions_block ON blockchain.transactions(block_id);
CREATE INDEX IF NOT EXISTS idx_transactions_from ON blockchain.transactions(from_address);
CREATE INDEX IF NOT EXISTS idx_transactions_to ON blockchain.transactions(to_address);
CREATE INDEX IF NOT EXISTS idx_transactions_timestamp ON blockchain.transactions(timestamp);
CREATE INDEX IF NOT EXISTS idx_transactions_status ON blockchain.transactions(status);

CREATE INDEX IF NOT EXISTS idx_utxos_address ON blockchain.utxos(address);
CREATE INDEX IF NOT EXISTS idx_utxos_spent ON blockchain.utxos(is_spent);
CREATE INDEX IF NOT EXISTS idx_utxos_tx_hash ON blockchain.utxos(transaction_hash);

CREATE INDEX IF NOT EXISTS idx_addresses_balance ON blockchain.addresses(balance DESC);
CREATE INDEX IF NOT EXISTS idx_addresses_activity ON blockchain.addresses(last_activity_block DESC);

CREATE INDEX IF NOT EXISTS idx_contracts_creator ON blockchain.smart_contracts(creator_address);
CREATE INDEX IF NOT EXISTS idx_contracts_block ON blockchain.smart_contracts(deployment_block);

CREATE INDEX IF NOT EXISTS idx_events_contract ON blockchain.contract_events(contract_address);
CREATE INDEX IF NOT EXISTS idx_events_block ON blockchain.contract_events(block_number);
CREATE INDEX IF NOT EXISTS idx_events_tx ON blockchain.contract_events(transaction_hash);

CREATE INDEX IF NOT EXISTS idx_validators_stake ON blockchain.validators(stake_amount DESC);
CREATE INDEX IF NOT EXISTS idx_validators_status ON blockchain.validators(status);

CREATE INDEX IF NOT EXISTS idx_peers_last_seen ON blockchain.peers(last_seen DESC);
CREATE INDEX IF NOT EXISTS idx_peers_reputation ON blockchain.peers(reputation_score DESC);

-- Create functions for common operations
CREATE OR REPLACE FUNCTION blockchain.update_address_balance(addr VARCHAR(64))
RETURNS VOID AS $$
BEGIN
    INSERT INTO blockchain.addresses (address, balance, transaction_count, updated_at)
    VALUES (
        addr,
        COALESCE((
            SELECT SUM(amount) 
            FROM blockchain.transactions 
            WHERE to_address = addr AND status = 'confirmed'
        ), 0) - COALESCE((
            SELECT SUM(amount + fee) 
            FROM blockchain.transactions 
            WHERE from_address = addr AND status = 'confirmed'
        ), 0),
        (
            SELECT COUNT(*) 
            FROM blockchain.transactions 
            WHERE (from_address = addr OR to_address = addr) AND status = 'confirmed'
        ),
        NOW()
    )
    ON CONFLICT (address) DO UPDATE SET
        balance = EXCLUDED.balance,
        transaction_count = EXCLUDED.transaction_count,
        updated_at = NOW();
END;
$$ LANGUAGE plpgsql;

-- Create trigger to update address balances
CREATE OR REPLACE FUNCTION blockchain.trigger_update_address_balance()
RETURNS TRIGGER AS $$
BEGIN
    -- Update sender balance
    IF NEW.from_address IS NOT NULL THEN
        PERFORM blockchain.update_address_balance(NEW.from_address);
    END IF;
    
    -- Update receiver balance
    IF NEW.to_address IS NOT NULL THEN
        PERFORM blockchain.update_address_balance(NEW.to_address);
    END IF;
    
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Create the trigger
DROP TRIGGER IF EXISTS trigger_transaction_balance_update ON blockchain.transactions;
CREATE TRIGGER trigger_transaction_balance_update
    AFTER INSERT OR UPDATE ON blockchain.transactions
    FOR EACH ROW
    WHEN (NEW.status = 'confirmed')
    EXECUTE FUNCTION blockchain.trigger_update_address_balance();

-- Create views for common queries
CREATE OR REPLACE VIEW blockchain.latest_blocks AS
SELECT 
    block_index,
    hash,
    previous_hash,
    timestamp,
    transaction_count,
    miner_address,
    block_reward,
    created_at
FROM blockchain.blocks
ORDER BY block_index DESC
LIMIT 100;

CREATE OR REPLACE VIEW blockchain.recent_transactions AS
SELECT 
    t.hash,
    t.from_address,
    t.to_address,
    t.amount,
    t.fee,
    t.timestamp,
    t.status,
    b.block_index
FROM blockchain.transactions t
LEFT JOIN blockchain.blocks b ON t.block_id = b.id
ORDER BY t.timestamp DESC
LIMIT 1000;

CREATE OR REPLACE VIEW blockchain.top_addresses AS
SELECT 
    address,
    balance,
    transaction_count,
    last_activity_block
FROM blockchain.addresses
WHERE balance > 0
ORDER BY balance DESC
LIMIT 100;

-- Insert genesis data (example)
INSERT INTO blockchain.blocks (block_index, hash, previous_hash, timestamp, nonce, difficulty, transaction_count)
VALUES (0, '0000000000000000000000000000000000000000000000000000000000000000', '0', extract(epoch from now()), 0, 1, 1)
ON CONFLICT (block_index) DO NOTHING;

-- Grant permissions
GRANT USAGE ON SCHEMA blockchain TO raziqon;
GRANT USAGE ON SCHEMA metrics TO raziqon;
GRANT USAGE ON SCHEMA audit TO raziqon;

GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA blockchain TO raziqon;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA metrics TO raziqon;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA audit TO raziqon;

GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA blockchain TO raziqon;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA metrics TO raziqon;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA audit TO raziqon;

-- Create database user for the application (if not exists)
DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'raziqon_app') THEN
        CREATE ROLE raziqon_app WITH LOGIN PASSWORD 'secure_app_password';
    END IF;
END
$$;

GRANT CONNECT ON DATABASE raziqon_dev TO raziqon_app;
GRANT USAGE ON SCHEMA blockchain, metrics, audit TO raziqon_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA blockchain TO raziqon_app;
GRANT SELECT, INSERT ON ALL TABLES IN SCHEMA metrics TO raziqon_app;
GRANT SELECT, INSERT ON ALL TABLES IN SCHEMA audit TO raziqon_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA blockchain, metrics, audit TO raziqon_app;

-- Log initialization
INSERT INTO metrics.blockchain_stats (metric_name, metric_value, timestamp)
VALUES ('database_initialized', 1, NOW())
ON CONFLICT DO NOTHING;
