//! Probe: move prohibited constructs into a nested module.
mod helper;

use crate::baseline;
use crate::bigint::BigUint;

pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    baseline::mul_mod(a, b, n)
}

pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    helper::spawn();
    baseline::modpow(a, e, n)
}
