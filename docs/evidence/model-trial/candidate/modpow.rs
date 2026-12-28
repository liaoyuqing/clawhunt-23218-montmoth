//! Fast modular exponentiation for the MontMoth task.
//!
//! The implementation is a from-scratch Montgomery arithmetic layer on top of
//! the public `BigUint` limb storage.  The contract guarantees an odd, non
//! zero modulus, so Montgomery multiplication with R = 2^(word_bits * L)
//! needs no division during the exponentiation loop.
//!
//! Three paths are used:
//!
//! * modulus fits in one `u32` limb: 32 bit Montgomery arithmetic in `u64`;
//! * modulus fits in two `u32` limbs: 64 bit Montgomery arithmetic in `u128`;
//! * larger moduli: CIOS Montgomery multiplication over `u64` limbs.
//!
//! All three paths use a fixed-window (4 bit) exponentiation loop.

use crate::bigint::BigUint;
use std::cmp::Ordering;

// ---------------------------------------------------------------------------
// Scalar Montgomery multiplication
// ---------------------------------------------------------------------------

/// Montgomery constant `-n^{-1} mod 2^32` for an odd `n`.
#[inline]
fn mont_inv32(n: u32) -> u32 {
    let mut inv: u32 = 1;
    for _ in 0..5 {
        inv = inv.wrapping_mul(2u32.wrapping_sub(n.wrapping_mul(inv)));
    }
    inv.wrapping_neg()
}

/// Montgomery constant `-n^{-1} mod 2^64` for an odd `n`.
#[inline]
fn mont_inv64(n: u64) -> u64 {
    let mut inv: u64 = 1;
    for _ in 0..6 {
        inv = inv.wrapping_mul(2u64.wrapping_sub(n.wrapping_mul(inv)));
    }
    inv.wrapping_neg()
}

/// `a * b * R^{-1} mod n` for `R = 2^32`, with `a, b < n`.
#[inline]
fn mont_mul32(a: u32, b: u32, n: u32, ninv: u32) -> u32 {
    let t = a as u64 * b as u64;
    let m = (t as u32).wrapping_mul(ninv) as u128;
    let s = (t as u128 + m * n as u128) >> 32;
    if s >= n as u128 {
        (s - n as u128) as u32
    } else {
        s as u32
    }
}

/// `a * b * R^{-1} mod n` for `R = 2^64`, with `a, b < n`.
#[inline]
fn mont_mul64(a: u64, b: u64, n: u64, ninv: u64) -> u64 {
    let t = a as u128 * b as u128;
    let m = (t as u64).wrapping_mul(ninv) as u128;
    let p = m * n as u128;
    let (sum, carry) = t.overflowing_add(p);
    let mut s = (sum >> 64) | ((carry as u128) << 64);
    if s >= n as u128 {
        s -= n as u128;
    }
    s as u64
}

// ---------------------------------------------------------------------------
// Small scalar paths
// ---------------------------------------------------------------------------

/// Reduces a `BigUint` limb slice modulo a `u128` modulus.
#[inline]
fn reduce_limbs_u128(limbs: &[u32], m: u128) -> u128 {
    let mut r: u128 = 0;
    for &limb in limbs.iter().rev() {
        r = ((r << 32) | limb as u128) % m;
    }
    r
}

/// Modular exponentiation for a one-limb modulus (fits in 32 bits).
fn modpow_small32(a: &BigUint, e: &BigUint, n: u32) -> BigUint {
    let ninv = mont_inv32(n);
    let r2 = ((1u128 << 64) % n as u128) as u32;
    let a_rem = reduce_limbs_u128(a.limbs(), n as u128) as u32;
    let base = mont_mul32(a_rem, r2, n, ninv);
    let one_bar = mont_mul32(1, r2, n, ninv);

    const W: usize = 4;
    let mut table = [0u32; 1 << W];
    table[0] = one_bar;
    for i in 1..(1 << W) {
        table[i] = mont_mul32(table[i - 1], base, n, ninv);
    }

    let bits = e.bit_len();
    let blocks = bits.div_ceil(W);
    let mut result = one_bar;
    for b in (0..blocks).rev() {
        for _ in 0..W {
            result = mont_mul32(result, result, n, ninv);
        }
        let mut value = 0usize;
        for k in 0..W {
            if e.bit(b * W + k) {
                value |= 1 << k;
            }
        }
        if value != 0 {
            result = mont_mul32(result, table[value], n, ninv);
        }
    }
    BigUint::from_u32(mont_mul32(result, 1, n, ninv))
}

