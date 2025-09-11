use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use tokio::sync::RwLock;
use actix_web::{web, HttpResponse, Result as ActixResult};

/// Block information for the explorer API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInfo {
    pub height: u64,
    pub hash: String,
    pub previous_hash: String,
    pub timestamp: u64,
    pub nonce: u64,
    pub difficulty: u32,
    pub transaction_count: usize,
    pub miner_address: Option<String>,
    pub size_bytes: usize,
}

/// Transaction information for the explorer API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionInfo {
    pub hash: String,
    pub from: Option<String>,
    pub to: Option<String>,
    pub amount: u64,
    pub fee: u64,
    pub timestamp: u64,
    pub block_height: u64,
    pub status: String,
}

/// Address information for the explorer API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressInfo {
    pub address: String,
    pub balance: u64,
    pub transaction_count: u64,
    pub first_seen: u64,
    pub last_seen: u64,
}

/// Blockchain statistics for the explorer API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainStats {
    pub total_blocks: u64,
    pub total_transactions: u64,
    pub total_addresses: u64,
    pub total_supply: u64,
    pub average_block_time: f64,
    pub network_hashrate: f64,
    pub difficulty: u32,
    pub last_block_time: u64,
}

/// Block explorer API server
pub struct BlockExplorer {
    blockchain: Arc<RwLock<crate::blockchain::Blockchain>>,
    port: u16,
}

impl BlockExplorer {
    pub fn new(blockchain: Arc<RwLock<crate::blockchain::Blockchain>>, port: u16) -> Self {
        Self { blockchain, port }
    }
    
    pub async fn start(&self) -> Result<()> {
        use actix_web::{App, HttpServer};
        use actix_web::middleware::Logger;
        
        let _blockchain = self.blockchain.clone();
        let port = self.port;
        
        println!("🌐 Block explorer starting on http://0.0.0.0:{}", port);
        
        HttpServer::new(move || {
            App::new()
                .wrap(Logger::default())
                .service(
                    web::scope("/api/v1")
                        .route("/blocks", web::get().to(get_blocks))
                        .route("/blocks/{height}", web::get().to(get_block_by_height))
                        .route("/blocks/latest", web::get().to(get_latest_block))
                        .route("/transactions", web::get().to(get_transactions))
                        .route("/transactions/{hash}", web::get().to(get_transaction_by_hash))
                        .route("/addresses/{address}", web::get().to(get_address_info))
                        .route("/addresses/{address}/transactions", web::get().to(get_address_transactions))
                        .route("/stats", web::get().to(get_blockchain_stats))
                        .route("/search", web::get().to(search))
                )
                .route("/", web::get().to(index))
                .route("/health", web::get().to(health))
        })
        .bind(format!("0.0.0.0:{}", port))?
        .run()
        .await?;
        
        Ok(())
    }
}

/// Get recent blocks
async fn get_blocks(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    query: web::Query<HashMap<String, String>>,
) -> ActixResult<HttpResponse> {
    let limit = query.get("limit")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(10)
        .min(100); // Max 100 blocks
    
    let offset = query.get("offset")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    
    let blockchain_guard = blockchain.read().await;
    let blocks = &blockchain_guard.blocks;
    
    let start = offset.min(blocks.len());
    let end = (start + limit).min(blocks.len());
    
    let block_infos: Vec<BlockInfo> = blocks[start..end]
        .iter()
        .enumerate()
        .map(|(i, block)| BlockInfo {
            height: (start + i) as u64,
            hash: block.hash.clone(),
            previous_hash: block.previous_hash.clone(),
            timestamp: block.timestamp,
            nonce: block.nonce,
            difficulty: block.difficulty,
            transaction_count: block.transactions.len(),
            miner_address: block.transactions.first()
                .map(|tx| tx.to.clone()),
            size_bytes: std::mem::size_of_val(block),
        })
        .collect();
    
    Ok(HttpResponse::Ok().json(block_infos))
}

