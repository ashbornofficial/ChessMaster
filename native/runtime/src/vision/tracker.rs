//! Dynamic window follow / auto re-lock tracker.
//! Compares only normalized FEN placement so dragging or resizing the browser
//! window updates `BoardGeometry` and the arrow overlay WITHOUT losing game history.

use chesspilot_core::board::BoardGeometry;

#[derive(Debug, Clone, PartialEq)]
pub struct RelockResult {
    pub same_game: bool,
    pub moved: bool,
    pub geometry: BoardGeometry,
}

fn placement_only(fen: &str) -> &str {
    fen.split_whitespace().next().unwrap_or("")
}

/// Check if a newly detected board is the same position moved/resized to a new location.
pub fn evaluate_relock(
    previous_fen: &str,
    previous_geometry: BoardGeometry,
    observed_fen: &str,
    observed_geometry: BoardGeometry,
) -> RelockResult {
    let same_game =
        !previous_fen.is_empty() && placement_only(previous_fen) == placement_only(observed_fen);
    let moved = (previous_geometry.x - observed_geometry.x).abs() > 6.0
        || (previous_geometry.y - observed_geometry.y).abs() > 6.0
        || (previous_geometry.square_size - observed_geometry.square_size).abs() > 1.5;
    RelockResult {
        same_game,
        moved,
        geometry: observed_geometry,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_dragged_browser_window_as_same_game() {
        let g1 = BoardGeometry::new(100.0, 100.0, 60.0).unwrap();
        let g2 = BoardGeometry::new(420.0, 180.0, 64.0).unwrap();
        let res = evaluate_relock(
            "4k3/8/8/8/4P3/8/8/4K3 w - - 0 1",
            g1,
            "4k3/8/8/8/4P3/8/8/4K3 b - - 0 1",
            g2,
        );
        assert!(res.same_game);
        assert!(res.moved);
        assert_eq!(res.geometry, g2);
    }
}
