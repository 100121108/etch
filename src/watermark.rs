use anyhow::{bail, Result};
use image::{Rgb, RgbImage};

use crate::codec::*;
use crate::dct::*;

/// Mid-frequency DCT coefficient positions — survive JPEG quantization
const MID_FREQ: [(usize, usize); 4] = [(1, 2), (2, 1), (3, 1), (1, 3)];

pub fn encode(
    img: &mut RgbImage,
    msg: &str,
    key: &str,
    strength: f64,
    redundancy: usize,
) -> Result<usize> {
    let (w, h) = img.dimensions();
    let (w, h) = (w as usize, h as usize);
    let bw = w / BLOCK;
    let bh = h / BLOCK;

    if bw == 0 || bh == 0 {
        bail!("image too small — need at least {BLOCK}x{BLOCK} pixels");
    }

    let raw_bits = msg_to_bits(msg);
    let total_bits = raw_bits.len() * redundancy;
    let capacity = bw * bh * MID_FREQ.len();

    if total_bits > capacity {
        bail!(
            "message too long — need {total_bits} slots but image only has {capacity} \
             (try a larger image or less redundancy)"
        );
    }

    // build luminance plane
    let mut y_plane = vec![vec![0.0f64; w]; h];
    for py in 0..h {
        for px in 0..w {
            let Rgb([r, g, b]) = *img.get_pixel(px as u32, py as u32);
            y_plane[py][px] = rgb_to_y(r, g, b);
        }
    }

    // shuffle blocks deterministically with key
    let mut blocks: Vec<(usize, usize)> = (0..bh)
        .flat_map(|by| (0..bw).map(move |bx| (bx, by)))
        .collect();
    Rng::new(hash_key(key)).shuffle(&mut blocks);

    let mut bit_idx = 0;
    for &(bx, by) in &blocks {
        if bit_idx >= total_bits {
            break;
        }

        let ox = bx * BLOCK;
        let oy = by * BLOCK;

        let mut blk = [[0.0; BLOCK]; BLOCK];
        for r in 0..BLOCK {
            for c in 0..BLOCK {
                blk[r][c] = y_plane[oy + r][ox + c];
            }
        }

        let mut dct = dct2(&blk);

        for &(u, v) in &MID_FREQ {
            if bit_idx >= total_bits {
                break;
            }
            dct[u][v] = qim_embed(dct[u][v], raw_bits[bit_idx / redundancy], strength);
            bit_idx += 1;
        }

        // apply luminance deltas back to RGB
        let recon = idct2(&dct);
        for r in 0..BLOCK {
            for c in 0..BLOCK {
                let delta = recon[r][c] - y_plane[oy + r][ox + c];
                let px = (ox + c) as u32;
                let py = (oy + r) as u32;
                let Rgb([ri, gi, bi]) = *img.get_pixel(px, py);
                let (ro, go, bo) = apply_y_delta(ri, gi, bi, delta);
                img.put_pixel(px, py, Rgb([ro, go, bo]));
            }
        }
    }

    Ok(raw_bits.len())
}

pub fn decode(
    img: &RgbImage,
    key: &str,
    strength: f64,
    redundancy: usize,
) -> Result<String> {
    let (w, h) = img.dimensions();
    let (w, h) = (w as usize, h as usize);
    let bw = w / BLOCK;
    let bh = h / BLOCK;

    if bw == 0 || bh == 0 {
        bail!("image too small");
    }

    // luminance plane
    let mut y_plane = vec![vec![0.0f64; w]; h];
    for py in 0..h {
        for px in 0..w {
            let Rgb([r, g, b]) = *img.get_pixel(px as u32, py as u32);
            y_plane[py][px] = rgb_to_y(r, g, b);
        }
    }

    let mut blocks: Vec<(usize, usize)> = (0..bh)
        .flat_map(|by| (0..bw).map(move |bx| (bx, by)))
        .collect();
    Rng::new(hash_key(key)).shuffle(&mut blocks);

    // extract raw bits from all blocks
    let mut raw_bits = Vec::with_capacity(bw * bh * MID_FREQ.len());
    for &(bx, by) in &blocks {
        let ox = bx * BLOCK;
        let oy = by * BLOCK;

        let mut blk = [[0.0; BLOCK]; BLOCK];
        for r in 0..BLOCK {
            for c in 0..BLOCK {
                blk[r][c] = y_plane[oy + r][ox + c];
            }
        }
        let dct = dct2(&blk);

        for &(u, v) in &MID_FREQ {
            raw_bits.push(qim_extract(dct[u][v], strength));
        }
    }

    // majority vote across redundancy copies
    let deduped_len = raw_bits.len() / redundancy;
    let mut bits = Vec::with_capacity(deduped_len);
    for i in 0..deduped_len {
        let ones: usize = (0..redundancy)
            .filter(|&r| {
                let idx = i * redundancy + r;
                idx < raw_bits.len() && raw_bits[idx]
            })
            .count();
        bits.push(ones > redundancy / 2);
    }

    bits_to_msg(&bits)
}
