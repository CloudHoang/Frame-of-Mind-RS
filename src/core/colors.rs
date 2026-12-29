use image::imageops::FilterType;
use image::DynamicImage;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

pub const SAMPLE_WIDTH: u32 = 340;
pub const CLUSTERS: usize = 6;
pub const KEEP: usize = 5;
pub const SEED: u64 = 7;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DominantColor {
    pub hex: String,
    pub share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColorAnalysis {
    pub dominant: Vec<DominantColor>,
    pub brightness: f64,
    pub key: f64,
    pub shadows: f64,
    pub warmth: f64,
}

const WHITE: [f64; 3] = [0.95047, 1.0, 1.08883];

#[inline]
fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn rgb_to_lab_pixel(rgb: [f64; 3]) -> [f64; 3] {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);

    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / WHITE[0];
    let y = (0.2126729 * r + 0.7151522 * g + 0.0721750 * b) / WHITE[1];
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / WHITE[2];

    const EPS: f64 = (6.0 / 29.0) * (6.0 / 29.0) * (6.0 / 29.0);
    const FACTOR: f64 = 1.0 / (3.0 * (6.0 / 29.0) * (6.0 / 29.0));
    const OFFSET: f64 = 4.0 / 29.0;

    let f = |t: f64| if t > EPS { t.cbrt() } else { t * FACTOR + OFFSET };
    let fx = f(x);
    let fy = f(y);
    let fz = f(z);

    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

pub fn lab_to_rgb_pixel(lab: [f64; 3]) -> [f64; 3] {
    let fy = (lab[0] + 16.0) / 116.0;
    let fx = fy + lab[1] / 500.0;
    let fz = fy - lab[2] / 200.0;

    const DELTA: f64 = 6.0 / 29.0;
    const FACTOR: f64 = 3.0 * DELTA * DELTA;
    const OFFSET: f64 = 4.0 / 29.0;

    let finv = |t: f64| if t > DELTA { t * t * t } else { FACTOR * (t - OFFSET) };
    let x = finv(fx) * WHITE[0];
    let y = finv(fy) * WHITE[1];
    let z = finv(fz) * WHITE[2];

    // Inverse of _RGB_TO_XYZ (sRGB D65)
    let r = 3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
    let g = -0.9692660 * x + 1.8760108 * y + 0.0415560 * z;
    let b = 0.0556434 * x - 0.2040259 * y + 1.0572252 * z;

    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b)]
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d0 = a[0] - b[0];
    let d1 = a[1] - b[1];
    let d2 = a[2] - b[2];
    d0 * d0 + d1 * d1 + d2 * d2
}

fn kmeans(points: &[[f64; 3]], k: usize, rounds: usize) -> (Vec<[f64; 3]>, Vec<usize>) {
    let mut rng = StdRng::seed_from_u64(SEED);
    let n = points.len();
    let mut centers: Vec<[f64; 3]> = Vec::with_capacity(k);
    centers.push(points[rng.gen_range(0..n)]);

    let mut min_dists = vec![f64::MAX; n];
    for _ in 1..k {
        let last = *centers.last().unwrap();
        let mut sum = 0.0;
        for (i, &p) in points.iter().enumerate() {
            let d = dist_sq(p, last);
            if d < min_dists[i] {
                min_dists[i] = d;
            }
            sum += min_dists[i];
        }
        if sum <= 0.0 {
            centers.push(points[rng.gen_range(0..n)]);
        } else {
            let target = rng.gen::<f64>() * sum;
            let mut acc = 0.0;
            let mut chosen = n - 1;
            for (i, &d) in min_dists.iter().enumerate() {
                acc += d;
                if acc >= target {
                    chosen = i;
                    break;
                }
            }
            centers.push(points[chosen]);
        }
    }

    let mut labels = vec![0usize; n];
    for _ in 0..rounds {
        let mut sums = vec![[0.0f64; 3]; k];
        let mut counts = vec![0usize; k];
        for (i, &p) in points.iter().enumerate() {
            let mut best_c = 0;
            let mut best_d = f64::MAX;
            for (c_idx, &c) in centers.iter().enumerate() {
                let d = dist_sq(p, c);
                if d < best_d {
                    best_d = d;
                    best_c = c_idx;
                }
            }
            labels[i] = best_c;
            sums[best_c][0] += p[0];
            sums[best_c][1] += p[1];
            sums[best_c][2] += p[2];
            counts[best_c] += 1;
        }

        let mut max_diff = 0.0f64;
        for c_idx in 0..k {
            if counts[c_idx] > 0 {
                let cnt = counts[c_idx] as f64;
                let moved = [sums[c_idx][0] / cnt, sums[c_idx][1] / cnt, sums[c_idx][2] / cnt];
                for axis in 0..3 {
                    let diff = (moved[axis] - centers[c_idx][axis]).abs();
                    if diff > max_diff {
                        max_diff = diff;
                    }
                }
                centers[c_idx] = moved;
            }
        }
        if max_diff <= 0.05 {
            break;
        }
    }

    (centers, labels)
}

