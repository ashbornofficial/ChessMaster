//! Opening Repertoire Trainer: drill favorite opening lines and track recall accuracy.
//! Zero external dependencies.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepertoireLine {
    pub name: String,
    pub eco: String,
    pub moves: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrillFeedback {
    Correct {
        next_hint: Option<String>,
        completed: bool,
    },
    Incorrect {
        expected: String,
    },
}

#[derive(Debug, Clone, Default)]
pub struct RepertoireTrainer {
    pub lines: Vec<RepertoireLine>,
    pub active_index: usize,
    pub ply_index: usize,
    pub streak: u32,
    pub correct_attempts: u32,
    pub total_attempts: u32,
}

impl RepertoireTrainer {
    pub fn with_defaults() -> Self {
        Self {
            lines: vec![
                RepertoireLine {
                    name: "Italian Game: Giuoco Piano".into(),
                    eco: "C53".into(),
                    moves: ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "f8c5"]
                        .into_iter()
                        .map(String::from)
                        .collect(),
                },
                RepertoireLine {
                    name: "Sicilian: Najdorf Setup".into(),
                    eco: "B90".into(),
                    moves: [
                        "e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4", "f3d4", "g8f6", "b1c3",
                        "a7a6",
                    ]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                },
                RepertoireLine {
                    name: "London System".into(),
                    eco: "D02".into(),
                    moves: ["d2d4", "d7d5", "g1f3", "g8f6", "c1f4"]
                        .into_iter()
                        .map(String::from)
                        .collect(),
                },
            ],
            ..Self::default()
        }
    }

    pub fn active_line(&self) -> Option<&RepertoireLine> {
        self.lines.get(self.active_index)
    }

    pub fn check_move(&mut self, played_uci: &str) -> Option<DrillFeedback> {
        let line = self.lines.get(self.active_index)?;
        let expected = line.moves.get(self.ply_index)?.clone();
        self.total_attempts += 1;
        if played_uci == expected {
            self.correct_attempts += 1;
            self.streak += 1;
            self.ply_index += 1;
            let completed = self.ply_index >= line.moves.len();
            let next_hint = line.moves.get(self.ply_index).cloned();
            Some(DrillFeedback::Correct {
                next_hint,
                completed,
            })
        } else {
            self.streak = 0;
            Some(DrillFeedback::Incorrect { expected })
        }
    }

    pub fn reset_line(&mut self, index: usize) {
        if index < self.lines.len() {
            self.active_index = index;
            self.ply_index = 0;
        }
    }

    pub fn recall_percent(&self) -> f64 {
        if self.total_attempts == 0 {
            0.0
        } else {
            f64::from(self.correct_attempts) * 100.0 / f64::from(self.total_attempts)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drills_repertoire_line_and_tracks_streak() {
        let mut trainer = RepertoireTrainer::with_defaults();
        assert_eq!(
            trainer.check_move("e2e4"),
            Some(DrillFeedback::Correct {
                next_hint: Some("e7e5".into()),
                completed: false
            })
        );
        assert_eq!(
            trainer.check_move("c7c5"),
            Some(DrillFeedback::Incorrect {
                expected: "e7e5".into()
            })
        );
        assert_eq!(trainer.streak, 0);
        assert!((trainer.recall_percent() - 50.0).abs() < 0.01);
    }
}
