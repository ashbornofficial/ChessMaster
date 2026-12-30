//! Compact built-in ECO opening recognizer matched by UCI move prefixes.
//! Longest matching prefix wins, so "e2e4 c7c5 g1f3 d7d6 d2d4 c5d4 f3d4 g8f6 b1c3 a7a6"
//! resolves to Sicilian Defense: Najdorf (B90) rather than generic Sicilian (B20).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    pub eco: &'static str,
    pub name: &'static str,
}

const OPENINGS: &[(&str, &str, &str)] = &[
    // Open Games (1.e4 e5)
    ("C20", "King's Pawn Game", "e2e4 e7e5"),
    ("C21", "Center Game", "e2e4 e7e5 d2d4"),
    ("C23", "Bishop's Opening", "e2e4 e7e5 f1c4"),
    ("C25", "Vienna Game", "e2e4 e7e5 b1c3"),
    ("C30", "King's Gambit", "e2e4 e7e5 f2f4"),
    ("C41", "Philidor Defense", "e2e4 e7e5 g1f3 d7d6"),
    ("C42", "Petrov's Defense", "e2e4 e7e5 g1f3 g8f6"),
    ("C44", "Scotch Game", "e2e4 e7e5 g1f3 b8c6 d2d4"),
    (
        "C45",
        "Scotch Game: Classical",
        "e2e4 e7e5 g1f3 b8c6 d2d4 e5d4 f3d4",
    ),
    ("C46", "Three Knights Game", "e2e4 e7e5 g1f3 b8c6 b1c3"),
    ("C47", "Four Knights Game", "e2e4 e7e5 g1f3 b8c6 b1c3 g8f6"),
    ("C50", "Italian Game", "e2e4 e7e5 g1f3 b8c6 f1c4"),
    ("C53", "Giuoco Piano", "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5"),
    (
        "C55",
        "Two Knights Defense",
        "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6",
    ),
    (
        "C57",
        "Fried Liver Attack",
        "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 f3g5 d7d5 e4d5 f6d5 g5f7",
    ),
    ("C60", "Ruy Lopez", "e2e4 e7e5 g1f3 b8c6 f1b5"),
    (
        "C65",
        "Ruy Lopez: Berlin Defense",
        "e2e4 e7e5 g1f3 b8c6 f1b5 g8f6",
    ),
    (
        "C68",
        "Ruy Lopez: Exchange Variation",
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5c6",
    ),
    (
        "C78",
        "Ruy Lopez: Morphy Defense",
        "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6",
    ),
    // Sicilian Defense
    ("B20", "Sicilian Defense", "e2e4 c7c5"),
    (
        "B21",
        "Sicilian: Smith-Morra Gambit",
        "e2e4 c7c5 d2d4 c5d4 c2c3",
    ),
    ("B22", "Sicilian: Alapin Variation", "e2e4 c7c5 c2c3"),
    ("B23", "Sicilian: Closed", "e2e4 c7c5 b1c3"),
    ("B30", "Sicilian: Rossolimo", "e2e4 c7c5 g1f3 b8c6 f1b5"),
    (
        "B33",
        "Sicilian: Sveshnikov",
        "e2e4 c7c5 g1f3 b8c6 d2d4 c5d4 f3d4 g8f6 b1c3 e7e5",
    ),
    (
        "B35",
        "Sicilian: Accelerated Dragon",
        "e2e4 c7c5 g1f3 b8c6 d2d4 c5d4 f3d4 g7g6",
    ),
    ("B40", "Sicilian: Kan / Taimanov", "e2e4 c7c5 g1f3 e7e6"),
    ("B50", "Sicilian Defense", "e2e4 c7c5 g1f3 d7d6"),
    (
        "B70",
        "Sicilian: Dragon Variation",
        "e2e4 c7c5 g1f3 d7d6 d2d4 c5d4 f3d4 g8f6 b1c3 g7g6",
    ),
    (
        "B80",
        "Sicilian: Scheveningen",
        "e2e4 c7c5 g1f3 d7d6 d2d4 c5d4 f3d4 g8f6 b1c3 e7e6",
    ),
    (
        "B90",
        "Sicilian: Najdorf Variation",
        "e2e4 c7c5 g1f3 d7d6 d2d4 c5d4 f3d4 g8f6 b1c3 a7a6",
    ),
    // Other Semi-Open Defenses
    ("C00", "French Defense", "e2e4 e7e6"),
    (
        "C02",
        "French: Advance Variation",
        "e2e4 e7e6 d2d4 d7d5 e4e5",
    ),
    (
        "C01",
        "French: Exchange Variation",
        "e2e4 e7e6 d2d4 d7d5 e4d5",
    ),
    (
        "C10",
        "French: Classical / Rubinstein",
        "e2e4 e7e6 d2d4 d7d5 b1c3",
    ),
    ("B10", "Caro-Kann Defense", "e2e4 c7c6"),
    (
        "B12",
        "Caro-Kann: Advance Variation",
        "e2e4 c7c6 d2d4 d7d5 e4e5",
    ),
    (
        "B13",
        "Caro-Kann: Exchange Variation",
        "e2e4 c7c6 d2d4 d7d5 e4d5",
    ),
    ("B15", "Caro-Kann: Classical", "e2e4 c7c6 d2d4 d7d5 b1c3"),
    ("B01", "Scandinavian Defense", "e2e4 d7d5"),
    ("B02", "Alekhine's Defense", "e2e4 g8f6"),
    ("B06", "Modern Defense", "e2e4 g7g6"),
    ("B07", "Pirc Defense", "e2e4 d7d6 d2d4 g8f6"),
    // Closed Games (1.d4)
    ("D00", "Queen's Pawn Game", "d2d4 d7d5"),
    ("D02", "London System", "d2d4 d7d5 g1f3 g8f6 c1f4"),
    ("D02", "London System", "d2d4 d7d5 c1f4"),
    ("D06", "Queen's Gambit", "d2d4 d7d5 c2c4"),
    ("D10", "Slav Defense", "d2d4 d7d5 c2c4 c7c6"),
    ("D20", "Queen's Gambit Accepted", "d2d4 d7d5 c2c4 d5c4"),
    ("D30", "Queen's Gambit Declined", "d2d4 d7d5 c2c4 e7e6"),
    ("D37", "QGD: Classical", "d2d4 d7d5 c2c4 e7e6 b1c3 g8f6"),
    ("D85", "Grünfeld Defense", "d2d4 g8f6 c2c4 g7g6 b1c3 d7d5"),
    ("E00", "Catalan Opening", "d2d4 g8f6 c2c4 e7e6 g2g3"),
    (
        "E20",
        "Nimzo-Indian Defense",
        "d2d4 g8f6 c2c4 e7e6 b1c3 f8b4",
    ),
    (
        "E12",
        "Queen's Indian Defense",
        "d2d4 g8f6 c2c4 e7e6 g1f3 b7b6",
    ),
    ("E60", "King's Indian Defense", "d2d4 g8f6 c2c4 g7g6"),
    ("A57", "Benko Gambit", "d2d4 g8f6 c2c4 c7c5 d4d5 b7b5"),
    ("A60", "Benoni Defense", "d2d4 g8f6 c2c4 c7c5 d4d5"),
    ("A80", "Dutch Defense", "d2d4 f7f5"),
    ("A45", "Trompowsky Attack", "d2d4 g8f6 c1g5"),
    // Flank Openings
    ("A10", "English Opening", "c2c4"),
    ("A20", "English: Reversed Sicilian", "c2c4 e7e5"),
    ("A04", "Réti Opening", "g1f3"),
    ("A05", "King's Indian Attack", "g1f3 g8f6 g2g3"),
    ("A00", "Bird's Opening", "f2f4"),
    ("A01", "Larsen's Opening", "b2b3"),
];

