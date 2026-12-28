//! Alternative fast modular exponentiation: Barrett reduction with a right
//! to left binary exponentiation.
//!
//! This implementation shares no algorithmic step with the Montgomery
//! reference solution. It uses Barrett reduction instead of Montgomery
//! reduction and a right to left binary exponentiation instead of a most
//! significant chunked window exponentiation. It exists to prove that the
//! verifier grades behaviour through the public interface rather than one
//! particular internal method.
//!
//! The public contract is fixed by the frozen lib.rs:
//!
//! * pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint
//! * pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint

use crate::baseline;
use crate::bigint::BigUint;
use std::cmp::Ordering;

/// Maximum number of 64 bit limbs, that is 2048 bits.
const MAX_LIMBS: usize = 32;

/// Converts a big integer into little endian 64 bit limbs.
fn words_of(value: &BigUint) -> Vec<u64> {
    let src = value.limbs();
    let mut out: Vec<u64> = Vec::with_capacity(src.len().div_ceil(2));
    let mut index = 0;
    while index < src.len() {
        let low = src[index] as u64;
        let high = if index + 1 < src.len() {
            src[index + 1] as u64
        } else {
            0
        };
        out.push(low | (high << 32));
        index += 2;
    }
    out
}

/// Converts little endian 64 bit limbs back into a big integer.
fn to_biguint(words: &[u64]) -> BigUint {
    let mut limbs: Vec<u32> = Vec::with_capacity(words.len() * 2);
    for &word in words {
        limbs.push((word & 0xffff_ffff) as u32);
        limbs.push((word >> 32) as u32);
    }
    BigUint::from_limbs(limbs)
}

/// Compares two limb vectors by numeric value.
fn cmp_vec(left: &[u64], right: &[u64]) -> Ordering {
    let left_len = left
        .iter()
        .rposition(|&word| word != 0)
        .map_or(0, |i| i + 1);
    let right_len = right
        .iter()
        .rposition(|&word| word != 0)
        .map_or(0, |i| i + 1);
    if left_len != right_len {
        return left_len.cmp(&right_len);
    }
    for index in (0..left_len).rev() {
        match left[index].cmp(&right[index]) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// Subtracts right from left in place. The caller must ensure left is not
/// smaller than right.
fn sub_assign(left: &mut [u64], right: &[u64]) {
    let mut borrow = 0u64;
    for (index, slot) in left.iter_mut().enumerate() {
        let value = right.get(index).copied().unwrap_or(0);
        let (difference, first) = slot.overflowing_sub(value);
        let (difference, second) = difference.overflowing_sub(borrow);
        *slot = difference;
        borrow = (first as u64) | (second as u64);
    }
    debug_assert_eq!(borrow, 0);
}

/// Multiplies two limb vectors and returns the full product.
fn mul_wide(left: &[u64], right: &[u64]) -> Vec<u64> {
    let mut out = vec![0u64; left.len() + right.len()];
    for (i, &factor) in left.iter().enumerate() {
        if factor == 0 {
            continue;
        }
        let mut carry: u128 = 0;
        for (j, &value) in right.iter().enumerate() {
            let current = (out[i + j] as u128) + (factor as u128) * (value as u128) + carry;
            out[i + j] = current as u64;
            carry = current >> 64;
        }
        let mut index = i + right.len();
        while carry > 0 {
            let current = (out[index] as u128) + carry;
            out[index] = current as u64;
            carry = current >> 64;
            index += 1;
        }
    }
    out
}

/// A Barrett arithmetic context for one modulus.
struct Barrett {
    modulus: Vec<u64>,
    limbs: usize,
    /// The Barrett constant mu equal to the floor of two to the 128 times the
    /// limb count divided by the modulus.
    mu: Vec<u64>,
}

impl Barrett {
    /// Builds the context for the given modulus.
    fn new(modulus: &BigUint) -> Barrett {
        assert!(!modulus.is_zero(), "modulus must not be zero");
        assert!(
            modulus.bit_len() <= MAX_LIMBS * 64,
            "modulus must not exceed 2048 bits"
        );
        let words = words_of(modulus);
        let limbs = words.len();
        let mut wide = vec![0u32; 4 * limbs + 1];
        wide[4 * limbs] = 1;
        let numerator = BigUint::from_limbs(wide);
        let quotient = numerator.divmod(modulus).0;
        let mut mu = words_of(&quotient);
        mu.resize(limbs + 1, 0);
        Barrett {
            modulus: words,
            limbs,
            mu,
        }
    }

    /// Reduces a wide value modulo the modulus with Barrett reduction.
    fn reduce(&self, wide: &[u64]) -> Vec<u64> {
        let limbs = self.limbs;
        let mut value = vec![0u64; 2 * limbs];
        let count = wide.len().min(2 * limbs);
        value[..count].copy_from_slice(&wide[..count]);
        let product = mul_wide(&value, &self.mu);
        let quotient = &product[2 * limbs..];
        let quotient_times_modulus = mul_wide(quotient, &self.modulus);
        let mut remainder = vec![0u64; 2 * limbs + 1];
        remainder[..2 * limbs].copy_from_slice(&value);
        sub_assign(&mut remainder, &quotient_times_modulus);
        if cmp_vec(&remainder, &self.modulus) != Ordering::Less {
            sub_assign(&mut remainder, &self.modulus);
        }
        let mut out = remainder[..limbs].to_vec();
        while out.last() == Some(&0) {
            out.pop();
        }
        out
    }
}

/// Reduces an operand modulo the modulus.
fn reduce_operand(value: &BigUint, modulus: &BigUint) -> Vec<u64> {
    let remainder = value.divmod(modulus).1;
    words_of(&remainder)
}

/// Computes a times b modulo n.
pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    if n.cmp_big(&BigUint::from_u32(1)) == Ordering::Equal {
        return BigUint::zero();
    }
    let context = Barrett::new(n);
    let left = reduce_operand(a, n);
    let right = reduce_operand(b, n);
    let product = mul_wide(&left, &right);
    to_biguint(&context.reduce(&product))
}

/// Computes a raised to the power e modulo n.
pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    if n.cmp_big(&BigUint::from_u32(1)) == Ordering::Equal {
        return BigUint::zero();
    }
    if n.limbs().first().copied().unwrap_or(0) & 1 == 0 {
        return baseline::modpow(a, e, n);
    }
    let context = Barrett::new(n);
    let base = reduce_operand(a, n);
    let mut result: Vec<u64> = vec![1u64];
    let mut current = base;
    let bits = e.bit_len();
    for index in 0..bits {
        if e.bit(index) {
            let product = mul_wide(&result, &current);
            result = context.reduce(&product);
        }
        if index + 1 < bits {
            let product = mul_wide(&current, &current);
            current = context.reduce(&product);
        }
    }
    to_biguint(&result)
}
