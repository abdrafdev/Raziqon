// Raziqon Smart Contract Event Logging System
// Handles event emission, indexing, and querying

use anyhow::Result;
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::smart_contracts::vm::Value;

/// Event logging system
#[derive(Debug, Clone)]
pub struct EventLogger {
    /// Event storage
    events: Arc<RwLock<VecDeque<ContractEvent>>>,
    /// Event index by contract address
    contract_index: Arc<RwLock<HashMap<String, Vec<usize>>>>,
    /// Event index by event name
    event_name_index: Arc<RwLock<HashMap<String, Vec<usize>>>>,
    /// Event index by block number
    block_index: Arc<RwLock<HashMap<u64, Vec<usize>>>>,
    /// Event index by transaction hash
    tx_index: Arc<RwLock<HashMap<String, Vec<usize>>>>,
    /// Maximum events to keep in memory
    max_events: usize,
}

/// Contract event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractEvent {
    /// Event ID
    pub id: String,
    /// Contract address that emitted the event
    pub contract_address: String,
    /// Event name
    pub event_name: String,
    /// Event data
    pub data: HashMap<String, Value>,
    /// Block number
    pub block_number: u64,
    /// Transaction hash
    pub transaction_hash: String,
    /// Log index within the transaction
    pub log_index: u32,
    /// Timestamp
    pub timestamp: u64,
    /// Event signature (for filtering)
    pub signature: String,
    /// Topics (indexed parameters)
    pub topics: Vec<String>,
}

/// Event filter for querying
#[derive(Debug, Clone)]
pub struct EventFilter {
    /// Contract addresses to filter by
    pub contract_addresses: Option<Vec<String>>,
    /// Event names to filter by
    pub event_names: Option<Vec<String>>,
    /// Block range
    pub from_block: Option<u64>,
    pub to_block: Option<u64>,
    /// Transaction hash
    pub transaction_hash: Option<String>,
    /// Topics to filter by
    pub topics: Option<Vec<String>>,
    /// Maximum number of results
    pub limit: Option<usize>,
    /// Offset for pagination
    pub offset: Option<usize>,
}

/// Event query result
#[derive(Debug, Clone)]
pub struct EventQueryResult {
    /// Matching events
    pub events: Vec<ContractEvent>,
    /// Total count (before limit/offset)
    pub total_count: usize,
    /// Whether there are more results
    pub has_more: bool,
}

impl EventLogger {
    pub fn new(max_events: usize) -> Self {
        Self {
            events: Arc::new(RwLock::new(VecDeque::new())),
            contract_index: Arc::new(RwLock::new(HashMap::new())),
            event_name_index: Arc::new(RwLock::new(HashMap::new())),
            block_index: Arc::new(RwLock::new(HashMap::new())),
            tx_index: Arc::new(RwLock::new(HashMap::new())),
            max_events,
        }
    }

    /// Emit a new event
    pub async fn emit_event(
        &self,
        contract_address: String,
        event_name: String,
        data: HashMap<String, Value>,
        block_number: u64,
        transaction_hash: String,
        log_index: u32,
    ) -> Result<String> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let event_id = self.generate_event_id(&contract_address, &event_name, timestamp);
        let signature = self.generate_event_signature(&event_name, &data);
        let topics = self.extract_topics(&data);

        let event = ContractEvent {
            id: event_id.clone(),
            contract_address,
            event_name,
            data,
            block_number,
            transaction_hash,
            log_index,
            timestamp,
            signature,
            topics,
        };

        // Store event
        let mut events = self.events.write().await;
        events.push_back(event.clone());

        // Maintain size limit
        if events.len() > self.max_events {
            if let Some(old_event) = events.pop_front() {
                self.remove_from_indexes(&old_event).await;
            }
        }

        // Update indexes
        self.update_indexes(&event, events.len() - 1).await;

