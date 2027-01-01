//! The voting curve of the selected backend.

use std::sync::{LazyLock, OnceLock};

use voting_traits::VotingCurve;

use crate::{
    halo2_gadgets::poseidon::primitives::{P128Pow5T3, Spec},
    pasta_curves::pallas,
};

/// Half the number of full rounds of P128Pow5T3.
const HALF_FULL_ROUNDS: usize = 4;
const PARTIAL_ROUNDS: usize = 56;

/// The round constants and the MDS matrix of P128Pow5T3.
///
/// The process computes them once, because `P128Pow5T3::constants` allocates
/// and copies the whole table at each call.
struct PoseidonConstants {
    rounds: [[pallas::Base; 3]; 2 * HALF_FULL_ROUNDS + PARTIAL_ROUNDS],
    mds: [[pallas::Base; 3]; 3],
}

static POSEIDON: LazyLock<PoseidonConstants> = LazyLock::new(|| {
    let (rounds, mds, _) = P128Pow5T3::constants();
    PoseidonConstants {
        rounds: core::array::from_fn(|round| rounds[round]),
        mds,
    }
});

/// The Pallas curve, with the field and Poseidon of the selected backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pallas;

impl VotingCurve for Pallas {
    type Base = pallas::Base;

    fn poseidon_permute(state: &mut [pallas::Base; 3]) {
        let PoseidonConstants { rounds, mds } = &*POSEIDON;
        let (first_full, rest) = rounds.split_at(HALF_FULL_ROUNDS);
        let (partial, last_full) = rest.split_at(PARTIAL_ROUNDS);

        for constants in first_full {
            full_round(state, constants, mds);
        }
        for constants in partial {
            partial_round(state, constants, mds);
        }
        for constants in last_full {
            full_round(state, constants, mds);
        }
    }

    fn vote_tree_empty_roots() -> &'static OnceLock<Vec<pallas::Base>> {
        static EMPTY_ROOTS: OnceLock<Vec<pallas::Base>> = OnceLock::new();
        &EMPTY_ROOTS
    }
}

#[inline(always)]
fn full_round(
    state: &mut [pallas::Base; 3],
    constants: &[pallas::Base; 3],
    mds: &[[pallas::Base; 3]; 3],
) {
    for (element, constant) in state.iter_mut().zip(constants) {
        *element = pow5(*element + constant);
    }
    apply_mds(state, mds);
}

#[inline(always)]
fn partial_round(
    state: &mut [pallas::Base; 3],
    constants: &[pallas::Base; 3],
    mds: &[[pallas::Base; 3]; 3],
) {
    for (element, constant) in state.iter_mut().zip(constants) {
        *element += constant;
    }
    state[0] = pow5(state[0]);
    apply_mds(state, mds);
}

/// Computes `x^5` with three multiplications.
#[inline(always)]
fn pow5(x: pallas::Base) -> pallas::Base {
    x.square().square() * x
}

#[inline(always)]
fn apply_mds(state: &mut [pallas::Base; 3], mds: &[[pallas::Base; 3]; 3]) {
    let [s0, s1, s2] = *state;
    *state = mds.map(|[m0, m1, m2]| m0 * s0 + m1 * s1 + m2 * s2);
}
