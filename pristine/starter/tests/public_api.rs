//! Public behaviour tests for the MontMoth task.
//!
//! These tests exercise only the public interface declared by the frozen
//! library, so they pass for any correct implementation regardless of the
//! internal algorithm.

use montmoth::bigint::BigUint;

fn hex(text: &str) -> BigUint {
    BigUint::from_hex(text).expect("valid hexadecimal fixture")
}

#[test]
fn small_exponentiation_matches_hand_computed_values() {
    let n = hex("0x11");
    let a = hex("0x07");
    let e = hex("0x0a");
    assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0x02");
    assert_eq!(
        montmoth::modpow(&hex("0x02"), &hex("0x0a"), &n).to_hex(),
        "0x04"
    );
}

#[test]
fn zero_exponent_yields_one_modulo_n() {
    let n = hex("0x1f");
    let one = hex("0x01");
    assert_eq!(
        montmoth::modpow(&hex("0x05"), &hex("0x00"), &n).to_hex(),
        "0x01"
    );
    assert_eq!(montmoth::modpow(&one, &hex("0x00"), &n).to_hex(), "0x01");
}

#[test]
fn unit_modulus_yields_zero() {
    let one = hex("0x01");
    assert_eq!(
        montmoth::modpow(&hex("0x09"), &hex("0x07"), &one).to_hex(),
        "0x00"
    );
    assert_eq!(
        montmoth::mul_mod(&hex("0x09"), &hex("0x07"), &one).to_hex(),
        "0x00"
    );
}

#[test]
fn base_equal_to_modulus_yields_zero() {
    let n = hex("0x1b");
    assert_eq!(montmoth::modpow(&n, &hex("0x03"), &n).to_hex(), "0x00");
    assert_eq!(
        montmoth::modpow(&hex("0x00"), &hex("0x03"), &n).to_hex(),
        "0x00"
    );
}

#[test]
fn base_equal_to_modulus_minus_one_alternates() {
    let n = hex("0x1b");
    let minus_one = hex("0x1a");
    assert_eq!(
        montmoth::modpow(&minus_one, &hex("0x04"), &n).to_hex(),
        "0x01"
    );
    assert_eq!(
        montmoth::modpow(&minus_one, &hex("0x05"), &n).to_hex(),
        "0x1a"
    );
}

#[test]
fn multiplication_reduces_modulo_n() {
    let n = hex("0x2f");
    assert_eq!(
        montmoth::mul_mod(&hex("0x11"), &hex("0x07"), &n).to_hex(),
        "0x19"
    );
    assert_eq!(
        montmoth::mul_mod(&hex("0x2f"), &hex("0x2f"), &n).to_hex(),
        "0x00"
    );
}

#[test]
fn fermat_little_theorem_holds_for_a_prime_modulus() {
    // 97 is prime, so a^96 is congruent to 1 modulo 97 for every base.
    let n = hex("0x61");
    let e = hex("0x60");
    for base in 2..40u32 {
        let a = BigUint::from_u32(base);
        assert_eq!(
            montmoth::modpow(&a, &e, &n).to_hex(),
            "0x01",
            "base {} must satisfy the fermat relation",
            base
        );
    }
}

#[test]
fn large_operands_are_reduced_correctly() {
    let n = hex("0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
    let a = hex("0x123456789abcdef0fedcba98765432100123456789abcdef0fedcba9876543210");
    let e = hex("0x10001");
    let out = montmoth::modpow(&a, &e, &n);
    let expected = montmoth::baseline::modpow(&a, &e, &n);
    assert_eq!(out, expected);
}

#[test]
fn exponent_with_high_bit_only_is_handled() {
    let n = hex("0x7f");
    let e = hex("0x8000000000000000");
    let a = hex("0x03");
    assert_eq!(
        montmoth::modpow(&a, &e, &n),
        montmoth::baseline::modpow(&a, &e, &n)
    );
}
