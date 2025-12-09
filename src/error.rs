use thiserror::Error;

/// Enumération principale des erreurs pour Rusty Chain
#[derive(Error, Debug)]
pub enum RustyChainError {
    /// Erreurs d'entrée/sortie (lecture/écriture de fichiers)
    #[error("Erreur I/O: {0}")]
    Io(#[from] std::io::Error),

    /// Erreurs de sérialisation/désérialisation JSON
    #[error("Erreur de sérialisation JSON: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Erreurs de conversion hexadécimale
    #[error("Erreur de conversion hexadécimale: {0}")]
    HexConversion(#[from] hex::FromHexError),

    /// Erreurs liées au mining
    #[error("Erreur de minage: {0}")]
    Mining(String),

    /// Erreurs de validation de la blockchain
    #[error("Erreur de validation de la blockchain: {0}")]
    Validation(String),

    /// Erreurs de la mempool
    #[error("Erreur de mempool: {0}")]
    Mempool(#[from] MempoolError),

    /// Blockchain vide
    #[error("La blockchain est vide")]
    EmptyBlockchain,

    /// Index de bloc invalide
    #[error("Index de bloc invalide: {0}")]
    InvalidBlockIndex(usize),

    /// Transaction négative
    #[error("Transaction ne peut pas être négative")]
    NegativeTransaction(u128),
}

/// Erreurs spécifiques à la mempool
#[derive(Error, Debug)]
pub enum MempoolError {
    #[error("La mempool est pleine (capacité maximale: {max_size})")]
    Full { max_size: usize },

    #[error("Transaction dupliquée détectée")]
    DuplicateTransaction,

    #[error("Transaction invalide: {0}")]
    InvalidTransaction(String),
}

/// Type Result personnalisé pour Rusty Chain
pub type Result<T> = std::result::Result<T, RustyChainError>;
