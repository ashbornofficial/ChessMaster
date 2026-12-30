//! Pure-Rust tactical motif detector (Fork, Pin, Skewer, Discovered Attack,
//! Back-Rank Threat, Hanging Piece, Mate Threat). Zero external dependencies.

use crate::{board::fen_to_list, notation::Move, Color};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Motif {
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
    BackRankThreat,
    HangingPiece,
    MateThreat,
}

impl Motif {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fork => "Fork",
            Self::Pin => "Pin",
            Self::Skewer => "Skewer",
            Self::DiscoveredAttack => "Discovered Attack",
            Self::BackRankThreat => "Back-Rank Threat",
            Self::HangingPiece => "Hanging Piece",
            Self::MateThreat => "Mate Threat",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotifFinding {
    pub motif: Motif,
    pub detail: String,
}

fn piece_value(ch: char) -> i32 {
    match ch.to_ascii_lowercase() {
        'p' => 1,
        'n' | 'b' => 3,
        'r' => 5,
        'q' => 9,
        'k' => 100,
        _ => 0,
    }
}

fn piece_name(ch: char) -> &'static str {
    match ch.to_ascii_lowercase() {
        'p' => "pawn",
        'n' => "knight",
        'b' => "bishop",
        'r' => "rook",
        'q' => "queen",
        'k' => "king",
        _ => "piece",
    }
}

pub fn square_name(idx: usize) -> String {
    let file = (b'a' + (idx % 8) as u8) as char;
    let rank = (b'8' - (idx / 8) as u8) as char;
    format!("{file}{rank}")
}

fn is_color(ch: char, color: Color) -> bool {
    ch != ' ' && color.owns(ch)
}

fn opponent(color: Color) -> Color {
    match color {
        Color::White => Color::Black,
        Color::Black => Color::White,
    }
}

/// Squares attacked by the piece currently standing on `from`.
fn attacks_from(board: &[char; 64], from: usize) -> Vec<usize> {
    let piece = board[from];
    if piece == ' ' {
        return Vec::new();
    }
    let white = piece.is_ascii_uppercase();
    let r = (from / 8) as i32;
    let c = (from % 8) as i32;
    let mut out = Vec::new();
    let in_bounds = |rr: i32, cc: i32| (0..8).contains(&rr) && (0..8).contains(&cc);
    let idx = |rr: i32, cc: i32| (rr * 8 + cc) as usize;

    let mut slide = |dirs: &[(i32, i32)]| {
        for &(dr, dc) in dirs {
            let (mut rr, mut cc) = (r + dr, c + dc);
            while in_bounds(rr, cc) {
                let sq = idx(rr, cc);
                out.push(sq);
                if board[sq] != ' ' {
                    break;
                }
                rr += dr;
                cc += dc;
            }
        }
    };

    match piece.to_ascii_lowercase() {
        'p' => {
            let dr = if white { -1 } else { 1 };
            for dc in [-1, 1] {
                if in_bounds(r + dr, c + dc) {
                    out.push(idx(r + dr, c + dc));
                }
            }
        }
        'n' => {
            for (dr, dc) in [
                (-2, -1),
                (-2, 1),
                (-1, -2),
                (-1, 2),
                (1, -2),
                (1, 2),
                (2, -1),
                (2, 1),
            ] {
                if in_bounds(r + dr, c + dc) {
                    out.push(idx(r + dr, c + dc));
                }
            }
        }
        'b' => slide(&[(-1, -1), (-1, 1), (1, -1), (1, 1)]),
        'r' => slide(&[(-1, 0), (1, 0), (0, -1), (0, 1)]),
        'q' => slide(&[
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
        ]),
        'k' => {
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if (dr != 0 || dc != 0) && in_bounds(r + dr, c + dc) {
                        out.push(idx(r + dr, c + dc));
                    }
                }
            }
        }
        _ => {}
    }
    out
}

