//! Pure evaluation math: win probability, move-quality classification, ACPL, and accuracy%.
//! Zero external dependencies; matches standard Lichess-style logistic scaling.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveClass {
    Best,
    Excellent,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl MoveClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Best => "best",
            Self::Excellent => "excellent",
            Self::Good => "good",
            Self::Inaccuracy => "inaccuracy",
            Self::Mistake => "mistake",
            Self::Blunder => "blunder",
        }
    }
}

/// Convert centipawn score (from mover's perspective) to winning probability in `[0.0, 100.0]`.
pub fn win_percent_from_cp(cp: i32) -> f64 {
    let clamped = f64::from(cp.clamp(-4000, 4000));
    50.0 + 50.0 * (2.0 / (1.0 + (-0.00368208 * clamped).exp()) - 1.0)
}

/// Convert a mate-in-N score (positive = winning mate, negative = getting mated) to win%.
pub fn win_percent_from_mate(mate: i32) -> f64 {
    if mate >= 0 {
        100.0
    } else {
        0.0
    }
}

/// Classify a move from the drop in winning percentage (`best_win% - played_win%`).
pub fn classify_win_loss(win_loss: f64) -> MoveClass {
    let loss = win_loss.max(0.0);
    if loss < 1.0 {
        MoveClass::Best
    } else if loss < 3.0 {
        MoveClass::Excellent
    } else if loss < 6.0 {
        MoveClass::Good
    } else if loss < 11.0 {
        MoveClass::Inaccuracy
    } else if loss < 20.0 {
        MoveClass::Mistake
    } else {
        MoveClass::Blunder
    }
}

/// Single-move accuracy percentage in `[0.0, 100.0]` from winning-chance loss.
pub fn move_accuracy(win_loss: f64) -> f64 {
    let loss = win_loss.max(0.0);
    (103.1668 * (-0.04354 * loss).exp() - 3.1669).clamp(0.0, 100.0)
}

/// Average accuracy percentage across a sequence of per-move winning-chance losses.
pub fn average_accuracy(win_losses: &[f64]) -> Option<f64> {
    if win_losses.is_empty() {
        return None;
    }
    let sum: f64 = win_losses.iter().map(|&l| move_accuracy(l)).sum();
    Some(sum / win_losses.len() as f64)
}

/// Average centipawn loss (capped per move at `1000` cp so mate swings don't skew games).
pub fn average_cp_loss(losses: &[i32]) -> Option<f64> {
    if losses.is_empty() {
        return None;
    }
    let sum: f64 = losses.iter().map(|&l| f64::from(l.clamp(0, 1000))).sum();
    Some(sum / losses.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_percent_is_symmetric_and_bounded() {
        let eq = win_percent_from_cp(0);
        assert!((eq - 50.0).abs() < 1e-6);
        let up = win_percent_from_cp(300);
        let down = win_percent_from_cp(-300);
        assert!((up + down - 100.0).abs() < 1e-6);
        assert!(up > 70.0 && up < 85.0);
        assert_eq!(win_percent_from_mate(2), 100.0);
        assert_eq!(win_percent_from_mate(-2), 0.0);
    }

    #[test]
    fn classifies_moves_by_win_chance_drop() {
        assert_eq!(classify_win_loss(0.0), MoveClass::Best);
        assert_eq!(classify_win_loss(2.0), MoveClass::Excellent);
        assert_eq!(classify_win_loss(4.5), MoveClass::Good);
        assert_eq!(classify_win_loss(8.0), MoveClass::Inaccuracy);
        assert_eq!(classify_win_loss(15.0), MoveClass::Mistake);
        assert_eq!(classify_win_loss(25.0), MoveClass::Blunder);
    }

    #[test]
    fn accuracy_tracks_perfect_and_poor_play() {
        assert!((move_accuracy(0.0) - 100.0).abs() < 0.01);
        assert!(move_accuracy(25.0) < 40.0);
        assert_eq!(average_accuracy(&[]), None);
        assert!(average_accuracy(&[0.0, 0.0]).unwrap() > 99.9);
        assert_eq!(average_cp_loss(&[10, 30, 50]), Some(30.0));
    }
}
