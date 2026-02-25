use std::f64::consts::{FRAC_1_SQRT_2, PI};

pub const BLOCK: usize = 8;

pub fn dct2(block: &[[f64; BLOCK]; BLOCK]) -> [[f64; BLOCK]; BLOCK] {
    let mut out = [[0.0; BLOCK]; BLOCK];
    for u in 0..BLOCK {
        let cu = if u == 0 { FRAC_1_SQRT_2 } else { 1.0 };
        for v in 0..BLOCK {
            let cv = if v == 0 { FRAC_1_SQRT_2 } else { 1.0 };
            let mut sum = 0.0;
            for x in 0..BLOCK {
                let cx = ((2 * x + 1) as f64 * u as f64 * PI / 16.0).cos();
                for y in 0..BLOCK {
                    let cy = ((2 * y + 1) as f64 * v as f64 * PI / 16.0).cos();
                    sum += block[x][y] * cx * cy;
                }
            }
            out[u][v] = 0.25 * cu * cv * sum;
        }
    }
    out
}

pub fn idct2(block: &[[f64; BLOCK]; BLOCK]) -> [[f64; BLOCK]; BLOCK] {
    let mut out = [[0.0; BLOCK]; BLOCK];
    for x in 0..BLOCK {
        for y in 0..BLOCK {
            let mut sum = 0.0;
            for u in 0..BLOCK {
                let cu = if u == 0 { FRAC_1_SQRT_2 } else { 1.0 };
                let cx = ((2 * x + 1) as f64 * u as f64 * PI / 16.0).cos();
                for v in 0..BLOCK {
                    let cv = if v == 0 { FRAC_1_SQRT_2 } else { 1.0 };
                    let cy = ((2 * y + 1) as f64 * v as f64 * PI / 16.0).cos();
                    sum += cu * cv * block[u][v] * cx * cy;
                }
            }
            out[x][y] = 0.25 * sum;
        }
    }
    out
}
