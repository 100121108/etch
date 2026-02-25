use anyhow::{bail, Context, Result};

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn shuffle<T>(&mut self, s: &mut [T]) {
        for i in (1..s.len()).rev() {
            let j = (self.next() as usize) % (i + 1);
            s.swap(i, j);
        }
    }
}

pub fn hash_key(key: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325; // FNV-1a
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn qim_embed(coeff: f64, bit: bool, step: f64) -> f64 {
    let half = step / 2.0;
    let offset = if bit { half } else { 0.0 };
    ((coeff - offset) / step).round() * step + offset
}

pub fn qim_extract(coeff: f64, step: f64) -> bool {
    let half = step / 2.0;
    let d0 = ((coeff / step).round() * step - coeff).abs();
    let d1 = (((coeff - half) / step).round() * step + half - coeff).abs();
    d1 < d0
}

pub fn msg_to_bits(msg: &str) -> Vec<bool> {
    let bytes = msg.as_bytes();
    let len = bytes.len() as u32;
    let mut bits = Vec::with_capacity(32 + bytes.len() * 8);
    for i in 0..32 {
        bits.push((len >> (31 - i)) & 1 == 1);
    }
    for &b in bytes {
        for i in 0..8 {
            bits.push((b >> (7 - i)) & 1 == 1);
        }
    }
    bits
}

pub fn bits_to_msg(bits: &[bool]) -> Result<String> {
    if bits.len() < 32 {
        bail!("not enough data to read message length");
    }

    let mut len = 0u32;
    for i in 0..32 {
        if bits[i] {
            len |= 1 << (31 - i);
        }
    }

    if len > 1_000_000 {
        bail!("decoded length {len} is unreasonable — wrong key or no watermark present");
    }

    let needed = 32 + (len as usize) * 8;
    if bits.len() < needed {
        bail!(
            "message claims {len} bytes but only {} bits available",
            bits.len() - 32
        );
    }

    let mut bytes = Vec::with_capacity(len as usize);
    for i in 0..len as usize {
        let mut byte = 0u8;
        for j in 0..8 {
            if bits[32 + i * 8 + j] {
                byte |= 1 << (7 - j);
            }
        }
        bytes.push(byte);
    }

    String::from_utf8(bytes).context("watermark is not valid UTF-8")
}

pub fn rgb_to_y(r: u8, g: u8, b: u8) -> f64 {
    0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64
}

pub fn apply_y_delta(r: u8, g: u8, b: u8, delta: f64) -> (u8, u8, u8) {
    (
        (r as f64 + delta).round().clamp(0.0, 255.0) as u8,
        (g as f64 + delta).round().clamp(0.0, 255.0) as u8,
        (b as f64 + delta).round().clamp(0.0, 255.0) as u8,
    )
}
