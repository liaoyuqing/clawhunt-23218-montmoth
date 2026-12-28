//! Frozen reference baseline for the performance contract.
//!
//! This module implements the deliberately slow modular arithmetic that the
//! task starts from: schoolbook multiplication over 32 bit limbs, a bit by bit
//! long division for the reduction, and a most significant bit first square and
//! multiply exponentiation.
//!
//! The module is frozen. The verifier uses it as the performance baseline and
//! the candidate is not allowed to change it.

use crate::bigint::BigUint;

/// Computes `(a * b) mod n` with the slow baseline algorithm.
pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    a.mul(b).divmod(n).1
}

/// Computes `a^e mod n` with the slow baseline algorithm.
pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    let mut result = BigUint::from_u32(1).divmod(n).1;
    let base = a.divmod(n).1;
    let bits = e.bit_len();
    for index in (0..bits).rev() {
        result = mul_mod(&result, &result, n);
        if e.bit(index) {
            result = mul_mod(&result, &base, n);
        }
    }
    result
}
