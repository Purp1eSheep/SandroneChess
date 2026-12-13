use crate::coach::VerdictKind;
use std::collections::{HashMap, VecDeque};

const MAX_RECENT_HISTORY: usize = 5;

/// Coordinates voiceline variant rotation and speech pacing so Sandrone never sounds repetitive.
#[derive(Debug, Default)]
pub struct VoiceDirector {
    recent_ids: VecDeque<String>,
    routine_encouraged_streak: u32,
    pool_cursor: HashMap<&'static str, usize>,
}

impl VoiceDirector {
    pub fn reset_streak(&mut self) {
        self.routine_encouraged_streak = 0;
    }

    /// Pick a non-repeating variant for `base_id`, rotating through its variant pool.
    pub fn pick_variant(&mut self, base_id: &str) -> &'static str {
        let pool = variant_pool(base_id);
        let len = pool.len();
        let start = *self.pool_cursor.get(pool[0]).unwrap_or(&0) % len;

        let mut chosen_idx = start;
        if len > 1 {
            for offset in 0..len {
                let idx = (start + offset) % len;
                let candidate = pool[idx];
                if self.recent_ids.back().map(String::as_str) != Some(candidate)
                    && !self.recent_ids.iter().rev().take(2).any(|r| r == candidate)
                {
                    chosen_idx = idx;
                    break;
                }
            }
        }

        let chosen = pool[chosen_idx];
        self.pool_cursor.insert(pool[0], (chosen_idx + 1) % len);
        self.record_played(chosen);
        chosen
    }

    /// Decide the varied voiceline ID and whether Sandrone should speak aloud for a move.
    ///
    /// Discouraged moves and tactical events (check, castle, promotion, key capture) always speak.
    /// Routine solid moves speak on the 1st move and then every 3rd consecutive routine move.
    pub fn decide_move_speech(
        &mut self,
        base_id: &str,
        verdict: VerdictKind,
        is_tactical_event: bool,
    ) -> (&'static str, bool) {
        let variant = self.pick_variant(base_id);
        match verdict {
            VerdictKind::Discouraged => {
                self.routine_encouraged_streak = 0;
                (variant, true)
            }
            VerdictKind::Encouraged if is_tactical_event => {
                self.routine_encouraged_streak = 0;
                (variant, true)
            }
            VerdictKind::Encouraged => {
                let should_speak =
                    self.routine_encouraged_streak == 0 || self.routine_encouraged_streak.is_multiple_of(3);
                self.routine_encouraged_streak = self.routine_encouraged_streak.saturating_add(1);
                (variant, should_speak)
            }
        }
    }

    fn record_played(&mut self, id: &str) {
        self.recent_ids.push_back(id.to_owned());
        while self.recent_ids.len() > MAX_RECENT_HISTORY {
            self.recent_ids.pop_front();
        }
    }
}

fn variant_pool(base_id: &str) -> &'static [&'static str] {
    match base_id {
        "encouraged_best" => &["encouraged_best", "encouraged_best_2"],
        "encouraged_good" => &["encouraged_good", "encouraged_good_2", "encouraged_good_3"],
        "discouraged_inaccuracy" => &["discouraged_inaccuracy", "discouraged_inaccuracy_2"],
        "discouraged_mistake" => &["discouraged_mistake", "discouraged_mistake_2"],
        "discouraged_blunder" => &["discouraged_blunder", "discouraged_blunder_2"],
        "thinking" | "thinking_1" | "thinking_2" => &["thinking_1", "thinking_2"],
        "greeting" => &["greeting"],
        "encouraged_castle" => &["encouraged_castle"],
        "encouraged_capture" => &["encouraged_capture"],
        "encouraged_check" => &["encouraged_check"],
        "discouraged_missed_mate" => &["discouraged_missed_mate"],
        "discouraged_allowed_mate" => &["discouraged_allowed_mate"],
        "retry_move" => &["retry_move"],
        "play_anyway" => &["play_anyway"],
        "hint" => &["hint"],
        "win" => &["win"],
        "loss" => &["loss"],
        "draw" => &["draw"],
        _ => &["greeting"],
    }
}
