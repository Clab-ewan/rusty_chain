use chrono::{DateTime, Utc};
use crate::utils::{calculate_hash, hash_to_hex};

pub struct Block {
    index: u128,
    transactions: Vec<String>,
    timestamp: DateTime<Utc>,
    nonce: u128,
    previous_hash: [u8; 32],
    block_hash: [u8; 32],
}

impl Block {

    pub fn new(index: u128, transactions: Vec<String>, nonce: u128, previous_hash: [u8; 32]) -> Self {
        let timestamp: DateTime<Utc> = Utc::now();    
        let block_hash: [u8; 32] = calculate_hash(&index, &transactions, &nonce, &previous_hash, &timestamp);
        Block {
            index,
            transactions,
            timestamp,
            nonce,
            previous_hash,
            block_hash,
        }
    }
    
}
