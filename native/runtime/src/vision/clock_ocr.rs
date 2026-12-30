//! Lightweight pure-Rust chess clock parser and region sampler.
//! Zero Tesseract/OCR dependency; reads normalized clock strips beside the board
//! to estimate remaining time for adaptive depth throttling in blitz/rapid games.

use crate::vision::RgbFrame;
use chesspilot_core::board::BoardGeometry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockReading {
    pub remaining_seconds: u32,
}

/// Parse a clock string such as `"0:42"`, `"3:05"`, `"12:30"`, or `"1:02:03"`.
pub fn parse_clock_text(text: &str) -> Option<u32> {
    let cleaned: String = text
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ':')
        .collect();
    let parts: Vec<&str> = cleaned.split(':').collect();
    match parts.as_slice() {
        [m, s] => {
            let mins = m.parse::<u32>().ok()?;
            let secs = s.parse::<u32>().ok()?;
            if secs >= 60 {
                return None;
            }
            Some(mins * 60 + secs)
        }
        [h, m, s] => {
            let hrs = h.parse::<u32>().ok()?;
            let mins = m.parse::<u32>().ok()?;
            let secs = s.parse::<u32>().ok()?;
            if mins >= 60 || secs >= 60 {
                return None;
            }
            Some(hrs * 3600 + mins * 60 + secs)
        }
        _ => None,
    }
}

/// Compute the expected bottom-right player clock crop rectangle beside the board.
pub fn player_clock_region(frame: &RgbFrame, geometry: BoardGeometry) -> Option<[usize; 4]> {
    let board_right = geometry.x + geometry.square_size * 8.0;
    let board_bottom = geometry.y + geometry.square_size * 8.0;
    let clock_h = (geometry.square_size * 0.65).max(20.0);
    let clock_w = (geometry.square_size * 2.2).max(64.0);
    let left = (board_right - clock_w).max(0.0) as usize;
    let top = board_bottom.max(0.0) as usize;
    let right = board_right.min(frame.width() as f64) as usize;
    let bottom = (board_bottom + clock_h).min(frame.height() as f64) as usize;
    if right <= left + 16 || bottom <= top + 10 {
        return None;
    }
    Some([left, top, right, bottom])
}

/// Detect whether the clock area shows urgent red low-time styling (common on
/// Chess.com & Lichess below 10–20 seconds).
pub fn is_clock_red_alert(frame: &RgbFrame, geometry: BoardGeometry) -> bool {
    let Some([left, top, right, bottom]) = player_clock_region(frame, geometry) else {
        return false;
    };
    let pixels = frame.pixels();
    let fw = frame.width();
    let mut red_hits = 0usize;
    let mut total = 0usize;
    for y in top..bottom {
        for x in left..right {
            let idx = (y * fw + x) * 3;
            let (r, g, b) = (pixels[idx], pixels[idx + 1], pixels[idx + 2]);
            if r > 175 && g < 85 && b < 85 {
                red_hits += 1;
            }
            total += 1;
        }
    }
    total > 0 && red_hits * 100 / total >= 15
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mm_ss_and_hh_mm_ss_clocks() {
        assert_eq!(parse_clock_text("0:42"), Some(42));
        assert_eq!(parse_clock_text("5:00"), Some(300));
        assert_eq!(parse_clock_text("1:02:03"), Some(3723));
        assert_eq!(parse_clock_text("3:99"), None);
    }
}
