//! Opponent Threat Radar: performs a null-move turn flip and asks Stockfish what
//! the opponent would immediately play if given a free move right now.

use crate::engine::{EngineService, Score};
use std::sync::atomic::AtomicBool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreatInfo {
    pub move_uci: String,
    pub score: Option<Score>,
    pub depth: u32,
}

/// Flip the active color of a 6-field FEN and clear en passant so Stockfish can
/// inspect the opponent's immediate free-move threat.
pub fn flip_turn_for_threat(fen: &str) -> Option<String> {
    let mut fields: Vec<&str> = fen.split_whitespace().collect();
    if fields.len() != 6 {
        return None;
    }
    fields[1] = match fields[1] {
        "w" => "b",
        "b" => "w",
        _ => return None,
    };
    fields[3] = "-";
    Some(fields.join(" "))
}

/// Run a fast shallow threat probe (depth clamped to `6..=10`).
/// Returns `None` gracefully if the position is already in check or illegal after flip.
pub fn detect_opponent_threat(
    engine: &mut EngineService,
    fen: &str,
    depth: u32,
    cancelled: &AtomicBool,
) -> Option<ThreatInfo> {
    let flipped = flip_turn_for_threat(fen)?;
    let probe_depth = depth.clamp(6, 10);
    let analysis = engine
        .get_best_move(probe_depth, &flipped, cancelled, |_, _| {})
        .ok()?;
    let move_uci = analysis.best_move?;
    Some(ThreatInfo {
        move_uci,
        score: analysis.score,
        depth: analysis.depth,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flips_active_color_and_clears_en_passant() {
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        assert_eq!(
            flip_turn_for_threat(fen),
            Some("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 1".into())
        );
    }
}
