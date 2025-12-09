use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::utils::{calculate_hash};
use crate::transaction::Transaction;


#[derive(Deserialize, Serialize, Clone)]
pub struct Block {
    index: usize,
    transactions: Vec<Transaction>,
    timestamp: DateTime<Utc>,
    nonce: u128,
    previous_hash: [u8; 32],
    block_hash: [u8; 32],
}

impl Block {
    pub fn new(
        index: usize,
        transactions: Vec<Transaction>,
        nonce: u128,
        previous_hash: [u8; 32],
    ) -> Self {
        let timestamp: DateTime<Utc> = Utc::now();
        let block_hash: [u8; 32] =
            calculate_hash(&index, &transactions, &nonce, &previous_hash, &timestamp);
        Block {
            index,
            transactions,
            timestamp,
            nonce,
            previous_hash,
            block_hash,
        }
    }

    // Getters
    pub fn get_index(&self) -> usize {
        self.index
    }

    pub fn get_transactions(&self) -> Vec<Transaction> {
        self.transactions.clone()
    }

    pub fn get_timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    pub fn get_nonce(&self) -> u128 {
        self.nonce
    }

    pub fn get_previous_hash(&self) -> [u8; 32] {
        self.previous_hash
    }

    pub fn get_block_hash(&self) -> [u8; 32] {
        self.block_hash
    }

    // Setters
    pub fn set_nonce(&mut self, nonce: u128) {
        self.nonce = nonce;
    }

    pub fn set_block_hash(&mut self, hash: [u8; 32]) {
        self.block_hash = hash;
    }
}
