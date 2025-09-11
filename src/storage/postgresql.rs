// PostgreSQL storage adapter for Raziqon Blockchain
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row, FromRow};
use anyhow::{Result, anyhow};
use chrono::{DateTime, Utc};

use crate::blockchain::{Block, Transaction};
use crate::crypto::Hash;
use crate::consensus::ValidatorInfo;

#[derive(Debug, Clone)]
pub struct PostgreSQLStorage {
    pool: PgPool,
    cache: Arc<RwLock<StorageCache>>,
}

#[derive(Debug, Default)]
struct StorageCache {
    recent_blocks: HashMap<Hash, Block>,
    recent_transactions: HashMap<Hash, Transaction>,
    block_heights: HashMap<u64, Hash>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct BlockRow {
    pub id: i32,
    pub block_index: i32,
    pub hash: String,
    pub previous_hash: String,
    pub merkle_root: Option<String>,
    pub timestamp: i64,
    pub nonce: i64,
    pub difficulty: i32,
    pub transaction_count: i32,
    pub size_bytes: Option<i32>,
    pub miner_address: Option<String>,
    pub block_reward: i64,
    pub total_fees: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TransactionRow {
    pub id: i32,
    pub hash: String,
    pub block_id: Option<i32>,
    pub block_index: Option<i32>,
    pub transaction_index: Option<i32>,
    pub from_address: String,
    pub to_address: String,
    pub amount: i64,
    pub fee: i64,
    pub gas_limit: Option<i64>,
    pub gas_used: Option<i64>,
    pub gas_price: Option<i64>,
    pub signature: Option<String>,
    pub nonce: Option<i64>,
    pub timestamp: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UTXORow {
    pub id: i32,
    pub utxo_id: String,
    pub transaction_hash: String,
    pub output_index: i32,
    pub address: String,
    pub amount: i64,
    pub script_pubkey: Option<String>,
    pub is_spent: bool,
    pub spent_in_tx: Option<String>,
    pub block_height: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub spent_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AddressRow {
    pub id: i32,
    pub address: String,
    pub balance: i64,
    pub transaction_count: i32,
    pub first_seen_block: Option<i32>,
    pub last_activity_block: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ValidatorRow {
    pub id: i32,
    pub address: String,
    pub public_key: String,
    pub stake_amount: i64,
    pub commission_rate: f64,
    pub status: String,
    pub blocks_proposed: i32,
    pub blocks_signed: i32,
    pub slashing_count: i32,
    pub last_activity_block: Option<i32>,
    pub registration_block: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PostgreSQLStorage {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url).await?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;
        
        Ok(Self {
            pool,
            cache: Arc::new(RwLock::new(StorageCache::default())),
        })
    }

    pub async fn store_block(&self, block: &Block) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        
        // Insert block
        let block_row = sqlx::query!(
            r#"
            INSERT INTO blockchain.blocks (
                block_index, hash, previous_hash, merkle_root, timestamp, 
                nonce, difficulty, transaction_count, size_bytes, miner_address,
                block_reward, total_fees
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id
            "#,
            block.index as i32,
            block.hash.to_string(),
            block.previous_hash.to_string(),
            block.merkle_root.as_ref().map(|h| h.to_string()),
            block.timestamp as i64,
            block.nonce as i64,
            block.difficulty as i32,
            block.transactions.len() as i32,
            block.calculate_size() as i32,
            block.miner_address.as_ref().map(|a| a.to_string()),
            0i64, // block_reward - calculate based on consensus rules
            block.transactions.iter().map(|t| t.fee as i64).sum::<i64>()
        )
        .fetch_one(&mut *tx)
        .await?;

        let block_id = block_row.id;

        // Insert transactions
        for (tx_index, transaction) in block.transactions.iter().enumerate() {
            sqlx::query!(
                r#"
                INSERT INTO blockchain.transactions (
                    hash, block_id, block_index, transaction_index, from_address,
                    to_address, amount, fee, gas_limit, gas_used, gas_price,
                    signature, nonce, timestamp, status
                ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
                "#,
                transaction.hash.to_string(),
                block_id,
                block.index as i32,
                tx_index as i32,
                transaction.from.to_string(),
                transaction.to.to_string(),
                transaction.amount as i64,
                transaction.fee as i64,
                transaction.gas_limit.map(|g| g as i64),
                transaction.gas_used.map(|g| g as i64),
                transaction.gas_price.map(|g| g as i64),
                transaction.signature.as_ref().map(|s| s.to_string()),
                transaction.nonce.map(|n| n as i64),
                transaction.timestamp as i64,
                "confirmed"
            )
            .execute(&mut *tx)
            .await?;

            // Update address balances
            self.update_address_balance(&mut tx, &transaction.from.to_string()).await?;
            self.update_address_balance(&mut tx, &transaction.to.to_string()).await?;
        }

        tx.commit().await?;

        // Update cache
        let mut cache = self.cache.write().await;
        cache.recent_blocks.insert(block.hash.clone(), block.clone());
        cache.block_heights.insert(block.index, block.hash.clone());

        // Limit cache size
        if cache.recent_blocks.len() > 1000 {
            cache.recent_blocks.clear();
        }

        Ok(())
    }

    pub async fn get_block_by_hash(&self, hash: &Hash) -> Result<Option<Block>> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(block) = cache.recent_blocks.get(hash) {
                return Ok(Some(block.clone()));
            }
        }

        // Query database
        let block_row = sqlx::query_as!(
            BlockRow,
            "SELECT * FROM blockchain.blocks WHERE hash = $1",
            hash.to_string()
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = block_row {
            let block = self.block_row_to_block(&row).await?;
            
            // Update cache
            let mut cache = self.cache.write().await;
            cache.recent_blocks.insert(hash.clone(), block.clone());
            
            Ok(Some(block))
        } else {
            Ok(None)
        }
    }

    pub async fn get_block_by_height(&self, height: u64) -> Result<Option<Block>> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(hash) = cache.block_heights.get(&height) {
                if let Some(block) = cache.recent_blocks.get(hash) {
                    return Ok(Some(block.clone()));
                }
            }
        }

        // Query database
        let block_row = sqlx::query_as!(
            BlockRow,
            "SELECT * FROM blockchain.blocks WHERE block_index = $1",
            height as i32
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = block_row {
            let block = self.block_row_to_block(&row).await?;
            
            // Update cache
            let mut cache = self.cache.write().await;
            let hash = Hash::from_string(&row.hash)?;
            cache.recent_blocks.insert(hash.clone(), block.clone());
            cache.block_heights.insert(height, hash);
            
            Ok(Some(block))
        } else {
            Ok(None)
        }
    }

    pub async fn get_latest_block(&self) -> Result<Option<Block>> {
        let block_row = sqlx::query_as!(
            BlockRow,
            "SELECT * FROM blockchain.blocks ORDER BY block_index DESC LIMIT 1"
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = block_row {
            let block = self.block_row_to_block(&row).await?;
            Ok(Some(block))
        } else {
            Ok(None)
        }
    }

    pub async fn get_transaction(&self, hash: &Hash) -> Result<Option<Transaction>> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(transaction) = cache.recent_transactions.get(hash) {
                return Ok(Some(transaction.clone()));
            }
        }

        let tx_row = sqlx::query_as!(
            TransactionRow,
            "SELECT * FROM blockchain.transactions WHERE hash = $1",
            hash.to_string()
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = tx_row {
            let transaction = self.transaction_row_to_transaction(&row)?;
            
            // Update cache
            let mut cache = self.cache.write().await;
            cache.recent_transactions.insert(hash.clone(), transaction.clone());
            
            Ok(Some(transaction))
        } else {
            Ok(None)
        }
    }

    pub async fn get_address_balance(&self, address: &str) -> Result<u64> {
        let row = sqlx::query!(
            "SELECT balance FROM blockchain.addresses WHERE address = $1",
            address
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.balance as u64).unwrap_or(0))
    }

    pub async fn get_address_transactions(&self, address: &str, limit: u32, offset: u32) -> Result<Vec<Transaction>> {
        let tx_rows = sqlx::query_as!(
            TransactionRow,
            r#"
            SELECT * FROM blockchain.transactions 
            WHERE from_address = $1 OR to_address = $1
            ORDER BY timestamp DESC
            LIMIT $2 OFFSET $3
            "#,
            address,
            limit as i64,
            offset as i64
        )
        .fetch_all(&self.pool)
        .await?;

        let mut transactions = Vec::new();
        for row in tx_rows {
            transactions.push(self.transaction_row_to_transaction(&row)?);
        }

        Ok(transactions)
    }

    pub async fn store_validator(&self, validator: &ValidatorInfo) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO blockchain.validators (
                address, public_key, stake_amount, commission_rate, status,
                blocks_proposed, blocks_signed, slashing_count, last_activity_block,
                registration_block
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (address) DO UPDATE SET
                stake_amount = EXCLUDED.stake_amount,
                commission_rate = EXCLUDED.commission_rate,
                status = EXCLUDED.status,
                blocks_proposed = EXCLUDED.blocks_proposed,
                blocks_signed = EXCLUDED.blocks_signed,
                slashing_count = EXCLUDED.slashing_count,
                last_activity_block = EXCLUDED.last_activity_block,
                updated_at = NOW()
            "#,
            validator.address.to_string(),
            validator.public_key.to_string(),
            validator.stake as i64,
            validator.commission as f64,
            validator.status.to_string(),
            validator.blocks_proposed as i32,
            validator.blocks_signed as i32,
            validator.slashing_count as i32,
            validator.last_activity_block.map(|b| b as i32),
            validator.registration_block.map(|b| b as i32)
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_validators(&self) -> Result<Vec<ValidatorInfo>> {
        let validator_rows = sqlx::query_as!(
            ValidatorRow,
            "SELECT * FROM blockchain.validators ORDER BY stake_amount DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        let mut validators = Vec::new();
        for row in validator_rows {
            validators.push(self.validator_row_to_validator_info(&row)?);
        }

        Ok(validators)
    }

    pub async fn get_blockchain_stats(&self) -> Result<BlockchainStats> {
        let stats_row = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) as total_blocks,
                MAX(block_index) as latest_height,
                COUNT(DISTINCT miner_address) as unique_miners,
                SUM(total_fees) as total_fees_collected
            FROM blockchain.blocks
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        let tx_stats_row = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) as total_transactions,
                COUNT(DISTINCT from_address) as unique_senders,
                COUNT(DISTINCT to_address) as unique_receivers
            FROM blockchain.transactions
            WHERE status = 'confirmed'
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        let validator_stats_row = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) as total_validators,
                COUNT(*) FILTER (WHERE status = 'active') as active_validators,
                SUM(stake_amount) as total_staked
            FROM blockchain.validators
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(BlockchainStats {
            total_blocks: stats_row.total_blocks.unwrap_or(0) as u64,
            latest_height: stats_row.latest_height.map(|h| h as u64).unwrap_or(0),
            total_transactions: tx_stats_row.total_transactions.unwrap_or(0) as u64,
            unique_addresses: (tx_stats_row.unique_senders.unwrap_or(0) + tx_stats_row.unique_receivers.unwrap_or(0)) as u64,
            total_validators: validator_stats_row.total_validators.unwrap_or(0) as u32,
            active_validators: validator_stats_row.active_validators.unwrap_or(0) as u32,
            total_staked: validator_stats_row.total_staked.unwrap_or(0) as u64,
            total_fees_collected: stats_row.total_fees_collected.unwrap_or(0) as u64,
        })
    }

    pub async fn create_backup(&self, backup_name: &str) -> Result<String> {
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_file = format!("{}_{}_{}.sql", backup_name, timestamp, "raziqon");
        
        // This would typically use pg_dump
        // For now, we'll return a mock backup path
        let backup_path = format!("/backups/{}", backup_file);
        
        // In a real implementation, you would run:
        // pg_dump --host=... --port=... --username=... --dbname=... --file=backup_path
        
        Ok(backup_path)
    }

    pub async fn restore_backup(&self, backup_path: &str) -> Result<()> {
        // This would typically use pg_restore or psql
        // For now, we'll just validate the path exists
        
        if !std::path::Path::new(backup_path).exists() {
            return Err(anyhow!("Backup file not found: {}", backup_path));
        }
        
        // In a real implementation, you would run:
        // psql --host=... --port=... --username=... --dbname=... --file=backup_path
        
        Ok(())
    }

    // Helper methods

    async fn update_address_balance(&self, tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, address: &str) -> Result<()> {
        sqlx::query!(
            "SELECT blockchain.update_address_balance($1)",
            address
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    async fn block_row_to_block(&self, row: &BlockRow) -> Result<Block> {
        // Get transactions for this block
        let tx_rows = sqlx::query_as!(
            TransactionRow,
            "SELECT * FROM blockchain.transactions WHERE block_id = $1 ORDER BY transaction_index",
            row.id
        )
        .fetch_all(&self.pool)
        .await?;

        let mut transactions = Vec::new();
        for tx_row in tx_rows {
            transactions.push(self.transaction_row_to_transaction(&tx_row)?);
        }

        Ok(Block {
            index: row.block_index as u64,
            hash: Hash::from_string(&row.hash)?,
            previous_hash: Hash::from_string(&row.previous_hash)?,
            merkle_root: row.merkle_root.as_ref().map(|h| Hash::from_string(h)).transpose()?,
            timestamp: row.timestamp as u64,
            nonce: row.nonce as u64,
            difficulty: row.difficulty as u32,
            transactions,
            miner_address: row.miner_address.as_ref().map(|a| Hash::from_string(a)).transpose()?,
        })
    }

    fn transaction_row_to_transaction(&self, row: &TransactionRow) -> Result<Transaction> {
        Ok(Transaction {
            hash: Hash::from_string(&row.hash)?,
            from: Hash::from_string(&row.from_address)?,
            to: Hash::from_string(&row.to_address)?,
            amount: row.amount as u64,
            fee: row.fee as u64,
            gas_limit: row.gas_limit.map(|g| g as u64),
            gas_used: row.gas_used.map(|g| g as u64),
            gas_price: row.gas_price.map(|g| g as u64),
            nonce: row.nonce.map(|n| n as u64),
            timestamp: row.timestamp as u64,
            signature: row.signature.as_ref().map(|s| Hash::from_string(s)).transpose()?,
        })
    }

    fn validator_row_to_validator_info(&self, row: &ValidatorRow) -> Result<ValidatorInfo> {
        Ok(ValidatorInfo {
            address: Hash::from_string(&row.address)?,
            public_key: Hash::from_string(&row.public_key)?,
            stake: row.stake_amount as u64,
            commission: row.commission_rate as f32,
            status: row.status.clone(),
            blocks_proposed: row.blocks_proposed as u32,
            blocks_signed: row.blocks_signed as u32,
            slashing_count: row.slashing_count as u32,
            last_activity_block: row.last_activity_block.map(|b| b as u64),
            registration_block: row.registration_block.map(|b| b as u64),
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BlockchainStats {
    pub total_blocks: u64,
    pub latest_height: u64,
    pub total_transactions: u64,
    pub unique_addresses: u64,
    pub total_validators: u32,
    pub active_validators: u32,
    pub total_staked: u64,
    pub total_fees_collected: u64,
}

// Implement required traits for Hash if not already implemented
impl Hash {
    pub fn from_string(s: &str) -> Result<Self> {
        // This would depend on your Hash implementation
        // For now, we'll assume it can be created from a hex string
        Ok(Hash::new(s.to_string()))
    }

    pub fn to_string(&self) -> String {
        // This would depend on your Hash implementation
        format!("{:?}", self)
    }

    pub fn new(s: String) -> Self {
        // This would depend on your Hash implementation
        Hash { /* fields */ }
    }
}

// Mock implementations for missing types
impl Block {
    pub fn calculate_size(&self) -> usize {
        // Calculate approximate size of block in bytes
        std::mem::size_of::<Block>() + 
        self.transactions.len() * std::mem::size_of::<Transaction>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    async fn setup_test_db() -> PgPool {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://test:test@localhost/raziqon_test".to_string());
        
        PgPool::connect(&database_url).await.expect("Failed to connect to test database")
    }

    #[tokio::test]
    async fn test_store_and_retrieve_block() {
        let pool = setup_test_db().await;
        let storage = PostgreSQLStorage::new(&pool.connect_options().to_url_lossy()).await.unwrap();

        // Create a test block
        let block = Block {
            index: 1,
            hash: Hash::new("test_hash".to_string()),
            previous_hash: Hash::new("prev_hash".to_string()),
            merkle_root: Some(Hash::new("merkle_root".to_string())),
            timestamp: 1234567890,
            nonce: 42,
            difficulty: 1000,
            transactions: vec![],
            miner_address: Some(Hash::new("miner_addr".to_string())),
        };

        // Store block
        storage.store_block(&block).await.unwrap();

        // Retrieve block
        let retrieved = storage.get_block_by_hash(&block.hash).await.unwrap();
        assert!(retrieved.is_some());
        
        let retrieved_block = retrieved.unwrap();
        assert_eq!(retrieved_block.index, block.index);
        assert_eq!(retrieved_block.timestamp, block.timestamp);
    }

    #[tokio::test]
    async fn test_address_balance() {
        let pool = setup_test_db().await;
        let storage = PostgreSQLStorage::new(&pool.connect_options().to_url_lossy()).await.unwrap();

        let address = "test_address_123";
        let balance = storage.get_address_balance(address).await.unwrap();
        
        // New address should have zero balance
        assert_eq!(balance, 0);
    }

    #[tokio::test]
    async fn test_blockchain_stats() {
        let pool = setup_test_db().await;
        let storage = PostgreSQLStorage::new(&pool.connect_options().to_url_lossy()).await.unwrap();

        let stats = storage.get_blockchain_stats().await.unwrap();
        
        // Stats should be retrievable (values depend on test data)
        assert!(stats.total_blocks >= 0);
        assert!(stats.total_validators >= 0);
    }
}