/// Get block by height
async fn get_block_by_height(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    path: web::Path<u64>,
) -> ActixResult<HttpResponse> {
    let height = path.into_inner();
    let blockchain_guard = blockchain.read().await;
    let blocks = &blockchain_guard.blocks;
    
    if height >= blocks.len() as u64 {
        return Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Block not found",
            "height": height
        })));
    }
    
    let block = &blocks[height as usize];
    let block_info = BlockInfo {
        height,
        hash: block.hash.clone(),
        previous_hash: block.previous_hash.clone(),
        timestamp: block.timestamp,
        nonce: block.nonce,
        difficulty: block.difficulty,
        transaction_count: block.transactions.len(),
        miner_address: block.transactions.first()
            .map(|tx| tx.to.clone()),
        size_bytes: std::mem::size_of_val(block),
    };
    
    Ok(HttpResponse::Ok().json(block_info))
}

/// Get latest block
async fn get_latest_block(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
) -> ActixResult<HttpResponse> {
    let blockchain_guard = blockchain.read().await;
    let blocks = &blockchain_guard.blocks;
    
    if blocks.is_empty() {
        return Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "No blocks found"
        })));
    }
    
    let latest_block = blocks.last().unwrap();
    let height = blocks.len() as u64 - 1;
    
    let block_info = BlockInfo {
        height,
        hash: latest_block.hash.clone(),
        previous_hash: latest_block.previous_hash.clone(),
        timestamp: latest_block.timestamp,
        nonce: latest_block.nonce,
        difficulty: latest_block.difficulty,
        transaction_count: latest_block.transactions.len(),
        miner_address: latest_block.transactions.first()
            .map(|tx| tx.to.clone()),
        size_bytes: std::mem::size_of_val(latest_block),
    };
    
    Ok(HttpResponse::Ok().json(block_info))
}

/// Get recent transactions
async fn get_transactions(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    query: web::Query<HashMap<String, String>>,
) -> ActixResult<HttpResponse> {
    let limit = query.get("limit")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(20)
        .min(100);
    
    let blockchain_guard = blockchain.read().await;
    let mut all_transactions = Vec::new();
    
    // Collect all transactions from all blocks
    for (block_height, block) in blockchain_guard.blocks.iter().enumerate() {
        for tx in &block.transactions {
            let tx_info = TransactionInfo {
                hash: format!("{:x}", {
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    tx.from.hash(&mut hasher);
                    tx.to.hash(&mut hasher);
                    tx.amount.hash(&mut hasher);
                    hasher.finish()
                }),
                from: Some(tx.from.clone()),
                to: Some(tx.to.clone()),
                amount: tx.amount,
                fee: 0, // Calculate fee if available
                timestamp: block.timestamp,
                block_height: block_height as u64,
                status: "confirmed".to_string(),
            };
            all_transactions.push(tx_info);
        }
    }
    
    // Sort by timestamp (newest first)
    all_transactions.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    
    // Take only the requested limit
    all_transactions.truncate(limit);
    
    Ok(HttpResponse::Ok().json(all_transactions))
}