/// Identify the deepest known ECO opening matching the start of `moves` (UCI strings).
pub fn detect_opening<S: AsRef<str>>(moves: &[S]) -> Option<Opening> {
    let mut best: Option<(usize, Opening)> = None;
    for &(eco, name, line) in OPENINGS {
        let mut count = 0usize;
        let mut matched = true;
        for (i, expected) in line.split_whitespace().enumerate() {
            match moves.get(i) {
                Some(actual) if actual.as_ref() == expected => count += 1,
                _ => {
                    matched = false;
                    break;
                }
            }
        }
        if matched && best.is_none_or(|(len, _)| count > len) {
            best = Some((count, Opening { eco, name }));
        }
    }
    best.map(|(_, opening)| opening)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_longest_matching_opening_prefix() {
        let najdorf = [
            "e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4", "f3d4", "g8f6", "b1c3", "a7a6", "f1e2",
        ];
        assert_eq!(
            detect_opening(&najdorf),
            Some(Opening {
                eco: "B90",
                name: "Sicilian: Najdorf Variation"
            })
        );
        assert_eq!(
            detect_opening(&["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "f8c5"]),
            Some(Opening {
                eco: "C53",
                name: "Giuoco Piano"
            })
        );
        assert_eq!(detect_opening(&["h2h4"]), None);
    }
}
