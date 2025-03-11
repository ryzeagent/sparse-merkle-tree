use thiserror::Error;

#[derive(Debug, Error)]
pub enum MerkleError {
    #[error("leaf index {index} out of bounds for depth {depth}")]
    IndexOutOfBounds { index: u64, depth: usize },
    #[error("proof length mismatch: expected {expected}, got {got}")]
    ProofLengthMismatch { expected: usize, got: usize },
}
