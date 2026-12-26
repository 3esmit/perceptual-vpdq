//! Single-orientation VPDQ as in ThreatExchange 6f96957.
//! Adapted from perceptual-pdq 568c489 (AGPL-3.0-or-later). Its public
//! dihedral API uses different luminance and filtering rules.
use crate::Rgb;
use perceptual_core::pixels::pack_hex;
use std::{array, f64::consts::PI, sync::LazyLock};

pub(super) fn original(image: &Rgb<'_>) -> Option<String> {
    let samples = downsample(image);
    if quality(&samples) < 50 {
        return None;
    }
    let coeffs = dct(&samples);
    let mut sorted = coeffs;
    let median = *sorted
        .as_flattened_mut()
        .select_nth_unstable_by(127, f32::total_cmp)
        .1;
    Some(pack_hex(
        coeffs.as_flattened().iter().rev().map(|&v| v > median),
    ))
}

// Sliding box with clipped edges. A row uses one running sum, while a
// vertical pass updates all column sums together in contiguous memory.
// Add before subtracting even for a one-pixel window to preserve f32 rounding.
#[inline]
fn box_filter(src: &[f32], dst: &mut [f32], sums: &mut [f32]) {
    sums.fill(0.0);
    let stride = sums.len();
    let len = src.len() / stride;
    let window = len.div_ceil(128);
    let half = window / 2;
    for right in 0..len + half {
        if right < len {
            let row = &src[right * stride..][..stride];
            for (sum, value) in sums.iter_mut().zip(row) {
                *sum += value;
            }
        }
        if right >= window {
            let row = &src[(right - window) * stride..][..stride];
            for (sum, value) in sums.iter_mut().zip(row) {
                *sum -= value;
            }
        }
        if right >= half {
            let size = (right + 1).min(len) - (right + 1).saturating_sub(window);
            let row = &mut dst[(right - half) * stride..][..stride];
            for (out, sum) in row.iter_mut().zip(sums.iter()) {
                *out = *sum / size as f32;
            }
        }
    }
}

fn downsample(image: &Rgb<'_>) -> [[f32; 64]; 64] {
    let (w, h) = (image.width, image.height);
    // Unlike the Python binding, use f32 for every operation.
    let mut luma: Vec<f32> = image
        .pixels
        .chunks_exact(3)
        .map(|p| 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32)
        .collect();
    // The original-orientation API bypasses both box-filter passes
    // on frames already at the target size, unlike dihedral PDQ.
    if (w, h) == (64, 64) {
        return array::from_fn(|y| array::from_fn(|x| luma[y * 64 + x]));
    }
    let mut tmp = vec![0.0; w * h];
    let mut sums = vec![0.0; w];
    for _ in 0..2 {
        for (src, dst) in luma.chunks_exact(w).zip(tmp.chunks_exact_mut(w)) {
            box_filter(src, dst, &mut [0.0]);
        }
        box_filter(&tmp, &mut luma, &mut sums);
    }
    // Select the centers of the 64x64 cells, also when upsampling.
    array::from_fn(|y| {
        let row = (2 * y + 1) * h / 128 * w;
        array::from_fn(|x| luma[row + (2 * x + 1) * w / 128])
    })
}

fn quality(samples: &[[f32; 64]; 64]) -> i32 {
    let gradient = |a: f32, b: f32| ((a - b).abs() * 100.0 / 255.0) as i32;
    let mut total = 0;
    for row in samples {
        for pair in row.windows(2) {
            total += gradient(pair[0], pair[1]);
        }
    }
    for rows in samples.windows(2) {
        for x in 0..64 {
            total += gradient(rows[0][x], rows[1][x]);
        }
    }
    (total / 90).min(100)
}

// Only frequencies 1 through 16 in each direction contribute to PDQ.
static BASIS: LazyLock<[[f32; 64]; 16]> = LazyLock::new(|| {
    let scale = (2.0_f32 / 64.0).sqrt() as f64;
    array::from_fn(|i| {
        array::from_fn(|j| {
            let angle = PI / 128.0 * (i + 1) as f64 * (2 * j + 1) as f64;
            (scale * angle.cos()) as f32
        })
    })
});

fn dct(samples: &[[f32; 64]; 64]) -> [[f32; 16]; 16] {
    array::from_fn(|y| {
        let mut row = [0.0; 64];
        for (&weight, values) in BASIS[y].iter().zip(samples) {
            for (v, sample) in row.iter_mut().zip(values) {
                *v += weight * sample;
            }
        }
        array::from_fn(|x| row.iter().zip(&BASIS[x]).map(|(v, w)| v * w).sum())
    })
}