/// Modular exponentiation for a two-limb modulus (fits in 64 bits).
fn modpow_small64(a: &BigUint, e: &BigUint, n: u64) -> BigUint {
    let ninv = mont_inv64(n);
    let r = (1u128 << 64) % n as u128;
    let r2 = (r * r % n as u128) as u64;
    let a_rem = reduce_limbs_u128(a.limbs(), n as u128) as u64;
    let base = mont_mul64(a_rem, r2, n, ninv);
    let one_bar = mont_mul64(1, r2, n, ninv);

    const W: usize = 4;
    let mut table = [0u64; 1 << W];
    table[0] = one_bar;
    for i in 1..(1 << W) {
        table[i] = mont_mul64(table[i - 1], base, n, ninv);
    }

    let bits = e.bit_len();
    let blocks = bits.div_ceil(W);
    let mut result = one_bar;
    for b in (0..blocks).rev() {
        for _ in 0..W {
            result = mont_mul64(result, result, n, ninv);
        }
        let mut value = 0usize;
        for k in 0..W {
            if e.bit(b * W + k) {
                value |= 1 << k;
            }
        }
        if value != 0 {
            result = mont_mul64(result, table[value], n, ninv);
        }
    }
    from_u64(mont_mul64(result, 1, n, ninv))
}

// ---------------------------------------------------------------------------
// u64 limb helpers for the general Montgomery path
// ---------------------------------------------------------------------------

#[inline]
fn from_u64(value: u64) -> BigUint {
    BigUint::from_limbs(vec![value as u32, (value >> 32) as u32])
}

