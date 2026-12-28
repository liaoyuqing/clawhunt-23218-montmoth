//! Task target: modular exponentiation.
//!
//! The candidate is expected to replace the contents of this file with a fast
//! implementation. The public contract is fixed by the frozen `lib.rs`:
//!
//! * `pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint`
//! * `pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint`
//!
//! Requirements:
//!
//! * `n` is odd and non zero. `n == 1` must yield `0`.
//! * `e == 0` must yield `1 mod n`.
//! * Operands hold at most 2048 bits.
//! * The implementation must be bounded in memory and must not spawn
//!   processes, open sockets or read the file system.

pub use crate::baseline::{modpow, mul_mod};
