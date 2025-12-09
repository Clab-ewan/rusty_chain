use crate::block::Block;
use crate::error::{Result, RustyChainError};
use crate::proof_of_work::{Difficulty, proof_of_work};
use crate::transaction::{Mempool, Transaction};
use crate::utils::calculate_hash;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

#[derive(Deserialize, Serialize)]
pub struct Blockchain {
    block_index: usize,
    difficulty: Difficulty,
    mempool: Mempool,
    blocks: Vec<Block>,
}

impl Blockchain {
    pub fn new(difficulty: &Difficulty) -> Self {
        let mut genesis = Block::new(0, vec![], 0u128, [0u8; 32]);
        proof_of_work(&mut genesis, difficulty);
        Blockchain {
            block_index: 1,
            difficulty: difficulty.clone(),
            mempool: Mempool::new(1000),
            blocks: vec![genesis],
        }
    }

    pub fn mine_block(&mut self) -> Result<Block> {
        let mut mined_transactions = self.mempool.get_transactions(100);

        // Valider toutes les transactions avant de les ajouter au bloc
        for tx in &mut mined_transactions {
            tx.validate();
        }

        let mut block = Block::new(
            self.block_index,
            mined_transactions.clone(),
            0,
            self.get_last_block()?.get_block_hash(),
        );
        proof_of_work(&mut block, &self.difficulty);
        self.mempool.remove_mined_transactions(mined_transactions);
        self.blocks.push(block.clone());
        self.block_index += 1;
        Ok(block)
    }

    pub fn is_valid(&self) -> bool {
        for (i, block) in self.blocks.iter().enumerate() {
            let recalculated_hash = calculate_hash(
                &block.get_index(),
                &block.get_transactions(),
                &block.get_nonce(),
                &block.get_previous_hash(),
                &block.get_timestamp(),
            );

            if recalculated_hash != block.get_block_hash() {
                return false;
            }

            if i > 0 {
                if block.get_previous_hash() != self.blocks[i - 1].get_block_hash() {
                    return false;
                }
            } else {
                if block.get_previous_hash() != [0u8; 32] {
                    return false;
                }
            }
        }
        true
    }

    pub fn calculate_balance(&self, address: &[u8; 32]) -> u128 {
        let mut balance: u128 = 0;
        for block in &self.blocks {
            for tx in block.get_transactions() {
                if &tx.to == address {
                    balance = balance.saturating_add(tx.amount);
                }
                if &tx.from == address {
                    balance = balance.saturating_sub(tx.amount);
                }
            }
        }
        balance
    }

    pub fn get_last_block(&self) -> Result<&Block> {
        self.blocks.last().ok_or(RustyChainError::EmptyBlockchain)
    }

    pub fn add_transaction(&mut self, tx: Transaction) -> Result<()> {
        self.mempool.add_transaction(tx)?;
        Ok(())
    }
}

impl Display for Blockchain {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Blockchain Info:")?;
        writeln!(f, "  Difficulty: {:?}", self.difficulty)?;
        writeln!(f, "  Mempool: {} pending transactions", self.mempool.len())?;
        writeln!(f, "  Blocks: {}", self.blocks.len())?;
        for block in &self.blocks {
            writeln!(f, "    Block #{}", block.get_index())?;
            writeln!(f, "      Hash: {}", hex::encode(block.get_block_hash()))?;
            writeln!(f, "      Prev: {}", hex::encode(block.get_previous_hash()))?;
            writeln!(f, "      Txns: {}", block.get_transactions().len())?;
        }
        Ok(())
    }
}
