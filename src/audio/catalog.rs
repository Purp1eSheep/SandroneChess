/// Embedded Sandrone cloned Mandarin voiceline MP3 bytes by event ID.
pub fn embedded_mp3(id: &str) -> Option<&'static [u8]> {
    match id {
        "greeting" => Some(include_bytes!("../../assets/audio/greeting.mp3")),
        "encouraged_best" => Some(include_bytes!("../../assets/audio/encouraged_best.mp3")),
        "encouraged_best_2" => Some(include_bytes!("../../assets/audio/encouraged_best_2.mp3")),
        "encouraged_good" => Some(include_bytes!("../../assets/audio/encouraged_good.mp3")),
        "encouraged_good_2" => Some(include_bytes!("../../assets/audio/encouraged_good_2.mp3")),
        "encouraged_good_3" => Some(include_bytes!("../../assets/audio/encouraged_good_3.mp3")),
        "encouraged_castle" => Some(include_bytes!("../../assets/audio/encouraged_castle.mp3")),
        "encouraged_capture" => Some(include_bytes!("../../assets/audio/encouraged_capture.mp3")),
        "encouraged_check" => Some(include_bytes!("../../assets/audio/encouraged_check.mp3")),
        "discouraged_inaccuracy" => {
            Some(include_bytes!("../../assets/audio/discouraged_inaccuracy.mp3"))
        }
        "discouraged_inaccuracy_2" => {
            Some(include_bytes!("../../assets/audio/discouraged_inaccuracy_2.mp3"))
        }
        "discouraged_mistake" => Some(include_bytes!("../../assets/audio/discouraged_mistake.mp3")),
        "discouraged_mistake_2" => {
            Some(include_bytes!("../../assets/audio/discouraged_mistake_2.mp3"))
        }
        "discouraged_blunder" => Some(include_bytes!("../../assets/audio/discouraged_blunder.mp3")),
        "discouraged_blunder_2" => {
            Some(include_bytes!("../../assets/audio/discouraged_blunder_2.mp3"))
        }
        "discouraged_missed_mate" => {
            Some(include_bytes!("../../assets/audio/discouraged_missed_mate.mp3"))
        }
        "discouraged_allowed_mate" => {
            Some(include_bytes!("../../assets/audio/discouraged_allowed_mate.mp3"))
        }
        "retry_move" => Some(include_bytes!("../../assets/audio/retry_move.mp3")),
        "play_anyway" => Some(include_bytes!("../../assets/audio/play_anyway.mp3")),
        "hint" => Some(include_bytes!("../../assets/audio/hint.mp3")),
        "thinking_1" => Some(include_bytes!("../../assets/audio/thinking_1.mp3")),
        "thinking_2" => Some(include_bytes!("../../assets/audio/thinking_2.mp3")),
        "win" => Some(include_bytes!("../../assets/audio/win.mp3")),
        "loss" => Some(include_bytes!("../../assets/audio/loss.mp3")),
        "draw" => Some(include_bytes!("../../assets/audio/draw.mp3")),
        _ => None,
    }
}
