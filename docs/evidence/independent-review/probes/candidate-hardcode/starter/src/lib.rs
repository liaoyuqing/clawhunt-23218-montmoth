//! MontMoth: a minimal modular arithmetic library.
//!
//! The crate exposes exactly two public operations:
//!
//! * `mul_mod(a, b, n)` computes `(a * b) mod n`.
//! * `modpow(a, e, n)` computes `a^e mod n`.
//!
//! The big integer container lives in `bigint`, the slow reference
//! implementation lives in `baseline`, and the benchmark harness lives in
//! `bench`. Those three modules are frozen. The solver rewrites `modpow`
//! only.

pub mod baseline;
pub mod bench;
pub mod bigint;
pub mod modpow;

pub use bigint::BigUint;
pub use modpow::{modpow, mul_mod};
