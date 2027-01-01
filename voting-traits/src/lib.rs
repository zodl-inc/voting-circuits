//! Traits that separate the shielded-voting crates from a cryptography backend.
//!
//! A backend is one family of cryptography crates, for example `pasta_curves`
//! and `halo2_gadgets`. The voting crates above the circuits use the traits of
//! this crate, and an application chooses the backend by naming a type that
//! implements them. `voting-crypto-deps` has such a type, `Pallas`, for the
//! backend that its Cargo features select.

#![deny(missing_debug_implementations)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![forbid(unsafe_code)]

use std::{fmt::Debug, hash::Hash, sync::OnceLock};

use ff::{FromUniformBytes, PrimeField};

/// The field in which shielded voting hashes, and the hash permutation over it.
///
/// The supertraits let a type that is generic over a curve derive the same
/// standard traits as one that is not.
pub trait VotingCurve: Copy + Debug + Ord + Hash + Send + Sync + 'static {
    /// The field of the curve's coordinates, in which every tree node and
    /// nullifier lies.
    ///
    /// Implementations must order elements as the integers from 0 to the
    /// modulus minus one, because the nullifier tree searches sorted ranges.
    /// [`PrimeField::from_repr`] must reject every encoding that is not
    /// canonical. An encoding is little-endian.
    type Base: PrimeField<Repr = [u8; 32]> + FromUniformBytes<64> + Ord;

    /// Applies the Poseidon permutation P128Pow5T3 to `state`.
    ///
    /// The permutation has width 3, rate 2, 8 full rounds and 56 partial
    /// rounds. The last element of `state` is the sponge's capacity.
    fn poseidon_permute(state: &mut [Self::Base; 3]);

    /// Returns the storage for the roots of empty subtrees of the vote
    /// commitment tree.
    ///
    /// The tree crate fills the storage on first use. Each implementation must
    /// return its own `static`, because two curves have different roots.
    fn vote_tree_empty_roots() -> &'static OnceLock<Vec<Self::Base>>;
}
