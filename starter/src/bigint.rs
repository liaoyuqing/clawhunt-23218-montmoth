//! Minimal arbitrary precision unsigned integer.
//!
//! This module is frozen: the task contract forbids changing it. Limbs are
//! little endian 32 bit words and the canonical form never keeps a trailing
//! zero limb, so zero is represented by an empty limb vector.

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    /// The value zero.
    pub fn zero() -> Self {
        BigUint { limbs: Vec::new() }
    }

    /// Builds a value from a single 32 bit word.
    pub fn from_u32(value: u32) -> Self {
        if value == 0 {
            Self::zero()
        } else {
            BigUint { limbs: vec![value] }
        }
    }

    /// Builds a value from little endian 32 bit limbs, dropping trailing zeros.
    pub fn from_limbs(mut limbs: Vec<u32>) -> Self {
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        BigUint { limbs }
    }

    /// Little endian 32 bit limbs of the canonical form.
    pub fn limbs(&self) -> &[u32] {
        &self.limbs
    }

    /// Reports whether the value is zero.
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    /// Number of significant bits.
    pub fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }

    /// Reads a single bit, counting from the least significant one.
    pub fn bit(&self, index: usize) -> bool {
        let word = index / 32;
        if word >= self.limbs.len() {
            return false;
        }
        ((self.limbs[word] >> (index % 32)) & 1) == 1
    }

    /// Decodes a big endian byte string.
    pub fn from_bytes_be(bytes: &[u8]) -> Self {
        let mut limbs: Vec<u32> = Vec::with_capacity(bytes.len() / 4 + 1);
        let mut end = bytes.len();
        while end > 0 {
            let start = end.saturating_sub(4);
            let mut chunk = [0u8; 4];
            chunk[4 - (end - start)..].copy_from_slice(&bytes[start..end]);
            limbs.push(u32::from_be_bytes(chunk));
            end = start;
        }
        Self::from_limbs(limbs)
    }

    /// Encodes the value as a big endian byte string without leading zeros.
    pub fn to_bytes_be(&self) -> Vec<u8> {
        if self.limbs.is_empty() {
            return vec![0u8];
        }
        let mut out: Vec<u8> = Vec::with_capacity(self.limbs.len() * 4);
        for (index, &word) in self.limbs.iter().enumerate().rev() {
            let bytes = word.to_be_bytes();
            if index == self.limbs.len() - 1 {
                let skip = word.leading_zeros() as usize / 8;
                out.extend_from_slice(&bytes[skip..]);
            } else {
                out.extend_from_slice(&bytes);
            }
        }
        out
    }

    /// Decodes a hexadecimal string, with or without a leading 0x marker.
    pub fn from_hex(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        let body = trimmed
            .strip_prefix("0x")
            .or_else(|| trimmed.strip_prefix("0X"))
            .unwrap_or(trimmed);
        if body.is_empty() {
            return Ok(Self::zero());
        }
        if !body.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("not a hexadecimal number: {}", text));
        }
        let padded = if body.len() % 2 == 1 {
            format!("0{}", body)
        } else {
            body.to_string()
        };
        let raw = padded.as_bytes();
        let mut bytes: Vec<u8> = Vec::with_capacity(raw.len() / 2);
        let mut index = 0;
        while index < raw.len() {
            let high = (raw[index] as char).to_digit(16).ok_or("bad hex digit")? as u8;
            let low = (raw[index + 1] as char)
                .to_digit(16)
                .ok_or("bad hex digit")? as u8;
            bytes.push((high << 4) | low);
            index += 2;
        }
        Ok(Self::from_bytes_be(&bytes))
    }

    /// Renders the value as a 0x prefixed lowercase hexadecimal string.
    pub fn to_hex(&self) -> String {
        let bytes = self.to_bytes_be();
        let mut text = String::with_capacity(2 + bytes.len() * 2);
        text.push_str("0x");
        for byte in bytes {
            text.push_str(&format!("{:02x}", byte));
        }
        text
    }

    /// Adds two values.
    pub fn add(&self, other: &BigUint) -> BigUint {
        let count = self.limbs.len().max(other.limbs.len());
        let mut out: Vec<u32> = Vec::with_capacity(count + 1);
        let mut carry = 0u64;
        for index in 0..count {
            let left = *self.limbs.get(index).unwrap_or(&0) as u64;
            let right = *other.limbs.get(index).unwrap_or(&0) as u64;
            let sum = left + right + carry;
            out.push((sum & 0xffff_ffff) as u32);
            carry = sum >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        BigUint::from_limbs(out)
    }

    /// Subtracts other from self. The caller must ensure self is not smaller.
    pub fn sub(&self, other: &BigUint) -> BigUint {
        assert!(
            self.cmp_big(other) != Ordering::Less,
            "subtraction would produce a negative value"
        );
        let mut out: Vec<u32> = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for index in 0..self.limbs.len() {
            let left = self.limbs[index] as i64;
            let right = *other.limbs.get(index).unwrap_or(&0) as i64;
            let mut difference = left - right - borrow;
            if difference < 0 {
                difference += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(difference as u32);
        }
        BigUint::from_limbs(out)
    }

    /// Multiplies two values with schoolbook long multiplication.
    pub fn mul(&self, other: &BigUint) -> BigUint {
        let mut out: Vec<u32> = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &left) in self.limbs.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &right) in other.limbs.iter().enumerate() {
                let current = out[i + j] as u128 + (left as u128) * (right as u128) + carry;
                out[i + j] = (current & 0xffff_ffff) as u32;
                carry = current >> 32;
            }
            let mut index = i + other.limbs.len();
            while carry > 0 {
                let current = out[index] as u128 + carry;
                out[index] = (current & 0xffff_ffff) as u32;
                carry = current >> 32;
                index += 1;
            }
        }
        BigUint::from_limbs(out)
    }

    /// Compares two values.
    pub fn cmp_big(&self, other: &BigUint) -> Ordering {
        if self.limbs.len() != other.limbs.len() {
            return self.limbs.len().cmp(&other.limbs.len());
        }
        for index in (0..self.limbs.len()).rev() {
            match self.limbs[index].cmp(&other.limbs[index]) {
                Ordering::Equal => {}
                other_order => return other_order,
            }
        }
        Ordering::Equal
    }

    /// Divides by shift and subtract, returning quotient and remainder.
    pub fn divmod(&self, divisor: &BigUint) -> (BigUint, BigUint) {
        assert!(!divisor.is_zero(), "division by zero");
        if self.cmp_big(divisor) == Ordering::Less {
            return (BigUint::zero(), self.clone());
        }
        let bits = self.bit_len();
        let mut remainder = BigUint::zero();
        let mut quotient: Vec<u32> = vec![0u32; (bits + 31) / 32];
        let one = BigUint::from_u32(1);
        for index in (0..bits).rev() {
            remainder = remainder.shl1();
            if self.bit(index) {
                remainder = remainder.add(&one);
            }
            if remainder.cmp_big(divisor) != Ordering::Less {
                remainder = remainder.sub(divisor);
                quotient[index / 32] |= 1 << (index % 32);
            }
        }
        (BigUint::from_limbs(quotient), remainder)
    }

    /// Shifts the value left by one bit.
    pub fn shl1(&self) -> BigUint {
        let mut out: Vec<u32> = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry = 0u32;
        for &word in &self.limbs {
            out.push((word << 1) | carry);
            carry = word >> 31;
        }
        if carry > 0 {
            out.push(carry);
        }
        BigUint::from_limbs(out)
    }
}
