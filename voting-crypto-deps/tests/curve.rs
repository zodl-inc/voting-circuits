//! Properties of the `VotingCurve` implementation of the selected backend.

#![cfg(any(feature = "vct", feature = "lrz-vct"))]

use proptest::prelude::*;
use voting_crypto_deps::{
    halo2_gadgets::poseidon::primitives::{ConstantLength, Hash, P128Pow5T3},
    pasta_curves::group::ff::{Field, FromUniformBytes, PrimeField},
    Pallas,
};
use voting_traits::VotingCurve;

type Base = <Pallas as VotingCurve>::Base;

fn uniform_base() -> impl Strategy<Value = Base> {
    (any::<[u8; 32]>(), any::<[u8; 32]>()).prop_map(|(low, high)| {
        let mut bytes = [0; 64];
        bytes[..32].copy_from_slice(&low);
        bytes[32..].copy_from_slice(&high);
        Base::from_uniform_bytes(&bytes)
    })
}

/// Uniform elements, and elements near both ends of the field.
fn base() -> impl Strategy<Value = Base> {
    prop_oneof![
        uniform_base(),
        any::<u64>().prop_map(Base::from),
        any::<u64>().prop_map(|distance| -Base::from(distance)),
    ]
}

/// The encoding with its most significant byte first.
fn big_endian(element: &Base) -> [u8; 32] {
    let mut bytes = element.to_repr();
    bytes.reverse();
    bytes
}

/// The little-endian encoding of the field's modulus, which is not an element.
fn modulus() -> [u8; 32] {
    let mut bytes = (-Base::ONE).to_repr();
    // The modulus is odd, so `p - 1` is even and adding 1 carries nowhere.
    assert_eq!(bytes[0] & 1, 0);
    bytes[0] += 1;
    bytes
}

#[test]
fn values_outside_the_field_do_not_decode() {
    for bytes in [modulus(), [0xff; 32]] {
        assert!(bool::from(Base::from_repr(bytes).is_none()));
    }
}

proptest! {
    #[test]
    fn permutation_matches_halo2_poseidon(left in base(), right in base()) {
        // Halo2 puts `length * 2^64` in the capacity element.
        let mut state = [left, right, Base::from_u128(2 << 64)];
        Pallas::poseidon_permute(&mut state);
        let expected = Hash::<_, P128Pow5T3, ConstantLength<2>, 3, 2>::init().hash([left, right]);
        prop_assert_eq!(state[0], expected);
    }

    #[test]
    fn base_encoding_is_canonical(bytes in any::<[u8; 32]>(), element in base()) {
        if let Some(decoded) = Option::<Base>::from(Base::from_repr(bytes)) {
            prop_assert_eq!(decoded.to_repr(), bytes);
        }
        prop_assert_eq!(Option::<Base>::from(Base::from_repr(element.to_repr())), Some(element));
    }

    #[test]
    fn base_order_is_integer_order(left in base(), right in base()) {
        prop_assert_eq!(left.cmp(&right), big_endian(&left).cmp(&big_endian(&right)));
    }
}