fn percentile_sorted(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (q / 100.0) * ((sorted.len() - 1) as f64);
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = idx - (lo as f64);
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    }
}

#[inline]
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn analyze_image(img: &DynamicImage) -> ColorAnalysis {
    let rgb_img = img.to_rgb8();
    let (w, h) = rgb_img.dimensions();
    let sample_w = SAMPLE_WIDTH.min(w.max(1));
    let sample_h = ((h as f64) * (sample_w as f64) / (w.max(1) as f64))
        .round()
        .max(1.0) as u32;
    let small = image::imageops::resize(&rgb_img, sample_w, sample_h, FilterType::Triangle);

    let mut lab_points: Vec<[f64; 3]> = Vec::with_capacity((sample_w * sample_h) as usize);
    let mut l_vals: Vec<f64> = Vec::with_capacity((sample_w * sample_h) as usize);
    let mut perceived: Vec<f64> = Vec::with_capacity((sample_w * sample_h) as usize);
    let mut l_sum = 0.0f64;
    let mut b_sum = 0.0f64;

    for p in small.pixels() {
        let lab = rgb_to_lab_pixel([p[0] as f64 / 255.0, p[1] as f64 / 255.0, p[2] as f64 / 255.0]);
        l_sum += lab[0];
        b_sum += lab[2];
        l_vals.push(lab[0]);
        perceived.push(lab[0] + 0.4 * lab[1].hypot(lab[2]));
        lab_points.push(lab);
    }

    let n = lab_points.len().max(1) as f64;
    let (centers, labels) = kmeans(&lab_points, CLUSTERS, 25);

    let mut counts = [0usize; CLUSTERS];
    for &lbl in &labels {
        counts[lbl] += 1;
    }
    let mut order: Vec<usize> = (0..CLUSTERS).collect();
    order.sort_by(|&a, &b| counts[b].cmp(&counts[a]));

    let dominant: Vec<DominantColor> = order
        .into_iter()
        .take(KEEP)
        .filter(|&i| counts[i] > 0)
        .map(|i| {
            let rgb = lab_to_rgb_pixel(centers[i]);
            let hex = format!(
                "#{:02x}{:02x}{:02x}",
                (rgb[0] * 255.0).round() as u8,
                (rgb[1] * 255.0).round() as u8,
                (rgb[2] * 255.0).round() as u8
            );
            DominantColor {
                hex,
                share: round3(counts[i] as f64 / n),
            }
        })
        .collect();

    l_vals.sort_by(|a, b| a.total_cmp(b));
    perceived.sort_by(|a, b| a.total_cmp(b));

    let p90 = percentile_sorted(&perceived, 90.0);
    let p50 = percentile_sorted(&perceived, 50.0);
    let key = ((0.5 * p90 + 0.5 * p50) / 100.0).clamp(0.0, 1.0);
    let shadows = (percentile_sorted(&l_vals, 10.0) / 100.0).clamp(0.0, 1.0);
    let brightness = (l_sum / n / 100.0).clamp(0.0, 1.0);
    let warmth = ((b_sum / n) / 25.0).tanh();

    ColorAnalysis {
        dominant,
        brightness: round3(brightness),
        key: round3(key),
        shadows: round3(shadows),
        warmth: round3(warmth),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    #[test]
    fn test_rgb_lab_roundtrip() {
        let orig = [0.84, 0.75, 0.55];
        let lab = rgb_to_lab_pixel(orig);
        let back = lab_to_rgb_pixel(lab);
        for i in 0..3 {
            assert!((orig[i] - back[i]).abs() < 1e-4);
        }
    }

    #[test]
    fn test_analyze_warm_and_dark_images() {
        // Warm bright yellow-orange image
        let warm_img = DynamicImage::ImageRgb8(RgbImage::from_pixel(64, 36, Rgb([230, 180, 60])));
        let warm = analyze_image(&warm_img);
        assert!(warm.warmth > 0.5);
        assert!(warm.brightness > 0.6);
        assert!(!warm.dominant.is_empty());

        // Cool dark blue image
        let dark_img = DynamicImage::ImageRgb8(RgbImage::from_pixel(64, 36, Rgb([15, 25, 60])));
        let dark = analyze_image(&dark_img);
        assert!(dark.warmth < -0.3);
        assert!(dark.key < 0.35);
    }
}
