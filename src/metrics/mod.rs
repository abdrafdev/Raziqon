use anyhow::Result;
use prometheus::{
    Encoder, TextEncoder, IntGauge, IntCounter, Histogram, 
    register_int_gauge, register_int_counter, register_histogram,
    Registry, gather
};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::monitoring::sentry::{SentryClient, ErrorLevel, TransactionStatus};

/// Prometheus metrics for Raziqon blockchain
pub struct BlockchainMetrics {
    // Chain metrics
    pub chain_length: IntGauge,
    pub chain_height: IntGauge,
    pub total_transactions: IntCounter,
    pub total_blocks: IntCounter,
    
    // Network metrics
    pub peer_count: IntGauge,
    pub connected_peers: IntGauge,
    pub network_latency: Histogram,
    
    // Mining metrics
    pub mining_difficulty: IntGauge,
    pub mining_rate: IntGauge,
    pub block_time: Histogram,
    
    // Smart contract metrics
    pub contract_deployments: IntCounter,
    pub contract_calls: IntCounter,
    pub gas_used_total: IntCounter,
    
    // System metrics
    pub memory_usage: IntGauge,
    pub cpu_usage: IntGauge,
    pub disk_usage: IntGauge,
    
    // Registry for all metrics
    pub registry: Registry,
    // Sentry client for error reporting
    pub sentry: Option<Arc<SentryClient>>,
}

impl BlockchainMetrics {
    pub fn new() -> Result<Self> {
        let registry = Registry::new();
        
        // Chain metrics
        let chain_length = register_int_gauge!(
            "raziqon_chain_length",
            "Current blockchain length"
        )?;
        let chain_height = register_int_gauge!(
            "raziqon_chain_height", 
            "Current blockchain height"
        )?;
        let total_transactions = register_int_counter!(
            "raziqon_total_transactions",
            "Total number of transactions processed"
        )?;
        let total_blocks = register_int_counter!(
            "raziqon_total_blocks",
            "Total number of blocks mined"
        )?;
        
        // Network metrics
        let peer_count = register_int_gauge!(
            "raziqon_peer_count",
            "Total number of known peers"
        )?;
        let connected_peers = register_int_gauge!(
            "raziqon_connected_peers",
            "Number of currently connected peers"
        )?;
        let network_latency = register_histogram!(
            "raziqon_network_latency_seconds",
            "Network latency in seconds"
        )?;
        
        // Mining metrics
        let mining_difficulty = register_int_gauge!(
            "raziqon_mining_difficulty",
            "Current mining difficulty"
        )?;
        let mining_rate = register_int_gauge!(
            "raziqon_mining_rate_blocks_per_hour",
            "Mining rate in blocks per hour"
        )?;
        let block_time = register_histogram!(
            "raziqon_block_time_seconds",
            "Time taken to mine blocks in seconds"
        )?;
        
        // Smart contract metrics
        let contract_deployments = register_int_counter!(
            "raziqon_contract_deployments_total",
            "Total number of smart contract deployments"
        )?;
        let contract_calls = register_int_counter!(
            "raziqon_contract_calls_total",
            "Total number of smart contract calls"
        )?;
        let gas_used_total = register_int_counter!(
            "raziqon_gas_used_total",
            "Total gas consumed by smart contracts"
        )?;
        
        // System metrics
        let memory_usage = register_int_gauge!(
            "raziqon_memory_usage_bytes",
            "Memory usage in bytes"
        )?;
        let cpu_usage = register_int_gauge!(
            "raziqon_cpu_usage_percent",
            "CPU usage percentage"
        )?;
        let disk_usage = register_int_gauge!(
            "raziqon_disk_usage_bytes",
            "Disk usage in bytes"
        )?;
        
        // Register all metrics
        registry.register(Box::new(chain_length.clone()))?;
        registry.register(Box::new(chain_height.clone()))?;
        registry.register(Box::new(total_transactions.clone()))?;
        registry.register(Box::new(total_blocks.clone()))?;
        registry.register(Box::new(peer_count.clone()))?;
        registry.register(Box::new(connected_peers.clone()))?;
        registry.register(Box::new(network_latency.clone()))?;
        registry.register(Box::new(mining_difficulty.clone()))?;
        registry.register(Box::new(mining_rate.clone()))?;
        registry.register(Box::new(block_time.clone()))?;
        registry.register(Box::new(contract_deployments.clone()))?;
        registry.register(Box::new(contract_calls.clone()))?;
        registry.register(Box::new(gas_used_total.clone()))?;
        registry.register(Box::new(memory_usage.clone()))?;
        registry.register(Box::new(cpu_usage.clone()))?;
        registry.register(Box::new(disk_usage.clone()))?;
        
        Ok(BlockchainMetrics {
            chain_length,
            chain_height,
            total_transactions,
            total_blocks,
            peer_count,
            connected_peers,
            network_latency,
            mining_difficulty,
            mining_rate,
            block_time,
            contract_deployments,
            contract_calls,
            gas_used_total,
            memory_usage,
            cpu_usage,
            disk_usage,
            registry,
            sentry: None,
        })
    }
    
