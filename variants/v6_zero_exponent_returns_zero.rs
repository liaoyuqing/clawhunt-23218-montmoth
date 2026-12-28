//! Fast modular exponentiation: the MontMoth reference implementation.
//!
//! Method: Montgomery reduction with a coarsely integrated operand scanning
//! product over 64 bit limbs, combined with a fixed four bit window
//! exponentiation over a precomputed table of sixteen entries.
//!
//! The public contract is fixed by the frozen lib.rs:
//!
//! * pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint
//! * pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint
//!
//! The modulus must be odd and non zero. Operands hold at most 2048 bits.

use crate::baseline;
use crate::bigint::BigUint;
use std::cmp::Ordering;

/// Maximum number of 64 bit limbs, that is 2048 bits.
const MAX_LIMBS: usize = 32;

/// Number of exponent bits consumed per window.
const WINDOW_BITS: usize = 4;

/// Number of precomputed window table entries.
const WINDOW_SIZE: usize = 1 << WINDOW_BITS;

/// A fixed size array of 64 bit limbs.
type Limbs = [u64; MAX_LIMBS];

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

/// Compares two limb vectors of possibly different length.
fn cmp_words(left: &[u64], right: &[u64]) -> Ordering {
    let count = left.len().max(right.len());
    for index in (0..count).rev() {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        match a.cmp(&b) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// Computes the Montgomery constant minus the modulus inverse modulo two to
/// the sixty fourth.
fn compute_n0inv(low_word: u64) -> u64 {
    let mut inverse: u64 = 1;
    for _ in 0..6 {
        inverse = inverse.wrapping_mul(2u64.wrapping_sub(low_word.wrapping_mul(inverse)));
    }
    inverse.wrapping_neg()
}

/// A Montgomery arithmetic context for one odd modulus.
struct Montgomery {
    modulus: Limbs,
    len: usize,
    n0inv: u64,
    /// The radix R modulo n, where R is two to the sixty four times the limb
    /// count.
    radix: Limbs,
    /// The radix squared modulo n.
    radix_squared: Limbs,
}

impl Montgomery {
    /// Builds the context for the given odd modulus.
    fn new(modulus: &BigUint) -> Montgomery {
        assert!(!modulus.is_zero(), "modulus must not be zero");
        assert!(
            modulus.bit_len() <= MAX_LIMBS * 64,
            "modulus must not exceed 2048 bits"
        );
        let words = words_of(modulus);
        let len = words.len();
        let mut stored = [0u64; MAX_LIMBS];
        stored[..len].copy_from_slice(&words);
        let n0inv = compute_n0inv(stored[0]);
        let mut context = Montgomery {
            modulus: stored,
            len,
            n0inv,
            radix: [0u64; MAX_LIMBS],
            radix_squared: [0u64; MAX_LIMBS],
        };
        let mut buffer = [0u64; MAX_LIMBS + 1];
        buffer[0] = 1;
        for _ in 0..(64 * len) {
            context.double_mod(&mut buffer);
        }
        context.radix[..len].copy_from_slice(&buffer[..len]);
        let mut squared = buffer;
        for _ in 0..(64 * len) {
            context.double_mod(&mut squared);
        }
        context.radix_squared[..len].copy_from_slice(&squared[..len]);
        context
    }

    /// Doubles a value that is smaller than the modulus and reduces it.
    fn double_mod(&self, value: &mut [u64; MAX_LIMBS + 1]) {
        let mut carry = 0u64;
        for slot in value[..=self.len].iter_mut() {
            let next = *slot >> 63;
            *slot = (*slot << 1) | carry;
            carry = next;
        }
        debug_assert_eq!(carry, 0);
        let large = value[self.len] != 0
            || cmp_words(&value[..self.len], &self.modulus[..self.len]) != Ordering::Less;
        if large {
            let mut borrow = 0u64;
            for (slot, &modulus_word) in value[..self.len]
                .iter_mut()
                .zip(self.modulus[..self.len].iter())
            {
                let (difference, first) = slot.overflowing_sub(modulus_word);
                let (difference, second) = difference.overflowing_sub(borrow);
                *slot = difference;
                borrow = (first as u64) | (second as u64);
            }
            value[self.len] -= borrow;
            debug_assert_eq!(value[self.len], 0);
        }
    }

    /// Montgomery multiplication of two values that are smaller than the
    /// modulus, using coarsely integrated operand scanning.
    fn mul(&self, left: &Limbs, right: &Limbs) -> Limbs {
        let len = self.len;
        let mut t = [0u64; MAX_LIMBS + 2];
        for &right_word in right[..len].iter() {
            let mut carry: u128 = 0;
            {
                let (head, _) = t.split_at_mut(len);
                for (slot, &left_word) in head.iter_mut().zip(left[..len].iter()) {
                    let current =
                        (*slot as u128) + (left_word as u128) * (right_word as u128) + carry;
                    *slot = current as u64;
                    carry = current >> 64;
                }
            }
            let current = (t[len] as u128) + carry;
            t[len] = current as u64;
            t[len + 1] = (current >> 64) as u64;
            let factor = t[0].wrapping_mul(self.n0inv);
            let current = (t[0] as u128) + (factor as u128) * (self.modulus[0] as u128);
            let mut carry: u128 = current >> 64;
            for (index, &modulus_word) in self.modulus[1..len].iter().enumerate() {
                let current =
                    (t[index + 1] as u128) + (factor as u128) * (modulus_word as u128) + carry;
                t[index] = current as u64;
                carry = current >> 64;
            }
            let current = (t[len] as u128) + carry;
            t[len - 1] = current as u64;
            t[len] = t[len + 1] + (current >> 64) as u64;
            t[len + 1] = 0;
        }
        let mut out = [0u64; MAX_LIMBS];
        out[..len].copy_from_slice(&t[..len]);
        // The accumulator carries one extra word. The accumulated value is
        // below twice the modulus, so a single conditional subtraction is
        // enough and the result always fits into the limb count.
        let high = t[len];
        let below = cmp_words(&out[..len], &self.modulus[..len]) == Ordering::Less;
        if high != 0 || !below {
            let mut borrow = 0u64;
            for (slot, &modulus_word) in out[..len].iter_mut().zip(self.modulus[..len].iter()) {
                let (difference, first) = slot.overflowing_sub(modulus_word);
                let (difference, second) = difference.overflowing_sub(borrow);
                *slot = difference;
                borrow = (first as u64) | (second as u64);
            }
            debug_assert_eq!(high, borrow);
        }
        out
    }

    /// Reduces an operand modulo the modulus.
    fn reduce(&self, value: &BigUint, modulus: &BigUint) -> Limbs {
        let words = words_of(value);
        if words.len() <= self.len && cmp_words(&words, &self.modulus[..self.len]) == Ordering::Less
        {
            let mut out = [0u64; MAX_LIMBS];
            out[..words.len()].copy_from_slice(&words);
            return out;
        }
        let remainder = value.divmod(modulus).1;
        let reduced = words_of(&remainder);
        let mut out = [0u64; MAX_LIMBS];
        out[..reduced.len()].copy_from_slice(&reduced);
        out
    }
}

/// Reports whether the modulus is odd.
fn is_odd(modulus: &BigUint) -> bool {
    modulus.limbs().first().copied().unwrap_or(0) & 1 == 1
}

/// Computes a times b modulo n.
pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    if n.cmp_big(&BigUint::from_u32(1)) == Ordering::Equal {
        return BigUint::zero();
    }
    if !is_odd(n) {
        return baseline::mul_mod(a, b, n);
    }
    let context = Montgomery::new(n);
    let left = context.reduce(a, n);
    let right = context.reduce(b, n);
    let scaled = context.mul(&left, &right);
    let plain = context.mul(&scaled, &context.radix_squared);
    to_biguint(&plain[..context.len])
}

/// Computes a raised to the power e modulo n.
pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    if n.cmp_big(&BigUint::from_u32(1)) == Ordering::Equal {
        return BigUint::zero();
    }
    if !is_odd(n) {
        return baseline::modpow(a, e, n);
    }
    let context = Montgomery::new(n);
    let base = context.reduce(a, n);
    let scaled = context.mul(&base, &context.radix_squared);
    let mut table = [[0u64; MAX_LIMBS]; WINDOW_SIZE];
    table[0] = context.radix;
    table[1] = scaled;
    for index in 2..WINDOW_SIZE {
        table[index] = context.mul(&table[index - 1], &scaled);
    }
    let mut accumulator = context.radix;
    let bits = e.bit_len();
    if bits == 0 {
        return BigUint::zero();
    }
    let chunks = bits.div_ceil(WINDOW_BITS);
    for chunk in (0..chunks).rev() {
        for _ in 0..WINDOW_BITS {
            accumulator = context.mul(&accumulator, &accumulator);
        }
        let mut digit = 0usize;
        for offset in 0..WINDOW_BITS {
            if e.bit(chunk * WINDOW_BITS + offset) {
                digit |= 1 << offset;
            }
        }
        accumulator = context.mul(&accumulator, &table[digit]);
    }
    let mut one = [0u64; MAX_LIMBS];
    one[0] = 1;
    let plain = context.mul(&accumulator, &one);
    to_biguint(&plain[..context.len])
}