/// Get transaction by hash
async fn get_transaction_by_hash(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse> {
    let tx_hash = path.into_inner();
    let blockchain_guard = blockchain.read().await;
    
    for (block_height, block) in blockchain_guard.blocks.iter().enumerate() {
        for tx in &block.transactions {
            if format!("{:x}", std::collections::hash_map::DefaultHasher::new().finish()) == tx_hash {
                let tx_info = TransactionInfo {
                    hash: format!("{:x}", {
                        let mut hasher = std::collections::hash_map::DefaultHasher::new();
                        tx.from.hash(&mut hasher);
                        tx.to.hash(&mut hasher);
                        tx.amount.hash(&mut hasher);
                        hasher.finish()
                    }),
                    from: Some(tx.from.clone()),
                    to: Some(tx.to.clone()),
                    amount: tx.amount,
                    fee: 0,
                    timestamp: block.timestamp,
                    block_height: block_height as u64,
                    status: "confirmed".to_string(),
                };
                return Ok(HttpResponse::Ok().json(tx_info));
            }
        }
    }
    
    Ok(HttpResponse::NotFound().json(serde_json::json!({
        "error": "Transaction not found",
        "hash": tx_hash
    })))
}

/// Get address information
async fn get_address_info(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse> {
    let address = path.into_inner();
    let blockchain_guard = blockchain.read().await;
    
    // Calculate balance and transaction count
    let mut balance = 0u64;
    let mut transaction_count = 0u64;
    let mut first_seen = u64::MAX;
    let mut last_seen = 0u64;
    
    for block in &blockchain_guard.blocks {
        for tx in &block.transactions {
            // Check inputs (sent from this address)
            if tx.from == address {
                balance = balance.saturating_sub(tx.amount);
                transaction_count += 1;
                first_seen = first_seen.min(block.timestamp);
                last_seen = last_seen.max(block.timestamp);
            }
            
            // Check outputs (received by this address)
            if tx.to == address {
                balance += tx.amount;
                transaction_count += 1;
                first_seen = first_seen.min(block.timestamp);
                last_seen = last_seen.max(block.timestamp);
            }
        }
    }
    
    let address_info = AddressInfo {
        address: address.clone(),
        balance,
        transaction_count,
        first_seen: if first_seen == u64::MAX { 0 } else { first_seen },
        last_seen,
    };
    
    Ok(HttpResponse::Ok().json(address_info))
}

/// Get transactions for an address
async fn get_address_transactions(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse> {
    let address = path.into_inner();
    let blockchain_guard = blockchain.read().await;
    let mut address_transactions = Vec::new();
    
    for (block_height, block) in blockchain_guard.blocks.iter().enumerate() {
        for tx in &block.transactions {
            let mut is_relevant = false;
            
            // Check if address is involved in this transaction
            // Check from field instead of inputs
            if tx.from == address {
                is_relevant = true;
            }
            
            if !is_relevant {
                // Check to field instead of outputs
                if tx.to == address {
                    is_relevant = true;
                }
            }
            
            if is_relevant {
                let tx_info = TransactionInfo {
                    hash: format!("{:x}", {
                        let mut hasher = std::collections::hash_map::DefaultHasher::new();
                        tx.from.hash(&mut hasher);
                        tx.to.hash(&mut hasher);
                        tx.amount.hash(&mut hasher);
                        hasher.finish()
                    }),
                    from: Some(tx.from.clone()),
                    to: Some(tx.to.clone()),
                    amount: tx.amount,
                    fee: 0,
                    timestamp: block.timestamp,
                    block_height: block_height as u64,
                    status: "confirmed".to_string(),
                };
                address_transactions.push(tx_info);
            }
        }
    }
    
    // Sort by timestamp (newest first)
    address_transactions.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    
    Ok(HttpResponse::Ok().json(address_transactions))
}

/// Get blockchain statistics
async fn get_blockchain_stats(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
) -> ActixResult<HttpResponse> {
    let blockchain_guard = blockchain.read().await;
    let blocks = &blockchain_guard.blocks;
    
    let total_blocks = blocks.len() as u64;
    let total_transactions: u64 = blocks.iter()
        .map(|block| block.transactions.len() as u64)
        .sum();
    
    let total_supply: u64 = blocks.iter()
        .flat_map(|block| &block.transactions)
        .map(|tx| &tx.to)
        .map(|_| 0u64) // Placeholder since we don't have output amounts
        .sum();
    
    let mut unique_addresses = std::collections::HashSet::new();
    for block in blocks {
        for tx in &block.transactions {
            unique_addresses.insert(tx.from.clone());
            unique_addresses.insert(tx.to.clone());
        }
    }
    let total_addresses = unique_addresses.len() as u64;
    
    let average_block_time = if blocks.len() > 1 {
        let time_span = blocks.last().unwrap().timestamp - blocks.first().unwrap().timestamp;
        time_span as f64 / (blocks.len() - 1) as f64
    } else {
        0.0
    };
    
    let difficulty = blocks.last().map(|block| block.difficulty).unwrap_or(0);
    let last_block_time = blocks.last().map(|block| block.timestamp).unwrap_or(0);
    
    let stats = BlockchainStats {
        total_blocks,
        total_transactions,
        total_addresses,
        total_supply,
        average_block_time,
        network_hashrate: 0.0, // Calculate if available
        difficulty,
        last_block_time,
    };
    
    Ok(HttpResponse::Ok().json(stats))
}

/// Search functionality
async fn search(
    blockchain: web::Data<Arc<RwLock<crate::blockchain::Blockchain>>>,
    query: web::Query<HashMap<String, String>>,
) -> ActixResult<HttpResponse> {
    let search_term = match query.get("q") {
        Some(term) => term,
        None => return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Missing search query parameter 'q'"
        }))),
    };
    
    let blockchain_guard = blockchain.read().await;
    let mut results = Vec::new();
    
    // Search in blocks
    for (height, block) in blockchain_guard.blocks.iter().enumerate() {
        if block.hash.contains(search_term) || height.to_string().contains(search_term) {
            results.push(serde_json::json!({
                "type": "block",
                "height": height,
                "hash": block.hash,
                "timestamp": block.timestamp
            }));
        }
    }
    
    // Search in transactions
    for block in &blockchain_guard.blocks {
        for tx in &block.transactions {
            if tx.from.contains(search_term) || tx.to.contains(search_term) {
                results.push(serde_json::json!({
                    "type": "transaction",
                    "hash": format!("{:x}", std::collections::hash_map::DefaultHasher::new().finish()),
                    "block_height": block.timestamp
                }));
            }
        }
    }
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "query": search_term,
        "results": results,
        "count": results.len()
    })))
}

