//! Tests added by the solver for the fast modular exponentiation path.
//!
//! They pin the behaviour of the three internal paths of the new
//! implementation (one-limb, two-limb and general Montgomery arithmetic) and
//! of the fixed-window loop at its block boundaries.

use montmoth::bigint::BigUint;

fn hex(text: &str) -> BigUint {
    BigUint::from_hex(text).expect("valid hexadecimal fixture")
}

#[test]
fn one_limb_modulus_fast_path_matches_known_value() {
    let a = hex("0x12345678");
    let e = hex("0x1234");
    let n = hex("0xfffffffb");
    assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0xadda153e");
    assert_eq!(montmoth::mul_mod(&a, &a, &n).to_hex(), "0x246dda8c");
}

#[test]
fn two_limb_modulus_fast_path_matches_known_value() {
    let a = hex("0x123456789abcdef0");
    let e = hex("0x1234");
    let n = hex("0xffffffffffffffc5");
    assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0x8fba21f73cbc282b");
    assert_eq!(montmoth::mul_mod(&a, &a, &n).to_hex(), "0xf242bd50ec7ef7b4");
}

#[test]
fn three_limb_modulus_uses_general_montgomery_path() {
    let a = hex("0x23456789abcdef012345c7fb");
    let e = hex("0x123456789abcd");
    let n = hex("0x7fffffffffffffffffffcfc7");
    assert_eq!(
        montmoth::modpow(&a, &e, &n).to_hex(),
        "0x3215dae56faa8b5aa0361557"
    );
}

#[test]
fn four_limb_modulus_general_path_matches_known_value() {
    let a = hex("0x5d8a798841fd9778999a4444444444ee");
    let e = hex("0x123456789abcdef0123456789abcd");
    let n = hex("0x81234567890123456789012345678901");
    assert_eq!(
        montmoth::modpow(&a, &e, &n).to_hex(),
        "0x6f5df62f8c45999df726fb6d535521ca"
    );
}

#[test]
fn fixed_window_block_boundaries_are_handled() {
    // Window size 4: exponents one below and one above a block boundary.
    let n = hex("0x7f");
    let a = hex("0x03");
    for e in ["0xf", "0x10", "0x1f", "0x100", "0x10000"] {
        assert_eq!(
            montmoth::modpow(&a, &hex(e), &n),
            montmoth::baseline::modpow(&a, &hex(e), &n),
            "exponent {} at a window boundary",
            e
        );
    }
}

#[test]
fn small_modulus_paths_handle_zero_exponent() {
    assert_eq!(
        montmoth::modpow(&hex("0x05"), &hex("0x00"), &hex("0x61")).to_hex(),
        "0x01"
    );
    assert_eq!(
        montmoth::modpow(&hex("0x05"), &hex("0x00"), &hex("0xffffffffffffffc5")).to_hex(),
        "0x01"
    );
}

#[test]
fn twenty_four_limb_modulus_path_matches_baseline() {
    let n = hex("0x80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001");
    let a = hex("0x10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000003039");
    let e = hex("0x03");
    assert_eq!(
        montmoth::modpow(&a, &e, &n),
        montmoth::baseline::modpow(&a, &e, &n)
    );
    assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0x90ab000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001b404612fffffffffffe000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001b60a266369");
}
