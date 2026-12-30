//! Lightweight PGN move recorder and exporter with optional eval annotations.
//! Zero external dependencies.

use crate::eval::{average_accuracy, average_cp_loss, MoveClass};
use crate::opening::Opening;

#[derive(Debug, Clone, PartialEq)]
pub struct RecordedMove {
    pub ply: usize,
    pub uci: String,
    pub eval_cp: Option<i32>,
    pub eval_mate: Option<i32>,
    pub win_loss: Option<f64>,
    pub cp_loss: Option<i32>,
    pub classification: Option<MoveClass>,
}

#[derive(Debug, Clone, Default)]
pub struct GameRecord {
    pub moves: Vec<RecordedMove>,
    pub result: Option<String>,
    pub opening: Option<Opening>,
}

impl GameRecord {
    pub fn clear(&mut self) {
        self.moves.clear();
        self.result = None;
        self.opening = None;
    }

    pub fn push(&mut self, mut entry: RecordedMove) {
        entry.ply = self.moves.len() + 1;
        self.moves.push(entry);
        let ucis: Vec<&str> = self.moves.iter().map(|m| m.uci.as_str()).collect();
        if let Some(opening) = crate::opening::detect_opening(&ucis) {
            self.opening = Some(opening);
        }
    }

    pub fn accuracy(&self) -> (Option<f64>, Option<f64>) {
        let white_losses: Vec<f64> = self
            .moves
            .iter()
            .filter(|m| m.ply % 2 == 1)
            .filter_map(|m| m.win_loss)
            .collect();
        let black_losses: Vec<f64> = self
            .moves
            .iter()
            .filter(|m| m.ply % 2 == 0)
            .filter_map(|m| m.win_loss)
            .collect();
        (
            average_accuracy(&white_losses),
            average_accuracy(&black_losses),
        )
    }

    pub fn acpl(&self) -> (Option<f64>, Option<f64>) {
        let white_losses: Vec<i32> = self
            .moves
            .iter()
            .filter(|m| m.ply % 2 == 1)
            .filter_map(|m| m.cp_loss)
            .collect();
        let black_losses: Vec<i32> = self
            .moves
            .iter()
            .filter(|m| m.ply % 2 == 0)
            .filter_map(|m| m.cp_loss)
            .collect();
        (
            average_cp_loss(&white_losses),
            average_cp_loss(&black_losses),
        )
    }

    /// Format standard PGN text with headers and `{[%eval ...]}` annotations.
    pub fn to_pgn(&self, white: &str, black: &str, date: &str) -> String {
        let result = self.result.as_deref().unwrap_or("*");
        let mut out = String::new();
        out.push_str("[Event \"ChessPilot Session\"]\n");
        out.push_str("[Site \"Local\"]\n");
        out.push_str(&format!("[Date \"{date}\"]\n"));
        out.push_str(&format!("[White \"{}\"]\n", sanitize_header(white)));
        out.push_str(&format!("[Black \"{}\"]\n", sanitize_header(black)));
        out.push_str(&format!("[Result \"{result}\"]\n"));
        if let Some(opening) = self.opening {
            out.push_str(&format!("[ECO \"{}\"]\n", opening.eco));
            out.push_str(&format!(
                "[Opening \"{}\"]\n",
                sanitize_header(opening.name)
            ));
        }
        out.push('\n');
        for mv in &self.moves {
            if mv.ply % 2 == 1 {
                if mv.ply > 1 {
                    out.push(' ');
                }
                out.push_str(&format!("{}. ", mv.ply.div_ceil(2)));
            } else {
                out.push(' ');
            }
            out.push_str(&mv.uci);
            if let Some(mate) = mv.eval_mate {
                out.push_str(&format!(" {{[%eval #{mate}]}}"));
            } else if let Some(cp) = mv.eval_cp {
                out.push_str(&format!(" {{[%eval {:+.2}]}}", f64::from(cp) / 100.0));
            }
        }
        if !self.moves.is_empty() {
            out.push(' ');
        }
        out.push_str(result);
        out.push('\n');
        out
    }
}

fn sanitize_header(value: &str) -> String {
    value
        .chars()
        .filter(|&c| c != '"' && c != '\n' && c != '\r' && c != '\\')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_annotated_pgn_and_tracks_opening() {
        let mut record = GameRecord::default();
        record.push(RecordedMove {
            ply: 0,
            uci: "e2e4".into(),
            eval_cp: Some(32),
            eval_mate: None,
            win_loss: Some(0.0),
            cp_loss: Some(0),
            classification: Some(MoveClass::Best),
        });
        record.push(RecordedMove {
            ply: 0,
            uci: "c7c5".into(),
            eval_cp: Some(40),
            eval_mate: None,
            win_loss: Some(0.4),
            cp_loss: Some(8),
            classification: Some(MoveClass::Best),
        });
        record.result = Some("1-0".into());
        let pgn = record.to_pgn("Player", "Bot", "2026.12.29");
        assert!(pgn.contains("[ECO \"B20\"]"));
        assert!(pgn.contains("[Opening \"Sicilian Defense\"]"));
        assert!(pgn.contains("1. e2e4 {[%eval +0.32]} c7c5 {[%eval +0.40]} 1-0"));
        assert!(record.accuracy().0.unwrap() > 99.0);
    }
}