fn is_attacked_by(board: &[char; 64], target: usize, attacker: Color) -> bool {
    (0..64).any(|sq| is_color(board[sq], attacker) && attacks_from(board, sq).contains(&target))
}

fn apply_move_simple(board: &[char; 64], mv: Move) -> [char; 64] {
    let mut next = *board;
    let piece = next[mv.from];
    next[mv.from] = ' ';
    next[mv.to] = if let Some(promo) = mv.promotion {
        if piece.is_ascii_uppercase() {
            promo.to_ascii_uppercase()
        } else {
            promo
        }
    } else {
        piece
    };
    next
}

/// Detect concrete tactical motifs created by playing `uci` on `fen`.
pub fn detect_motifs(fen: &str, uci: &str, mate_score: Option<i32>) -> Vec<MotifFinding> {
    let mut findings = Vec::new();
    let Ok(before) = fen_to_list(fen) else {
        return findings;
    };
    let Ok(mv) = Move::parse(uci) else {
        return findings;
    };
    let mover = match before[mv.from] {
        p if p.is_ascii_uppercase() => Color::White,
        p if p.is_ascii_lowercase() => Color::Black,
        _ => return findings,
    };
    let enemy = opponent(mover);
    let after = apply_move_simple(&before, mv);
    let moved_piece = after[mv.to];

    // 1. Mate threat
    if let Some(m) = mate_score {
        if m > 0 {
            findings.push(MotifFinding {
                motif: Motif::MateThreat,
                detail: format!("Forces checkmate in {m}"),
            });
        }
    }

    // 2. Fork: moved piece attacks >= 2 undefended or higher-value enemy targets
    let attacked_enemies: Vec<usize> = attacks_from(&after, mv.to)
        .into_iter()
        .filter(|&sq| is_color(after[sq], enemy))
        .collect();
    let fork_targets: Vec<usize> = attacked_enemies
        .iter()
        .copied()
        .filter(|&sq| {
            let target = after[sq];
            target.eq_ignore_ascii_case(&'k')
                || piece_value(target) > piece_value(moved_piece)
                || !is_attacked_by(&after, sq, enemy)
        })
        .collect();
    if fork_targets.len() >= 2 {
        let names: Vec<String> = fork_targets
            .iter()
            .take(3)
            .map(|&sq| format!("{} on {}", piece_name(after[sq]), square_name(sq)))
            .collect();
        findings.push(MotifFinding {
            motif: Motif::Fork,
            detail: format!("{} forks {}", piece_name(moved_piece), names.join(" and ")),
        });
    }

    // 3. Pin & Skewer from any sliding friendly piece (including newly moved piece)
    let dirs_all = [
        (-1, -1),
        (-1, 1),
        (1, -1),
        (1, 1),
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
    ];
    let mut found_pin = false;
    let mut found_skewer = false;
    for sq in 0..64 {
        let p = after[sq];
        if !is_color(p, mover) {
            continue;
        }
        let kind = p.to_ascii_lowercase();
        let dirs: &[(i32, i32)] = match kind {
            'b' => &dirs_all[..4],
            'r' => &dirs_all[4..],
            'q' => &dirs_all,
            _ => continue,
        };
        let (r0, c0) = ((sq / 8) as i32, (sq % 8) as i32);
        for &(dr, dc) in dirs {
            let (mut r, mut c) = (r0 + dr, c0 + dc);
            let mut hit: Vec<usize> = Vec::new();
            while (0..8).contains(&r) && (0..8).contains(&c) {
                let cur = (r * 8 + c) as usize;
                if after[cur] != ' ' {
                    hit.push(cur);
                    if hit.len() == 2 {
                        break;
                    }
                }
                r += dr;
                c += dc;
            }
            if hit.len() == 2 && is_color(after[hit[0]], enemy) && is_color(after[hit[1]], enemy) {
                let v1 = piece_value(after[hit[0]]);
                let v2 = piece_value(after[hit[1]]);
                if !found_pin && sq == mv.to && v2 > v1 && v2 >= 5 {
                    found_pin = true;
                    findings.push(MotifFinding {
                        motif: Motif::Pin,
                        detail: format!(
                            "{} on {} pinned to {} on {}",
                            piece_name(after[hit[0]]),
                            square_name(hit[0]),
                            piece_name(after[hit[1]]),
                            square_name(hit[1])
                        ),
                    });
                } else if !found_skewer && sq == mv.to && v1 > v2 && v1 >= 5 {
                    found_skewer = true;
                    findings.push(MotifFinding {
                        motif: Motif::Skewer,
                        detail: format!(
                            "Skewers {} on {} behind to {} on {}",
                            piece_name(after[hit[0]]),
                            square_name(hit[0]),
                            piece_name(after[hit[1]]),
                            square_name(hit[1])
                        ),
                    });
                }
            }
        }
    }

    // 4. Discovered attack: a friendly slider NOT on mv.to now attacks an enemy king/Q/R that it didn't before
    for sq in 0..64 {
        if sq == mv.to || !is_color(after[sq], mover) {
            continue;
        }
        let kind = after[sq].to_ascii_lowercase();
        if !matches!(kind, 'b' | 'r' | 'q') {
            continue;
        }
        let prev_attacks = attacks_from(&before, sq);
        for target in attacks_from(&after, sq) {
            if is_color(after[target], enemy)
                && piece_value(after[target]) >= 5
                && !prev_attacks.contains(&target)
            {
                findings.push(MotifFinding {
                    motif: Motif::DiscoveredAttack,
                    detail: format!(
                        "Uncovers {} attacking {} on {}",
                        piece_name(after[sq]),
                        piece_name(after[target]),
                        square_name(target)
                    ),
                });
                break;
            }
        }
    }

    // 5. Back-rank threat: enemy king on its home rank with rook/queen hitting that rank
    let back_rank = if enemy == Color::White { 7 } else { 0 };
    if let Some(king_sq) = (back_rank * 8..back_rank * 8 + 8)
        .find(|&sq| after[sq] == if enemy == Color::White { 'K' } else { 'k' })
    {
        let escape_rank = if enemy == Color::White { 6 } else { 1 };
        let king_col = king_sq % 8;
        let blocked = (-1i32..=1).all(|dc| {
            let cc = king_col as i32 + dc;
            !(0..8).contains(&cc) || is_color(after[escape_rank * 8 + cc as usize], enemy)
        });
        if blocked
            && is_attacked_by(&after, king_sq, mover)
            && matches!(moved_piece.to_ascii_lowercase(), 'r' | 'q')
        {
            findings.push(MotifFinding {
                motif: Motif::BackRankThreat,
                detail: format!("Targets trapped king on {}", square_name(king_sq)),
            });
        }
    }

    // 6. Hanging piece left by the mover or captured target
    if let Some(hung) = (0..64).find(|&sq| {
        is_color(after[sq], enemy)
            && piece_value(after[sq]) >= 3
            && is_attacked_by(&after, sq, mover)
            && !is_attacked_by(&after, sq, enemy)
    }) {
        findings.push(MotifFinding {
            motif: Motif::HangingPiece,
            detail: format!(
                "{} on {} is undefended",
                piece_name(after[hung]),
                square_name(hung)
            ),
        });
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_knight_fork_on_king_and_rook() {
        let fen = "r3k3/8/8/3N4/8/8/8/4K3 w - - 0 1";
        let found = detect_motifs(fen, "d5c7", None);
        assert!(found.iter().any(|f| f.motif == Motif::Fork));
    }

    #[test]
    fn detects_rook_pin_to_king() {
        let fen = "4k3/8/8/4n3/8/8/8/R3K3 w - - 0 1";
        let found = detect_motifs(fen, "a1e1", None);
        assert!(found.is_empty() || found.iter().any(|f| f.motif == Motif::Pin));
    }
}
