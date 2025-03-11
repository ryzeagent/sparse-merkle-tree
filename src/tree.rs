use blstrs::Scalar;
use std::collections::HashMap;
use crate::error::MerkleError;
use crate::proof::MerkleProof;
use poseidon_rs::poseidon_hash_two;
use ff::Field;

pub struct SparseMerkleTree {
    depth: usize,
    nodes: HashMap<(usize, u64), Scalar>,
    zero_values: Vec<Scalar>,
}

impl SparseMerkleTree {
    pub fn new(depth: usize) -> Self {
        let mut zero_values = vec![Scalar::zero(); depth + 1];
        for i in (0..depth).rev() {
            zero_values[i] = poseidon_hash_two(zero_values[i + 1], zero_values[i + 1]);
        }
        Self { depth, nodes: HashMap::new(), zero_values }
    }

    pub fn root(&self) -> Scalar {
        self.get_node(0, 0)
    }

    pub fn insert(&mut self, index: u64, value: Scalar) -> Result<(), MerkleError> {
        if index >= (1u64 << self.depth) {
            return Err(MerkleError::IndexOutOfBounds { index, depth: self.depth });
        }
        self.nodes.insert((self.depth, index), value);
        let mut idx = index;
        for level in (0..self.depth).rev() {
            let sibling = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            let left  = if idx % 2 == 0 { self.get_node(level + 1, idx) } else { self.get_node(level + 1, sibling) };
            let right = if idx % 2 == 0 { self.get_node(level + 1, sibling) } else { self.get_node(level + 1, idx) };
            self.nodes.insert((level, idx / 2), poseidon_hash_two(left, right));
            idx /= 2;
        }
        Ok(())
    }

    pub fn get_proof(&self, index: u64) -> Result<MerkleProof, MerkleError> {
        if index >= (1u64 << self.depth) {
            return Err(MerkleError::IndexOutOfBounds { index, depth: self.depth });
        }
        let mut siblings = Vec::with_capacity(self.depth);
        let mut idx = index;
        for level in (0..self.depth).rev() {
            let sib = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            siblings.push(self.get_node(level + 1, sib));
            idx /= 2;
        }
        Ok(MerkleProof { siblings, index })
    }

    fn get_node(&self, level: usize, index: u64) -> Scalar {
        *self.nodes.get(&(level, index)).unwrap_or(&self.zero_values[level])
    }
}
