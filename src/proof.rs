use blstrs::Scalar;
use serde::{Deserialize, Serialize};
use poseidon_rs::poseidon_hash_two;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleProof {
    pub siblings: Vec<Scalar>,
    pub index: u64,
}

pub fn verify_proof(root: Scalar, index: u64, leaf: Scalar, proof: &MerkleProof) -> bool {
    let mut current = leaf;
    let mut idx = index;
    for &sibling in &proof.siblings {
        current = if idx % 2 == 0 {
            poseidon_hash_two(current, sibling)
        } else {
            poseidon_hash_two(sibling, current)
        };
        idx /= 2;
    }
    current == root
}
