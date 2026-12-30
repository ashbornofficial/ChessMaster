//! Plain-English offline coach notes generated from eval deltas and tactical motifs.
//! Zero cloud dependency; supports optional local Ollama prompt formatting.

use crate::eval::MoveClass;
use crate::motifs::MotifFinding;

/// Generate a crisp one-to-two sentence human explanation for a move.
pub fn explain_move(
    uci: &str,
    classification: Option<MoveClass>,
    cp_after: Option<i32>,
    cp_loss: Option<i32>,
    motifs: &[MotifFinding],
) -> String {
    let mut parts = Vec::new();
    let head = match classification {
        Some(MoveClass::Best) => format!("{uci} is the top engine choice."),
        Some(MoveClass::Excellent) => format!("{uci} is an excellent move."),
        Some(MoveClass::Good) => format!("{uci} is a solid move."),
        Some(MoveClass::Inaccuracy) => {
            format!("{uci} is a slight inaccuracy.")
        }
        Some(MoveClass::Mistake) => format!("{uci} is a mistake."),
        Some(MoveClass::Blunder) => format!("{uci} is a major blunder!"),
        None => format!("Played {uci}."),
    };
    parts.push(head);

    if let Some(loss) = cp_loss.filter(|&l| l >= 50) {
        parts.push(format!(
            "Drops roughly {:.1} pawns.",
            f64::from(loss) / 100.0
        ));
    } else if let Some(cp) = cp_after {
        parts.push(format!("Eval: {:+.1}.", f64::from(cp) / 100.0));
    }

    if let Some(first) = motifs.first() {
        parts.push(format!("{}: {}.", first.motif.label(), first.detail));
    }

    parts.join(" ")
}

/// Optional prompt builder if the user connects a local Ollama server (`127.0.0.1:11434`).
pub fn ollama_prompt(fen: &str, uci: &str, eval_text: &str, motifs: &[MotifFinding]) -> String {
    let tags: Vec<&str> = motifs.iter().map(|m| m.motif.label()).collect();
    let tag_line = if tags.is_empty() {
        "none".to_string()
    } else {
        tags.join(", ")
    };
    format!(
        "Explain chess move {uci} in FEN '{fen}' (eval {eval_text}, motifs: {tag_line}) \
         in 2 short practical coaching sentences."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motifs::Motif;

    #[test]
    fn generates_readable_coach_note() {
        let note = explain_move(
            "d5c7",
            Some(MoveClass::Best),
            Some(520),
            Some(0),
            &[MotifFinding {
                motif: Motif::Fork,
                detail: "knight forks king on e8 and rook on a8".into(),
            }],
        );
        assert!(note.contains("top engine choice"));
        assert!(note.contains("Fork:"));
    }
}
