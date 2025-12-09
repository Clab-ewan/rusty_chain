use crate::block::Block;
use crate::utils::{calculate_hash, hash_to_hex};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Difficulty {
    difficulty_level: usize,
}

impl Difficulty {
    pub fn new(difficulty_level: usize) -> Self {
        Difficulty { difficulty_level }
    }

    pub fn meets_difficulty(&self, hash_hex: &str) -> bool {
        hash_hex.starts_with(&"0".repeat(self.difficulty_level))
    }
}

/// Effectue le proof of work sur un bloc en trouvant un nonce valide
///
/// # Arguments
/// * `block` - Bloc mutable à miner
/// * `difficulty` - Structure de difficulté qui définit les contraintes
pub fn proof_of_work(block: &mut Block, difficulty: &Difficulty) {
    let mut nonce = 0u128;

    loop {
        let current_hash = calculate_hash(
            &block.get_index(),
            &block.get_transactions(),
            &nonce,
            &block.get_previous_hash(),
            &block.get_timestamp(),
        );

        let hash_hex = hash_to_hex(&current_hash);

        if difficulty.meets_difficulty(&hash_hex) {
            block.set_nonce(nonce);
            block.set_block_hash(current_hash);
            println!("✓ Bloc miné! Nonce: {}, Hash: {}", nonce, hash_hex);
            break;
        }

        nonce += 1;
    }
}
