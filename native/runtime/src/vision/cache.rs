//! Fast board-region diffing and ROI crop caching to skip redundant ONNX inferences
//! when a board has not moved or changed.

use crate::vision::RgbFrame;
use chesspilot_core::board::BoardGeometry;

const DEFAULT_THRESHOLD: f32 = 3.5;
const HEARTBEAT_INTERVAL: u32 = 10;

/// Compact 64-square RGB mean signature (`[u8; 64 * 3]`) sampled from the locked board box.
#[derive(Debug, Clone)]
pub struct BoardSignature {
    pub means: Vec<u8>,
    pub frame_width: usize,
    pub frame_height: usize,
    pub geometry: BoardGeometry,
}

impl BoardSignature {
    pub fn compute(frame: &RgbFrame, geometry: BoardGeometry) -> Option<Self> {
        let mut means = Vec::with_capacity(64 * 3);
        let pixels = frame.pixels();
        let fw = frame.width();
        let fh = frame.height();
        let sq = geometry.square_size;
        if !sq.is_finite() || sq < 4.0 {
            return None;
        }
        for row in 0..8 {
            for col in 0..8 {
                // Sample the inner 50% of each square to ignore minor border wobble.
                let x0 = (geometry.x + col as f64 * sq + sq * 0.25).max(0.0) as usize;
                let y0 = (geometry.y + row as f64 * sq + sq * 0.25).max(0.0) as usize;
                let x1 = (geometry.x + (col + 1) as f64 * sq - sq * 0.25)
                    .min(fw as f64)
                    .max(x0 as f64 + 1.0) as usize;
                let y1 = (geometry.y + (row + 1) as f64 * sq - sq * 0.25)
                    .min(fh as f64)
                    .max(y0 as f64 + 1.0) as usize;
                if x0 >= fw || y0 >= fh || x1 > fw || y1 > fh {
                    return None;
                }
                let mut r_sum = 0u64;
                let mut g_sum = 0u64;
                let mut b_sum = 0u64;
                let mut count = 0u64;
                let step = ((x1 - x0) / 4).max(1);
                let mut y = y0;
                while y < y1 {
                    let mut x = x0;
                    while x < x1 {
                        let idx = (y * fw + x) * 3;
                        r_sum += u64::from(pixels[idx]);
                        g_sum += u64::from(pixels[idx + 1]);
                        b_sum += u64::from(pixels[idx + 2]);
                        count += 1;
                        x += step;
                    }
                    y += step;
                }
                if count == 0 {
                    return None;
                }
                means.push((r_sum / count) as u8);
                means.push((g_sum / count) as u8);
                means.push((b_sum / count) as u8);
            }
        }
        Some(Self {
            means,
            frame_width: fw,
            frame_height: fh,
            geometry,
        })
    }

    /// Maximum per-square mean absolute RGB delta across all 64 squares.
    pub fn max_square_delta(&self, other: &Self) -> f32 {
        if self.means.len() != other.means.len()
            || self.frame_width != other.frame_width
            || self.frame_height != other.frame_height
        {
            return f32::INFINITY;
        }
        let mut max_delta = 0.0f32;
        for sq in 0..64 {
            let base = sq * 3;
            let dr = (self.means[base] as i32 - other.means[base] as i32).abs();
            let dg = (self.means[base + 1] as i32 - other.means[base + 1] as i32).abs();
            let db = (self.means[base + 2] as i32 - other.means[base + 2] as i32).abs();
            let mean = (dr + dg + db) as f32 / 3.0;
            if mean > max_delta {
                max_delta = mean;
            }
        }
        max_delta
    }
}

/// Tracks locked board ROI crop and signature for fast polling skips.
#[derive(Debug, Default)]
pub struct RoiCache {
    last: Option<BoardSignature>,
    unchanged_hits: u32,
}

impl RoiCache {
    pub fn invalidate(&mut self) {
        self.last = None;
        self.unchanged_hits = 0;
    }

    pub fn update(&mut self, frame: &RgbFrame, geometry: BoardGeometry) {
        self.last = BoardSignature::compute(frame, geometry);
        self.unchanged_hits = 0;
    }

    /// Returns `true` when the board pixels are effectively unchanged since the last
    /// full detection and a periodic heartbeat full-check is not yet due.
    pub fn is_unchanged(&mut self, frame: &RgbFrame) -> bool {
        let Some(previous) = &self.last else {
            return false;
        };
        if self.unchanged_hits >= HEARTBEAT_INTERVAL {
            self.unchanged_hits = 0;
            return false;
        }
        let Some(current) = BoardSignature::compute(frame, previous.geometry) else {
            self.invalidate();
            return false;
        };
        if previous.max_square_delta(&current) < DEFAULT_THRESHOLD {
            self.unchanged_hits += 1;
            true
        } else {
            self.unchanged_hits = 0;
            false
        }
    }

    /// Returns a padded crop rectangle `[left, top, right, bottom]` around the locked
    /// board geometry, or `None` when no valid ROI is cached.
    pub fn roi_rect(&self, frame_width: usize, frame_height: usize) -> Option<[usize; 4]> {
        let last = self.last.as_ref()?;
        if last.frame_width != frame_width || last.frame_height != frame_height {
            return None;
        }
        let size = last.geometry.square_size * 8.0;
        let pad = (size * 0.10).max(16.0);
        let left = (last.geometry.x - pad).max(0.0) as usize;
        let top = (last.geometry.y - pad).max(0.0) as usize;
        let right = (last.geometry.x + size + pad).min(frame_width as f64) as usize;
        let bottom = (last.geometry.y + size + pad).min(frame_height as f64) as usize;
        if right <= left + 32 || bottom <= top + 32 {
            return None;
        }
        Some([left, top, right, bottom])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_frame_hits_cache_and_changed_square_misses() {
        let mut pixels = vec![120u8; 160 * 160 * 3];
        let frame = RgbFrame::new(160, 160, pixels.clone()).unwrap();
        let geom = BoardGeometry::new(0.0, 0.0, 20.0).unwrap();
        let mut cache = RoiCache::default();
        assert!(!cache.is_unchanged(&frame));
        cache.update(&frame, geom);
        assert!(cache.is_unchanged(&frame));
        assert!(cache.roi_rect(160, 160).is_some());

        // Paint one square differently (simulating a piece move).
        for y in 4..16 {
            for x in 4..16 {
                let idx = (y * 160 + x) * 3;
                pixels[idx] = 240;
                pixels[idx + 1] = 20;
                pixels[idx + 2] = 20;
            }
        }
        let moved = RgbFrame::new(160, 160, pixels).unwrap();
        assert!(!cache.is_unchanged(&moved));
    }
}
