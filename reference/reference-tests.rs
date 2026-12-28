//! Behaviour tests of the reference fast path.
//!
//! These tests pin the behaviour of the Montgomery implementation against
//! hand-computed values and against the frozen slow baseline. They are the
//! tests the reference solution ships with the task.

use montmoth::bigint::BigUint;

fn hex(text: &str) -> BigUint {
    BigUint::from_hex(text).expect("valid hexadecimal fixture")
}

#[test]
fn small_modulus_matches_hand_computed_values() {
    // 3^5 is 243, and 243 is 12 modulo 7.
    assert_eq!(
        montmoth::modpow(&hex("0x03"), &hex("0x05"), &hex("0x07")).to_hex(),
        "0x0c"
    );
    // 2^10 is 1024, and 1024 is 4 modulo 17.
    assert_eq!(
        montmoth::modpow(&hex("0x02"), &hex("0x0a"), &hex("0x11")).to_hex(),
        "0x04"
    );
    // 5^3 is 125, and 125 is 3 modulo 31.
    assert_eq!(
        montmoth::modpow(&hex("0x05"), &hex("0x03"), &hex("0x1f")).to_hex(),
        "0x03"
    );
}

#[test]
fn fermat_relation_holds_for_a_prime_modulus() {
    // 65537 is prime, so a^65536 is congruent to 1 modulo 65537.
    let modulus = hex("0x10001");
    let exponent = hex("0x10000");
    for base in 2..24u32 {
        let value = BigUint::from_u32(base);
        assert_eq!(
            montmoth::modpow(&value, &exponent, &modulus).to_hex(),
            "0x01",
            "base {} must satisfy the fermat relation",
            base
        );
    }
}

#[test]
fn one_limb_modulus_agrees_with_the_frozen_baseline() {
    let modulus = hex("0xffffffff");
    let base = hex("0x123456789abcdef0");
    let exponent = hex("0xdeadbeefcafebabe");
    assert_eq!(
        montmoth::modpow(&base, &exponent, &modulus),
        montmoth::baseline::modpow(&base, &exponent, &modulus)
    );
}

#[test]
fn multi_limb_modulus_agrees_with_the_frozen_baseline() {
    let modulus = hex("0xfffffffffffffffffffffffffffffffeffffffffffffffff");
    let base = hex("0x0123456789abcdef0123456789abcdef01234567");
    let exponent = hex("0x1000000000000001");
    assert_eq!(
        montmoth::modpow(&base, &exponent, &modulus),
        montmoth::baseline::modpow(&base, &exponent, &modulus)
    );
}

#[test]
fn multiplication_agrees_with_the_frozen_baseline() {
    let modulus = hex("0xffffffffffffffffffffffffffffffff");
    let left = hex("0xdeadbeefcafebabe0123456789abcdef");
    let right = hex("0x11112222333344445555666677778888");
    assert_eq!(
        montmoth::mul_mod(&left, &right, &modulus),
        montmoth::baseline::mul_mod(&left, &right, &modulus)
    );
}

#[test]
fn window_boundary_exponents_agree_with_the_frozen_baseline() {
    let modulus = hex("0xfffffffffffffffeffffffffffffffff");
    for exponent in [
        "0x1",
        "0xf",
        "0x10",
        "0x11",
        "0xff",
        "0x100",
        "0x101",
        "0x1000000000000000",
    ] {
        let value = hex(exponent);
        let base = hex("0x7fffffffffffffff");
        assert_eq!(
            montmoth::modpow(&base, &value, &modulus),
            montmoth::baseline::modpow(&base, &value, &modulus),
            "exponent {} must agree with the baseline",
            exponent
        );
    }
}
