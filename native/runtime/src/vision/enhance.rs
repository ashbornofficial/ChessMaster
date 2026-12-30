//! Smart contrast, gamma, and theme recovery preprocessing for dark, neon,
//! or low-contrast chess board themes when standard detection fails.

use crate::vision::RgbFrame;

/// Percentile-based contrast stretch (2nd–98th luminance percentile) to recover
/// washed-out or very low-contrast boards without external libraries.
pub fn contrast_stretch(frame: &RgbFrame) -> Result<RgbFrame, String> {
    let pixels = frame.pixels();
    let mut hist = [0u64; 256];
    for px in pixels.as_chunks::<3>().0 {
        let lum = (u32::from(px[0]) * 77 + u32::from(px[1]) * 150 + u32::from(px[2]) * 29) >> 8;
        hist[lum as usize] += 1;
    }
    let total: u64 = hist.iter().sum();
    if total == 0 {
        return Ok(frame.clone());
    }
    let low_target = total / 50;
    let high_target = total - low_target;
    let mut acc = 0u64;
    let (mut lo, mut hi) = (0u8, 255u8);
    for (v, &c) in hist.iter().enumerate() {
        acc += c;
        if acc >= low_target {
            lo = v as u8;
            break;
        }
    }
    acc = 0;
    for (v, &c) in hist.iter().enumerate() {
        acc += c;
        if acc >= high_target {
            hi = v as u8;
            break;
        }
    }
    if hi <= lo.saturating_add(8) {
        return Ok(frame.clone());
    }
    let scale = 255.0 / f32::from(hi - lo);
    let mut out = Vec::with_capacity(pixels.len());
    for &channel in pixels {
        let stretched = ((f32::from(channel) - f32::from(lo)) * scale).clamp(0.0, 255.0) as u8;
        out.push(stretched);
    }
    RgbFrame::new(frame.width(), frame.height(), out)
}

/// Apply gamma lift (e.g. `gamma = 0.65`) for very dark/night chess themes.
pub fn gamma_lift(frame: &RgbFrame, gamma: f32) -> Result<RgbFrame, String> {
    let g = gamma.clamp(0.3, 2.5);
    let mut lut = [0u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        *slot = ((i as f32 / 255.0).powf(g) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    let out: Vec<u8> = frame.pixels().iter().map(|&b| lut[b as usize]).collect();
    RgbFrame::new(frame.width(), frame.height(), out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stretches_low_contrast_frame_and_lifts_gamma() {
        let pixels = [90u8, 90, 90, 120, 120, 120, 150, 150, 150, 100, 100, 100].to_vec();
        let frame = RgbFrame::new(2, 2, pixels).unwrap();
        let stretched = contrast_stretch(&frame).unwrap();
        assert!(stretched.pixels().iter().max() >= Some(&250));
        let lifted = gamma_lift(&frame, 0.6).unwrap();
        assert!(lifted.pixels()[0] > frame.pixels()[0]);
    }
}