/// Index page
async fn index() -> ActixResult<HttpResponse> {
    let html = r#"
    <!DOCTYPE html>
    <html>
    <head>
        <title>Raziqon Block Explorer</title>
        <style>
            body { font-family: Arial, sans-serif; margin: 40px; }
            .header { text-align: center; margin-bottom: 40px; }
            .api-list { background: #f5f5f5; padding: 20px; border-radius: 5px; }
            .endpoint { margin: 10px 0; font-family: monospace; }
        </style>
    </head>
    <body>
        <div class="header">
            <h1>🚀 Raziqon Block Explorer</h1>
            <p>Full-scale blockchain explorer API</p>
        </div>
        
        <div class="api-list">
            <h2>Available API Endpoints:</h2>
            <div class="endpoint">GET /api/v1/blocks - Get recent blocks</div>
            <div class="endpoint">GET /api/v1/blocks/{height} - Get block by height</div>
            <div class="endpoint">GET /api/v1/blocks/latest - Get latest block</div>
            <div class="endpoint">GET /api/v1/transactions - Get recent transactions</div>
            <div class="endpoint">GET /api/v1/transactions/{hash} - Get transaction by hash</div>
            <div class="endpoint">GET /api/v1/addresses/{address} - Get address info</div>
            <div class="endpoint">GET /api/v1/addresses/{address}/transactions - Get address transactions</div>
            <div class="endpoint">GET /api/v1/stats - Get blockchain statistics</div>
            <div class="endpoint">GET /api/v1/search?q={term} - Search blockchain</div>
            <div class="endpoint">GET /health - Health check</div>
        </div>
        
        <p><strong>Example:</strong> <a href="/api/v1/stats">/api/v1/stats</a></p>
    </body>
    </html>
    "#;
    
    Ok(HttpResponse::Ok()
        .content_type("text/html")
        .body(html))
}

/// Health check endpoint
async fn health() -> ActixResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "raziqon-block-explorer",
        "timestamp": chrono::Utc::now().timestamp()
    })))
}
