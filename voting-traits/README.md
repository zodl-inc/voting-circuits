# voting-traits

Traits that separate the shielded-voting crates from a cryptography backend.

`VotingCurve` names the field in which the voting trees hash, and the Poseidon
permutation over it. A library that is generic over `VotingCurve` depends on
this crate and on no cryptography backend.

A program chooses the backend once, by naming a type that implements the trait.
`voting-crypto-deps` has the type `Pallas` for this purpose when its `vct` or
`lrz-vct` feature is enabled:

```rust,ignore
type Curve = voting_crypto_deps::Pallas;
```
