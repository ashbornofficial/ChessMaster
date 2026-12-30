//! Syzygy endgame tablebase folder scanner & Stockfish option formatter.

use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyzygyStatus {
    pub path: String,
    pub rtbw_files: usize,
    pub rtbz_files: usize,
    pub max_pieces: u8,
}

/// Inspect a directory for Syzygy `.rtbw` (WDL) and `.rtbz` (DTZ) tablebase files.
pub fn inspect_folder(path: &Path) -> Result<SyzygyStatus, String> {
    if !path.is_dir() {
        return Err("Syzygy path is not a readable directory".into());
    }
    let mut rtbw_files = 0usize;
    let mut rtbz_files = 0usize;
    let mut max_pieces = 0u8;
    let entries = fs::read_dir(path).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext.eq_ignore_ascii_case("rtbw") {
            rtbw_files += 1;
        } else if ext.eq_ignore_ascii_case("rtbz") {
            rtbz_files += 1;
        } else {
            continue;
        }
        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
            let pieces = stem.chars().filter(|c| "KQRBNPkqrbnp".contains(*c)).count() as u8;
            if pieces > max_pieces {
                max_pieces = pieces;
            }
        }
    }
    Ok(SyzygyStatus {
        path: path.to_string_lossy().into_owned(),
        rtbw_files,
        rtbz_files,
        max_pieces,
    })
}

/// Validate a Stockfish `SyzygyPath` option string (no embedded newlines/NUL).
pub fn setoption_command(path: &Path) -> Result<String, String> {
    let text = path
        .to_str()
        .ok_or("Syzygy path contains unsupported characters")?;
    if text.contains(['\n', '\r', '\0']) {
        return Err("Invalid characters in Syzygy path".into());
    }
    Ok(format!("setoption name SyzygyPath value {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_tablebase_files_and_max_pieces() {
        let dir = std::env::temp_dir().join(format!("chesspilot-syzygy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("KQvK.rtbw"), b"").unwrap();
        fs::write(dir.join("KQvK.rtbz"), b"").unwrap();
        fs::write(dir.join("KQRvKR.rtbw"), b"").unwrap();
        let status = inspect_folder(&dir).unwrap();
        assert_eq!(status.rtbw_files, 2);
        assert_eq!(status.rtbz_files, 1);
        assert_eq!(status.max_pieces, 5);
        let _ = fs::remove_dir_all(&dir);
    }
}
