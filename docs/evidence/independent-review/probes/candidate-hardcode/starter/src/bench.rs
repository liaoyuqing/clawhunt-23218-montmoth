//! Frozen benchmark harness shared by the candidate and baseline
//! command line entry points.

use crate::bigint::BigUint;
use std::hint::black_box;
use std::time::Instant;

/// Signature of the exponentiation entry point under measurement.
pub type ModPowFn = fn(&BigUint, &BigUint, &BigUint) -> BigUint;

/// Runs `iters` exponentiations and returns the elapsed nanoseconds.
pub fn measure(modpow: ModPowFn, n: &BigUint, a: &BigUint, e: &BigUint, iters: u32) -> u128 {
    let start = Instant::now();
    for _ in 0..iters {
        let out = modpow(black_box(a), black_box(e), black_box(n));
        black_box(&out);
    }
    start.elapsed().as_nanos()
}
