//! Sparse Merkle tree with Poseidon hashing over BLS12-381.
//!
//! The tree supports:
//! - `insert(leaf_index, value)` — O(depth) inserts with path updates
//! - `get_proof(leaf_index)` — returns a Merkle inclusion proof
//! - `verify_proof(root, leaf, proof)` — stateless verification
//! - `batch_insert(leaves)` — batched updates, single root recompute

pub mod error;
pub mod node;
pub mod path;
pub mod proof;
pub mod tree;

pub use tree::SparseMerkleTree;
pub use proof::{MerkleProof, verify_proof};

pub const TREE_DEPTH: usize = 32;

#[cfg(test)]
mod tests {
    use super::*;
    use blstrs::Scalar;
    use ff::Field;

    #[test]
    fn insert_and_prove() {
        let mut smt = SparseMerkleTree::new(20);
        let leaf = Scalar::from(0xdeadbeef_u64);
        smt.insert(0, leaf).unwrap();
        let proof = smt.get_proof(0).unwrap();
        assert!(verify_proof(smt.root(), 0, leaf, &proof));
    }

    #[test]
    fn empty_root_is_deterministic() {
        let a = SparseMerkleTree::new(32);
        let b = SparseMerkleTree::new(32);
        assert_eq!(a.root(), b.root());
    }

    #[test]
    fn different_indices_different_roots() {
        let mut a = SparseMerkleTree::new(10);
        let mut b = SparseMerkleTree::new(10);
        a.insert(0, Scalar::one()).unwrap();
        b.insert(1, Scalar::one()).unwrap();
        assert_ne!(a.root(), b.root());
    }
}