    /// Update chain metrics
    pub fn update_chain_metrics(&self, length: i64, height: i64, tx_count: u64, block_count: u64) {
        self.chain_length.set(length);
        self.chain_height.set(height);
        self.total_transactions.inc_by(tx_count);
        self.total_blocks.inc_by(block_count);
    }
    
    /// Update network metrics
    pub fn update_network_metrics(&self, peer_count: i64, connected: i64, latency: f64) {
        self.peer_count.set(peer_count);
        self.connected_peers.set(connected);
        self.network_latency.observe(latency);
    }
    
    /// Update mining metrics
    pub fn update_mining_metrics(&self, difficulty: i64, rate: i64, block_time: f64) {
        self.mining_difficulty.set(difficulty);
        self.mining_rate.set(rate);
        self.block_time.observe(block_time);
    }
    
    /// Update smart contract metrics
    pub fn update_contract_metrics(&self, deployments: u64, calls: u64, gas_used: u64) {
        self.contract_deployments.inc_by(deployments);
        self.contract_calls.inc_by(calls);
        self.gas_used_total.inc_by(gas_used);
    }
    
    /// Update system metrics
    pub fn update_system_metrics(&self, memory: i64, cpu: i64, disk: i64) {
        self.memory_usage.set(memory);
        self.cpu_usage.set(cpu);
        self.disk_usage.set(disk);
    }
    
    /// Get metrics in Prometheus format
    pub fn get_metrics(&self) -> Result<String> {
        let encoder = TextEncoder::new();
        let metric_families = gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer)?;
        Ok(String::from_utf8(buffer)?)
    }
    
    /// Set Sentry client for error reporting
    pub fn set_sentry(&mut self, sentry: Arc<SentryClient>) {
        self.sentry = Some(sentry);
    }
    
    /// Report error to Sentry
    pub async fn report_error(&self, level: ErrorLevel, _component: &str, message: &str) -> Result<()> {
        if let Some(sentry) = &self.sentry {
            let error = anyhow::anyhow!("{}", message);
            sentry.capture_error(&error, level)?;
        }
        Ok(())
    }
    
    /// Report performance metric to Sentry
    pub async fn report_performance(&self, transaction: &str, op: &str, _duration: u64, status: TransactionStatus) -> Result<()> {
        if let Some(sentry) = &self.sentry {
            let mut tx = sentry.start_transaction(transaction, op);
            tx.finish(status)?;
        }
        Ok(())
    }
}

/// Metrics server for serving Prometheus metrics
pub struct MetricsServer {
    metrics: Arc<RwLock<BlockchainMetrics>>,
    port: u16,
}

impl MetricsServer {
    pub fn new(metrics: Arc<RwLock<BlockchainMetrics>>, port: u16) -> Self {
        Self { metrics, port }
    }
    
    pub async fn start(&self) -> Result<()> {
        use hyper::service::{make_service_fn, service_fn};
        use hyper::Server;
        use std::convert::Infallible;
        
        let metrics = self.metrics.clone();
        let port = self.port;
        
        let make_svc = make_service_fn(move |_conn| {
            let metrics = metrics.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |req| {
                    let metrics = metrics.clone();
                    async move {
                        handle_metrics_request(req, metrics).await
                    }
                }))
            }
        });
        
        let addr = ([0, 0, 0, 0], port).into();
        let server = Server::bind(&addr).serve(make_svc);
        
        println!("📊 Metrics server started on http://0.0.0.0:{}", port);
        
        if let Err(e) = server.await {
            eprintln!("❌ Metrics server error: {}", e);
        }
        
        Ok(())
    }
}

async fn handle_metrics_request(
    req: hyper::Request<hyper::Body>,
    metrics: Arc<RwLock<BlockchainMetrics>>,
) -> Result<hyper::Response<hyper::Body>, hyper::Error> {
    match (req.method(), req.uri().path()) {
        (&hyper::Method::GET, "/metrics") => {
            let metrics_guard = metrics.read().await;
            match metrics_guard.get_metrics() {
                Ok(metrics_text) => {
                    Ok(hyper::Response::builder()
                        .status(200)
                        .header("Content-Type", "text/plain; version=0.0.4; charset=utf-8")
                        .body(hyper::Body::from(metrics_text))
                        .unwrap())
                }
                Err(e) => {
                    Ok(hyper::Response::builder()
                        .status(500)
                        .body(hyper::Body::from(format!("Error generating metrics: {}", e)))
                        .unwrap())
                }
            }
        }
        (&hyper::Method::GET, "/health") => {
            Ok(hyper::Response::builder()
                .status(200)
                .body(hyper::Body::from("OK"))
                .unwrap())
        }
        _ => {
            Ok(hyper::Response::builder()
                .status(404)
                .body(hyper::Body::from("Not Found"))
                .unwrap())
        }
    }
}
