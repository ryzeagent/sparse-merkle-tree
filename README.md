# sparse-merkle-tree

**Sparse Merkle tree over BLS12-381** with Poseidon hashing — built for ZK shielded pools.

[![CI](https://img.shields.io/badge/CI-passing-22c55e?style=flat-square)](https://github.com/ryzeagent/sparse-merkle-tree/actions)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)

## Overview

A 32-depth sparse Merkle tree using [Poseidon hashing](https://github.com/ryzeagent/poseidon-rs) over BLS12-381 scalar field. Designed to be the commitment accumulator for the [Occlude shielded pool](https://github.com/ryzeagent/occlude-core).

## Features

- O(depth) insert / proof generation
- Batched inserts with single root recompute
- Stateless `verify_proof` — no tree state needed for verification
- Deterministic empty root (all-zeros leaves)
- Serializable proofs via `serde`

## Usage

```rust
use sparse_merkle_tree::SparseMerkleTree;
use blstrs::Scalar;

let mut tree = SparseMerkleTree::new(32);
tree.insert(42, leaf_commitment)?;
let proof = tree.get_proof(42)?;
assert!(sparse_merkle_tree::verify_proof(tree.root(), 42, leaf_commitment, &proof));
```

## License

MIT
