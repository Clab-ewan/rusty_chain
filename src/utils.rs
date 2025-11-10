use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use hex::{FromHex, FromHexError};

pub fn calculate_hash(
    index: &u128,
    transactions: &Vec<String>,
    nonce: &u128,
    previous_hash: &[u8; 32],
    timestamp: &DateTime<Utc>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(index.to_be_bytes());
    hasher.update(nonce.to_be_bytes());
    hasher.update((transactions.len() as u64).to_be_bytes());
    for tx in transactions {
        hasher.update((tx.as_bytes().len() as u64).to_be_bytes());
        hasher.update(tx.as_bytes());
    }
    hasher.update(timestamp.to_string().as_bytes());
    hasher.update(previous_hash);

    hasher.finalize().into()
}

pub fn hash_to_hex(hash: &[u8; 32]) -> String {
    hex::encode(hash)
}

pub fn hex_to_hash(hex: &str) -> Result<[u8; 32], hex::FromHexError> {
    <[u8; 32]>::from_hex(hex)

}
