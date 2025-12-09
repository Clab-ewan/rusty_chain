use crate::error::{MempoolError, RustyChainError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub enum Status {
    Validated,
    Pending,
    Rejected,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Transaction {
    pub from: [u8; 32],
    pub to: [u8; 32],
    pub amount: u128,
    pub date: DateTime<Utc>,
    status: Status,
}

#[derive(Deserialize, Serialize)]
pub struct Mempool {
    pending: Vec<Transaction>,
    max_size: usize,
}

impl Transaction {
    pub fn new(from: [u8; 32], to: [u8; 32], amount: u128) -> Self {
        let tx = if amount > 0 {
            Transaction {
                from,
                to,
                amount,
                date: Utc::now(),
                status: Status::Pending,
            }
        } else {
            // Handle the case where amount is 0 or negative
            Transaction {
                from,
                to,
                amount: 0,
                date: Utc::now(),
                status: Status::Rejected,
            }
        };
        return tx;
    }

    pub fn get_status(&self) -> &Status {
        &self.status
    }

    pub fn validate(&mut self) {
        self.status = Status::Validated;
    }

    pub fn reject(&mut self) {
        self.status = Status::Rejected;
    }
}

impl Mempool {
    pub fn new(max_size: usize) -> Self {
        Mempool {
            pending: Vec::new(),
            max_size,
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction) -> Result<(), MempoolError> {
        if self.pending.len() >= self.max_size {
            return Err(MempoolError::Full {
                max_size: self.max_size,
            });
        }

        if self.contains(&tx) {
            return Err(MempoolError::DuplicateTransaction);
        }

        self.pending.push(tx);
        Ok(())
    }

    pub fn get_transactions(&self, count: usize) -> Vec<Transaction> {
        self.pending.iter().take(count).cloned().collect()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
    }

    fn contains(&self, tx: &Transaction) -> bool {
        self.pending.iter().any(|t: &Transaction| {
            t.from == tx.from && t.to == tx.to && t.amount == tx.amount && t.date == tx.date
        })
    }

    pub fn remove_mined_transactions(&mut self, transactions: Vec<Transaction>) {
        // Retirer les transactions minées de la mempool
        self.pending.retain(|pending_tx| {
            !transactions.iter().any(|tx| {
                tx.from == pending_tx.from
                    && tx.to == pending_tx.to
                    && tx.amount == pending_tx.amount
                    && tx.date == pending_tx.date
            })
        });
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }
}
