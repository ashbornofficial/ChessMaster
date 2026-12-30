//! Adaptive depth selection: saves time on forced/obvious positions and thinks
//! deeper on sharp tactical positions or close multi-move decisions.

use crate::engine::Score;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthReason {
    Base,
    ForcedMove,
    ClearBest,
    SharpPosition,
    EvalSwing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdaptivePlan {
    pub target_depth: u32,
    pub reason: DepthReason,
}

fn score_cp(score: Option<Score>) -> i32 {
    match score {
        Some(Score::Centipawns(cp)) => cp,
        Some(Score::Mate(m)) if m > 0 => 30_000 - m,
        Some(Score::Mate(m)) => -30_000 - m,
        None => 0,
    }
}

/// Choose a practical search depth given legal move count, a shallow top-2 gap,
/// and any sudden eval swing from the previous position.
pub fn choose_depth(
    base_depth: u32,
    min_depth: u32,
    max_depth: u32,
    legal_move_count: usize,
    top_scores: &[Option<Score>],
    previous_score: Option<Score>,
) -> AdaptivePlan {
    let base = base_depth.clamp(min_depth, max_depth);
    if legal_move_count <= 1 {
        return AdaptivePlan {
            target_depth: min_depth,
            reason: DepthReason::ForcedMove,
        };
    }
    if let (Some(first), Some(second)) = (top_scores.first(), top_scores.get(1)) {
        let best = score_cp(*first);
        let runner_up = score_cp(*second);
        let gap = best.saturating_sub(runner_up);
        if gap >= 350 && !matches!(first, Some(Score::Mate(_))) {
            return AdaptivePlan {
                target_depth: base.saturating_sub(3).max(min_depth),
                reason: DepthReason::ClearBest,
            };
        }
        if let Some(prev) = previous_score {
            if (best - score_cp(Some(prev))).abs() >= 120 {
                return AdaptivePlan {
                    target_depth: base.saturating_add(3).min(max_depth),
                    reason: DepthReason::EvalSwing,
                };
            }
        }
        if gap <= 40 || matches!(first, Some(Score::Mate(_))) {
            return AdaptivePlan {
                target_depth: base.saturating_add(2).min(max_depth),
                reason: DepthReason::SharpPosition,
            };
        }
    }
    AdaptivePlan {
        target_depth: base,
        reason: DepthReason::Base,
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ClockState {
    pub remaining_seconds: Option<u32>,
    pub red_alert: bool,
}

/// Apply low-time clock throttling on top of `choose_depth`.
/// Drops depth sharply under 30s / 10s so blitz practice stays responsive.
pub fn choose_depth_with_clock(
    base_depth: u32,
    min_depth: u32,
    max_depth: u32,
    legal_move_count: usize,
    top_scores: &[Option<Score>],
    previous_score: Option<Score>,
    clock: ClockState,
) -> AdaptivePlan {
    let mut plan = choose_depth(
        base_depth,
        min_depth,
        max_depth,
        legal_move_count,
        top_scores,
        previous_score,
    );
    if clock.red_alert || clock.remaining_seconds.is_some_and(|s| s <= 10) {
        plan.target_depth = min_depth;
    } else if clock.remaining_seconds.is_some_and(|s| s <= 30) {
        plan.target_depth = plan.target_depth.min(min_depth.saturating_add(2));
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_lower_depth_for_forced_and_higher_for_sharp() {
        assert_eq!(
            choose_depth(16, 10, 30, 1, &[], None),
            AdaptivePlan {
                target_depth: 10,
                reason: DepthReason::ForcedMove
            }
        );
        assert_eq!(
            choose_depth(
                16,
                10,
                30,
                25,
                &[Some(Score::Centipawns(450)), Some(Score::Centipawns(20))],
                None
            ),
            AdaptivePlan {
                target_depth: 13,
                reason: DepthReason::ClearBest
            }
        );
        assert_eq!(
            choose_depth(
                16,
                10,
                30,
                25,
                &[Some(Score::Centipawns(30)), Some(Score::Centipawns(15))],
                None
            ),
            AdaptivePlan {
                target_depth: 18,
                reason: DepthReason::SharpPosition
            }
        );
    }
}