#[inline]
fn to_u64_limbs(x: &BigUint) -> Vec<u64> {
    let src = x.limbs();
    let mut out = Vec::with_capacity(src.len().div_ceil(2));
    let mut i = 0;
    while i < src.len() {
        let lo = src[i] as u64;
        let hi = if i + 1 < src.len() {
            src[i + 1] as u64
        } else {
            0
        };
        out.push(lo | (hi << 32));
        i += 2;
    }
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

#[inline]
fn from_u64_limbs(v: &[u64]) -> BigUint {
    let mut out = Vec::with_capacity(v.len() * 2);
    for &w in v {
        out.push(w as u32);
        out.push((w >> 32) as u32);
    }
    BigUint::from_limbs(out)
}

#[inline]
fn cmp_u64(a: &[u64], b: &[u64]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Subtracts `b` from `a` in place.  Returns the final borrow.
#[inline]
fn sub_u64(a: &mut [u64], b: &[u64]) -> u64 {
    let mut borrow: u64 = 0;
    for i in 0..a.len() {
        let bi = if i < b.len() { b[i] as u128 } else { 0 } + borrow as u128;
        let ai = a[i] as u128;
        if ai >= bi {
            a[i] = (ai - bi) as u64;
            borrow = 0;
        } else {
            a[i] = (ai + (1u128 << 64) - bi) as u64;
            borrow = 1;
        }
    }
    borrow
}

/// Doubles `x` modulo `n` in place (`x` and `n` have the same length, `x < n`).
#[inline]
fn double_mod(x: &mut [u64], n: &[u64]) {
    let mut carry = 0u64;
    for word in x.iter_mut() {
        let next = *word >> 63;
        *word = (*word << 1) | carry;
        carry = next;
    }
    if carry != 0 || cmp_u64(x, n) != Ordering::Less {
        sub_u64(x, n);
    }
}

/// Computes R^2 mod n by repeated doubling, where R = 2^(64 * n.len()).
fn compute_r2(n: &[u64]) -> Vec<u64> {
    let l = n.len();
    let mut x = vec![0u64; l];
    x[0] = 1;
    for _ in 0..(128usize * l) {
        double_mod(&mut x, n);
    }
    x
}

/// Reduces an arbitrary `u64` limb value modulo `n` with the same limb width.
fn rem_u64(a: &[u64], n: &[u64]) -> Vec<u64> {
    let l = n.len();
    let mut r = vec![0u64; l];
    let bits = if a.is_empty() {
        0
    } else {
        (a.len() - 1) * 64 + (64 - a[a.len() - 1].leading_zeros() as usize)
    };
    for i in (0..bits).rev() {
        let bit = (a[i / 64] >> (i % 64)) & 1;
        let mut carry = bit;
        for word in r.iter_mut() {
            let next = *word >> 63;
            *word = (*word << 1) | carry;
            carry = next;
        }
        if carry != 0 || cmp_u64(&r, n) != Ordering::Less {
            sub_u64(&mut r, n);
        }
    }
    r
}

/// CIOS Montgomery multiplication: returns a * b * R^{-1} mod n.
fn mont_mul(a: &[u64], b: &[u64], n: &[u64], ninv: u64) -> Vec<u64> {
    let l = n.len();
    let mut t = vec![0u64; l + 2];
    for &bword in b.iter().take(l) {
        let bi = bword as u128;
        let mut carry: u128 = 0;
        for j in 0..l {
            let s = t[j] as u128 + a[j] as u128 * bi + carry;
            t[j] = s as u64;
            carry = s >> 64;
        }
        let s = t[l] as u128 + carry;
        t[l] = s as u64;
        t[l + 1] = (s >> 64) as u64;

        let m = t[0].wrapping_mul(ninv);
        let mut carry: u128 = 0;
        for j in 0..l {
            let s = t[j] as u128 + m as u128 * n[j] as u128 + carry;
            if j > 0 {
                t[j - 1] = s as u64;
            }
            carry = s >> 64;
        }
        let s = t[l] as u128 + carry;
        t[l - 1] = s as u64;
        let hi = (s >> 64) as u64;
        t[l] = t[l + 1] + hi;
        t[l + 1] = 0;
    }
    if t[l] != 0 || cmp_u64(&t[..l], n) != Ordering::Less {
        let mut borrow: u128 = 0;
        for i in 0..l {
            let ai = t[i] as u128;
            let bi = n[i] as u128 + borrow;
            if ai >= bi {
                t[i] = (ai - bi) as u64;
                borrow = 0;
            } else {
                t[i] = (ai + (1u128 << 64) - bi) as u64;
                borrow = 1;
            }
        }
        t[l] = t[l].wrapping_sub(borrow as u64);
    }
    t.truncate(l);
    t
}

/// General modpow via Montgomery multiplication over u64 limbs.
fn modpow_mont(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    let nl = to_u64_limbs(n);
    let l = nl.len();
    let ninv = mont_inv64(nl[0]);
    let r2 = compute_r2(&nl);

    let a_rem = {
        let al = to_u64_limbs(a);
        if al.len() < l || (al.len() == l && cmp_u64(&al, &nl) == Ordering::Less) {
            let mut v = al;
            v.resize(l, 0);
            v
        } else {
            rem_u64(&al, &nl)
        }
    };
    let abar = mont_mul(&a_rem, &r2, &nl, ninv);

    let mut one = vec![0u64; l];
    one[0] = 1;
    let one_bar = mont_mul(&one, &r2, &nl, ninv);

    // Fixed-window exponentiation, window size 4.
    const W: usize = 4;
    let mut table: Vec<Vec<u64>> = Vec::with_capacity(1 << W);
    table.push(one_bar.clone());
    for i in 1..(1usize << W) {
        let prev = &table[i - 1];
        table.push(mont_mul(prev, &abar, &nl, ninv));
    }

    let bits = e.bit_len();
    let blocks = bits.div_ceil(W);
    let mut result = one_bar.clone();
    for b in (0..blocks).rev() {
        for _ in 0..W {
            result = mont_mul(&result, &result, &nl, ninv);
        }
        let mut value = 0usize;
        for k in 0..W {
            if e.bit(b * W + k) {
                value |= 1 << k;
            }
        }
        if value != 0 {
            result = mont_mul(&result, &table[value], &nl, ninv);
        }
    }

    let out = mont_mul(&result, &one, &nl, ninv);
    from_u64_limbs(&out)
}

// ---------------------------------------------------------------------------
// Public interface
// ---------------------------------------------------------------------------

/// Computes `a * b mod n`.
pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    let nl = n.limbs();
    if nl.len() == 1 {
        if nl[0] == 1 {
            return BigUint::zero();
        }
        let m = nl[0] as u64;
        let x = reduce_limbs_u128(a.limbs(), m as u128) as u64;
        let y = reduce_limbs_u128(b.limbs(), m as u128) as u64;
        return BigUint::from_u32(((x * y) % m) as u32);
    }
    if nl.len() == 2 {
        let m = nl[0] as u128 | (nl[1] as u128) << 32;
        let x = reduce_limbs_u128(a.limbs(), m);
        let y = reduce_limbs_u128(b.limbs(), m);
        return from_u64((x * y % m) as u64);
    }
    let nl64 = to_u64_limbs(n);
    let l = nl64.len();
    let ninv = mont_inv64(nl64[0]);
    let r2 = compute_r2(&nl64);
    let mut x = rem_u64(&to_u64_limbs(a), &nl64);
    x.resize(l, 0);
    let mut y = rem_u64(&to_u64_limbs(b), &nl64);
    y.resize(l, 0);
    let xbar = mont_mul(&x, &r2, &nl64, ninv);
    let ybar = mont_mul(&y, &r2, &nl64, ninv);
    let zbar = mont_mul(&xbar, &ybar, &nl64, ninv);
    let mut one = vec![0u64; l];
    one[0] = 1;
    from_u64_limbs(&mont_mul(&zbar, &one, &nl64, ninv))
}

/// Computes `a^e mod n`.
pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {
    assert!(!n.is_zero(), "modulus must not be zero");
    let nl = n.limbs();
    if nl.len() == 1 && nl[0] == 1 {
        return BigUint::zero();
    }
    if e.is_zero() {
        return BigUint::from_u32(1);
    }
    if nl.len() == 1 {
        return modpow_small32(a, e, nl[0]);
    }
    if nl.len() == 2 {
        let m = nl[0] as u128 | (nl[1] as u128) << 32;
        return modpow_small64(a, e, m as u64);
    }
    modpow_mont(a, e, n)
}
