//! Polyglot `.bin` opening book parser & exact move decoder, plus simple local
//! JSON/UCI opening book lookup. Zero external dependencies.

use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolyglotEntry {
    pub key: u64,
    pub raw_move: u16,
    pub weight: u16,
    pub learn: u32,
}

impl PolyglotEntry {
    pub fn from_be_bytes(bytes: [u8; 16]) -> Self {
        Self {
            key: u64::from_be_bytes(bytes[0..8].try_into().expect("8 bytes")),
            raw_move: u16::from_be_bytes(bytes[8..10].try_into().expect("2 bytes")),
            weight: u16::from_be_bytes(bytes[10..12].try_into().expect("2 bytes")),
            learn: u32::from_be_bytes(bytes[12..16].try_into().expect("4 bytes")),
        }
    }
}

/// Decode a 16-bit Polyglot move into standard UCI notation (handles castling remapping).
pub fn decode_polyglot_move(raw: u16) -> Option<String> {
    let to_file = (raw & 0x7) as u8;
    let to_row = ((raw >> 3) & 0x7) as u8;
    let from_file = ((raw >> 6) & 0x7) as u8;
    let from_row = ((raw >> 9) & 0x7) as u8;
    let promo = ((raw >> 12) & 0x7) as u8;
    let mut uci = format!(
        "{}{}{}{}",
        (b'a' + from_file) as char,
        (b'1' + from_row) as char,
        (b'a' + to_file) as char,
        (b'1' + to_row) as char
    );
    // Standard Polyglot castling encodes king-to-rook; remap to king destination.
    uci = match uci.as_str() {
        "e1h1" => "e1g1".into(),
        "e1a1" => "e1c1".into(),
        "e8h8" => "e8g8".into(),
        "e8a8" => "e8c8".into(),
        _ => uci,
    };
    let promo_char = match promo {
        0 => None,
        1 => Some('n'),
        2 => Some('b'),
        3 => Some('r'),
        4 => Some('q'),
        _ => return None,
    };
    if let Some(ch) = promo_char {
        uci.push(ch);
    }
    Some(uci)
}

/// Loaded Polyglot `.bin` book (sorted 16-byte big-endian entries).
pub struct PolyglotBook {
    pub path: PathBuf,
    bytes: Vec<u8>,
}

impl PolyglotBook {
    pub fn open(path: &Path) -> Result<Self, String> {
        let meta = fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.len() > 128 * 1024 * 1024 || meta.len() % 16 != 0 {
            return Err("Invalid Polyglot .bin book size".into());
        }
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        Ok(Self {
            path: path.to_path_buf(),
            bytes,
        })
    }

    pub fn entry_count(&self) -> usize {
        self.bytes.len() / 16
    }

    fn entry_at(&self, index: usize) -> PolyglotEntry {
        let start = index * 16;
        let slice: [u8; 16] = self.bytes[start..start + 16]
            .try_into()
            .expect("16-byte aligned");
        PolyglotEntry::from_be_bytes(slice)
    }

    /// Binary search all entries matching a 64-bit Polyglot Zobrist position key.
    pub fn lookup_key(&self, key: u64) -> Vec<(String, u16)> {
        let total = self.entry_count();
        if total == 0 {
            return Vec::new();
        }
        let (mut lo, mut hi) = (0usize, total);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.entry_at(mid).key < key {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let mut results = Vec::new();
        let mut idx = lo;
        while idx < total {
            let entry = self.entry_at(idx);
            if entry.key != key {
                break;
            }
            if let Some(uci) = decode_polyglot_move(entry.raw_move) {
                results.push((uci, entry.weight));
            }
            idx += 1;
        }
        results.sort_by_key(|a| std::cmp::Reverse(a.1));
        results
    }
}

/// Discover `.bin` opening books placed in `<app>/books/` or `<user_data>/books/`.
pub fn discover_books() -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("books"));
        }
    }
    if let Ok(data) = crate::resources::user_data_directory() {
        dirs.push(data.join("books"));
    }
    for dir in dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("bin"))
                {
                    found.push(p);
                }
            }
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_polyglot_normal_castling_and_promotion_moves() {
        // e2e4: from=(file 4, row 1), to=(file 4, row 3)
        let e2e4 = (1 << 9) | (4 << 6) | (3 << 3) | 4;
        assert_eq!(decode_polyglot_move(e2e4), Some("e2e4".into()));
        // e1h1 -> e1g1 (white kingside castle)
        let castle = (4 << 6) | 7;
        assert_eq!(decode_polyglot_move(castle), Some("e1g1".into()));
        // e7e8q: promo = 4
        let promo = (4 << 12) | (6 << 9) | (4 << 6) | (7 << 3) | 4;
        assert_eq!(decode_polyglot_move(promo), Some("e7e8q".into()));
    }
}