        Ok(event_id)
    }

    /// Query events with filter
    pub async fn query_events(&self, filter: EventFilter) -> Result<EventQueryResult> {
        let events = self.events.read().await;
        let mut matching_indices = Vec::new();

        // Apply filters
        if let Some(contract_addresses) = &filter.contract_addresses {
            for address in contract_addresses {
                if let Some(indices) = self.contract_index.read().await.get(address) {
                    matching_indices.extend(indices.iter());
                }
            }
        } else if let Some(event_names) = &filter.event_names {
            for event_name in event_names {
                if let Some(indices) = self.event_name_index.read().await.get(event_name) {
                    matching_indices.extend(indices.iter());
                }
            }
        } else if let Some(block_range) = filter.from_block {
            let to_block = filter.to_block.unwrap_or(u64::MAX);
            for block_num in block_range..=to_block {
                if let Some(indices) = self.block_index.read().await.get(&block_num) {
                    matching_indices.extend(indices.iter());
                }
            }
        } else if let Some(tx_hash) = &filter.transaction_hash {
            if let Some(indices) = self.tx_index.read().await.get(tx_hash) {
                matching_indices.extend(indices.iter());
            }
        } else {
            // No specific filter, return all events
            matching_indices = (0..events.len()).collect();
        }

        // Remove duplicates and sort
        matching_indices.sort();
        matching_indices.dedup();

        // Apply additional filters
        let mut filtered_events = Vec::new();
        for &index in &matching_indices {
            if let Some(event) = events.get(index) {
                if self.matches_filter(event, &filter) {
                    filtered_events.push(event.clone());
                }
            }
        }

        // Apply pagination
        let total_count = filtered_events.len();
        let offset = filter.offset.unwrap_or(0);
        let limit = filter.limit.unwrap_or(100);

        let start = offset.min(filtered_events.len());
        let end = (start + limit).min(filtered_events.len());
        let has_more = end < filtered_events.len();

        let events = if start < filtered_events.len() {
            filtered_events[start..end].to_vec()
        } else {
            Vec::new()
        };

        Ok(EventQueryResult {
            events,
            total_count,
            has_more,
        })
    }

    /// Get events for a specific contract
    pub async fn get_contract_events(
        &self,
        contract_address: &str,
        limit: Option<usize>,
    ) -> Result<Vec<ContractEvent>> {
        let filter = EventFilter {
            contract_addresses: Some(vec![contract_address.to_string()]),
            event_names: None,
            from_block: None,
            to_block: None,
            transaction_hash: None,
            topics: None,
            limit,
            offset: None,
        };

        let result = self.query_events(filter).await?;
        Ok(result.events)
    }

    /// Get events by name
    pub async fn get_events_by_name(
        &self,
        event_name: &str,
        limit: Option<usize>,
    ) -> Result<Vec<ContractEvent>> {
        let filter = EventFilter {
            contract_addresses: None,
            event_names: Some(vec![event_name.to_string()]),
            from_block: None,
            to_block: None,
            transaction_hash: None,
            topics: None,
            limit,
            offset: None,
        };

        let result = self.query_events(filter).await?;
        Ok(result.events)
    }

    /// Get events in block range
    pub async fn get_events_in_range(
        &self,
        from_block: u64,
        to_block: u64,
        limit: Option<usize>,
    ) -> Result<Vec<ContractEvent>> {
        let filter = EventFilter {
            contract_addresses: None,
            event_names: None,
            from_block: Some(from_block),
            to_block: Some(to_block),
            transaction_hash: None,
            topics: None,
            limit,
            offset: None,
        };

        let result = self.query_events(filter).await?;
        Ok(result.events)
    }

    /// Get event statistics
    pub async fn get_stats(&self) -> Result<EventStats> {
        let events = self.events.read().await;
        let contract_index = self.contract_index.read().await;
        let event_name_index = self.event_name_index.read().await;

        let total_events = events.len();
        let unique_contracts = contract_index.len();
        let unique_event_names = event_name_index.len();

        let mut events_by_contract = HashMap::new();
        for (contract, indices) in contract_index.iter() {
            events_by_contract.insert(contract.clone(), indices.len());
        }

        let mut events_by_name = HashMap::new();
        for (event_name, indices) in event_name_index.iter() {
            events_by_name.insert(event_name.clone(), indices.len());
        }

        Ok(EventStats {
            total_events,
            unique_contracts,
            unique_event_names,
            events_by_contract,
            events_by_name,
        })
    }

    /// Generate event ID
    fn generate_event_id(&self, contract_address: &str, event_name: &str, timestamp: u64) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(contract_address.as_bytes());
        hasher.update(event_name.as_bytes());
        hasher.update(&timestamp.to_be_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Generate event signature
    fn generate_event_signature(&self, event_name: &str, data: &HashMap<String, Value>) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(event_name.as_bytes());
        
        let mut keys: Vec<&String> = data.keys().collect();
        keys.sort();
        for key in keys {
            hasher.update(key.as_bytes());
        }
        
        format!("{:x}", hasher.finalize())
    }

    /// Extract topics from event data
    fn extract_topics(&self, data: &HashMap<String, Value>) -> Vec<String> {
        let mut topics = Vec::new();
        
        // Add indexed parameters as topics
        for (key, value) in data {
            if key.starts_with("indexed_") {
                topics.push(format!("{}:{}", key, self.value_to_string(value)));
            }
        }
        
        topics
    }

    /// Convert value to string
    fn value_to_string(&self, value: &Value) -> String {
        match value {
            Value::Integer(i) => i.to_string(),
            Value::String(s) => s.clone(),
            Value::Boolean(b) => b.to_string(),
            Value::Address(a) => a.clone(),
            Value::Array(arr) => format!("{:?}", arr),
            Value::Null => "null".to_string(),
        }
    }

    /// Update indexes when adding an event
    async fn update_indexes(&self, event: &ContractEvent, index: usize) {
        // Contract index
        {
            let mut contract_index = self.contract_index.write().await;
            contract_index
                .entry(event.contract_address.clone())
                .or_insert_with(Vec::new)
                .push(index);
        }

        // Event name index
        {
            let mut event_name_index = self.event_name_index.write().await;
            event_name_index
                .entry(event.event_name.clone())
                .or_insert_with(Vec::new)
                .push(index);
        }

        // Block index
        {
            let mut block_index = self.block_index.write().await;
            block_index
                .entry(event.block_number)
                .or_insert_with(Vec::new)
                .push(index);
        }

        // Transaction index
        {
            let mut tx_index = self.tx_index.write().await;
            tx_index
                .entry(event.transaction_hash.clone())
                .or_insert_with(Vec::new)
                .push(index);
        }
    }

    /// Remove event from indexes
    async fn remove_from_indexes(&self, _event: &ContractEvent) {
        // Note: This is a simplified implementation
        // In production, you'd need to maintain reverse indexes
        // or use a more sophisticated indexing strategy
    }

    /// Check if event matches filter
    fn matches_filter(&self, event: &ContractEvent, filter: &EventFilter) -> bool {
        // Contract address filter
        if let Some(contract_addresses) = &filter.contract_addresses {
            if !contract_addresses.contains(&event.contract_address) {
                return false;
            }
        }

        // Event name filter
        if let Some(event_names) = &filter.event_names {
            if !event_names.contains(&event.event_name) {
                return false;
            }
        }

        // Block range filter
        if let Some(from_block) = filter.from_block {
            if event.block_number < from_block {
                return false;
            }
        }
        if let Some(to_block) = filter.to_block {
            if event.block_number > to_block {
                return false;
            }
        }

        // Transaction hash filter
        if let Some(tx_hash) = &filter.transaction_hash {
            if event.transaction_hash != *tx_hash {
                return false;
            }
        }

        // Topics filter
        if let Some(topics) = &filter.topics {
            for topic in topics {
                if !event.topics.contains(topic) {
                    return false;
                }
            }
        }

        true
    }
}

/// Event statistics
#[derive(Debug, Clone)]
pub struct EventStats {
    pub total_events: usize,
    pub unique_contracts: usize,
    pub unique_event_names: usize,
    pub events_by_contract: HashMap<String, usize>,
    pub events_by_name: HashMap<String, usize>,
}

impl Default for EventLogger {
    fn default() -> Self {
        Self::new(10000) // Default max 10k events
    }
}
