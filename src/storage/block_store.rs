use crate::blockchain::block::Block;
use crate::storage::Database;

#[allow(dead_code)]
use anyhow::Result;
use bincode;

/// Block storage and retrieval operations
pub struct BlockStore {
    db: Database,
}

impl BlockStore {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Store a block in the database
    pub fn store_block(&self, block: &Block) -> Result<()> {
        let key = block.index.to_be_bytes();
        let value = bincode::serialize(block)?;
        self.db.blocks.insert(key, value)?;
        Ok(())
    }

    /// Retrieve a block by index
    pub fn get_block(&self, index: u32) -> Result<Option<Block>> {
        let key = index.to_be_bytes();
        if let Some(data) = self.db.blocks.get(key)? {
            let block = bincode::deserialize(&data)?;
            Ok(Some(block))
        } else {
            Ok(None)
        }
    }

    /// Get the latest block (highest index)
    pub fn get_latest_block(&self) -> Result<Option<Block>> {
        let mut latest_block: Option<Block> = None;
        let mut latest_index = 0u32;

        for result in self.db.blocks.iter() {
            let (key, value) = result?;
            let index = u32::from_be_bytes([
                key[0], key[1], key[2], key[3]
            ]);
            
            if index > latest_index {
                if let Ok(block) = bincode::deserialize::<Block>(&value) {
                    latest_block = Some(block);
                    latest_index = index;
                }
            }
        }

        Ok(latest_block)
    }

    /// Get all blocks in order
    pub fn get_all_blocks(&self) -> Result<Vec<Block>> {
        let mut blocks = Vec::new();
        
        for result in self.db.blocks.iter() {
            let (_, value) = result?;
            if let Ok(block) = bincode::deserialize::<Block>(&value) {
                blocks.push(block);
            }
        }

        // Sort by index to ensure correct order
        blocks.sort_by_key(|b| b.index);
        Ok(blocks)
    }

    /// Get blocks in a range
    pub fn get_blocks_range(&self, start: u32, end: u32) -> Result<Vec<Block>> {
        let mut blocks = Vec::new();
        
        for index in start..=end {
            if let Some(block) = self.get_block(index)? {
                blocks.push(block);
            }
        }
        
        Ok(blocks)
    }

    /// Check if a block exists
    pub fn has_block(&self, index: u32) -> Result<bool> {
        let key = index.to_be_bytes();
        Ok(self.db.blocks.contains_key(key)?)
    }

    /// Get the total number of blocks
    pub fn block_count(&self) -> Result<u32> {
        self.db.block_count()
    }

    /// Get block height (highest index + 1)
    pub fn get_height(&self) -> Result<u32> {
        if let Some(latest) = self.get_latest_block()? {
            Ok(latest.index + 1)
        } else {
            Ok(0)
        }
    }

    /// Store multiple blocks in a batch
    pub fn store_blocks_batch(&self, blocks: &[Block]) -> Result<()> {
        let mut batch = sled::Batch::default();
        
        for block in blocks {
            let key = block.index.to_be_bytes();
            let value = bincode::serialize(block)?;
            batch.insert(&key, value);
        }
        
        self.db.blocks.apply_batch(batch)?;
        Ok(())
    }

    /// Get block statistics
    pub fn get_stats(&self) -> Result<BlockStats> {
        let count = self.block_count()?;
        let height = self.get_height()?;
        
        Ok(BlockStats {
            total_blocks: count,
            height,
        })
    }
}

#[derive(Debug, Clone)]
pub struct BlockStats {
    pub total_blocks: u32,
    pub height: u32,
}

impl std::fmt::Display for BlockStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Block Stats: {} blocks, height {}",
            self.total_blocks, self.height
        )
    }
}
