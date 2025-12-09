use crate::{blockchain::Blockchain, error::Result, transaction::Transaction};
use chrono::{DateTime, Utc};
use hex::FromHex;
use sha2::{Digest, Sha256};
use std::fs;

pub fn calculate_hash(
    index: &usize,
    transactions: &Vec<Transaction>,
    nonce: &u128,
    previous_hash: &[u8; 32],
    timestamp: &DateTime<Utc>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(index.to_be_bytes());
    hasher.update(nonce.to_be_bytes());
    hasher.update((transactions.len() as u64).to_be_bytes());
    for tx in transactions {
        hasher.update(tx.from);
        hasher.update(tx.to);
        hasher.update(tx.amount.to_be_bytes());
        hasher.update(tx.date.to_string().as_bytes());
    }
    hasher.update(timestamp.to_string().as_bytes());
    hasher.update(previous_hash);

    hasher.finalize().into()
}

pub fn hash_to_hex(hash: &[u8; 32]) -> String {
    hex::encode(hash)
}

pub fn hex_to_hash(hex: &str) -> Result<[u8; 32]> {
    Ok(<[u8; 32]>::from_hex(hex)?)
}

pub fn load_blockchain(file_path: &str) -> Result<Blockchain> {
    let content = fs::read_to_string(file_path)?;
    let blockchain = serde_json::from_str::<Blockchain>(&content)?;
    Ok(blockchain)
}

pub fn save_blockchain(blockchain: &Blockchain, file_path: &str) -> Result<()> {
    let json_string = serde_json::to_string_pretty(blockchain)?;
    fs::write(file_path, json_string)?;
    Ok(())
}

#[test]
fn test_block_hash() {
    let index = 1;
    let transactions = vec![Transaction::new([0u8; 32], [0u8; 32], 0u128)];
    let nonce = 42u128;
    let previous_hash = [0u8; 32];
    let timestamp = DateTime::parse_from_rfc3339("2025-11-10T12:00:00+00:00")
        .unwrap()
        .with_timezone(&Utc);

    let hash1 = calculate_hash(&index, &transactions, &nonce, &previous_hash, &timestamp);
    let hash2 = calculate_hash(&index, &transactions, &nonce, &previous_hash, &timestamp);

    // Vérifier que les deux hashes sont identiques
    assert_eq!(hash1, hash2, "Le même block devrait produire le même hash");

    // Bonus: vérifier la conversion hex (round-trip)
    let hex = hash_to_hex(&hash1);
    let hash_decoded = hex_to_hash(&hex).expect("Erreur lors du décodage hex");
    assert_eq!(
        hash1, hash_decoded,
        "La conversion hex devrait être réversible"
    );
}
