use serde::{Deserialize, Serialize};

/// Portrait expression states for Sandrone (木偶 桑多涅).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SandroneMood {
    #[default]
    Neutral,
    Pleased,
    Annoyed,
}

/// Complete list of all Sandrone Traditional Chinese voicelines matching `assets/audio/*.mp3`.
pub const ALL_VOICELINE_IDS: [&str; 25] = [
    "greeting",
    "encouraged_best",
    "encouraged_best_2",
    "encouraged_good",
    "encouraged_good_2",
    "encouraged_good_3",
    "encouraged_castle",
    "encouraged_capture",
    "encouraged_check",
    "discouraged_inaccuracy",
    "discouraged_inaccuracy_2",
    "discouraged_mistake",
    "discouraged_mistake_2",
    "discouraged_blunder",
    "discouraged_blunder_2",
    "discouraged_missed_mate",
    "discouraged_allowed_mate",
    "retry_move",
    "play_anyway",
    "hint",
    "thinking_1",
    "thinking_2",
    "win",
    "loss",
    "draw",
];

/// Return the voiceline IDs used while Sandrone is analyzing or preparing a detailed explanation.
pub fn thinking_voiceline_ids() -> &'static [&'static str] {
    &["thinking_1", "thinking_2"]
}

/// Return the exact Traditional Chinese dialogue text for a given voiceline ID.
pub fn line_text(id: &str) -> &'static str {
    match id {
        "greeting" => "哼，旅行者，又來煩本小姐下棋了嗎？看在你平常還算懂事的份上，法潔歐，準備棋盤。別給我丟人現眼！",
        "encouraged_best" => "唔……這步棋還算勉強入得了本小姐的眼。哼，別誤會，我才不是在誇你！",
        "encouraged_best_2" => "哼，這一步算得還真準。算你有認真在看盤面。",
        "encouraged_good" => "還算像樣的一步。看來我平時的指導沒白費嘛……哼，別得意忘形了！",
        "encouraged_good_2" => "嗯，穩健又不失章法。繼續保持這個節奏。",
        "encouraged_good_3" => "這步倒是沒出什麼差錯，勉強及格吧。",
        "encouraged_castle" => "總算懂得把國王護好了，還算有點禮儀與常識。",
        "encouraged_capture" => "不錯嘛，那個破綻你倒是看得很準。再接再厲吧，旅行者。",
        "encouraged_check" => "哼，將軍！這種壓迫感才配得上讓本小姐陪你對弈。",
        "discouraged_inaccuracy" => "哈？你這步棋是什麼荒謬可笑的下法？再仔細看看盤面，別讓本小姐替你臉紅！",
        "discouraged_inaccuracy_2" => "太草率了，旅行者。你剛才明明有更主動的下法。",
        "discouraged_mistake" => "嘖，你在發什麼呆啊！這種漏洞百出的棋也好意思走出來？法潔歐都要替你嘆氣了。",
        "discouraged_mistake_2" => "哎呀，這麼明顯的漏洞你都沒看見嗎？真是讓我頭疼。",
        "discouraged_blunder" => "喂！你到底有沒有在看棋盤啊！白白送子簡直不可理喻，快給本小姐收回去重走！",
        "discouraged_blunder_2" => "停下！這步簡直是在把勝利拱手讓人，快給我重走！",
        "discouraged_missed_mate" => "笨蛋嗎你！明明有直接將殺的機會竟然視而不見，本小姐的耐心可是有限的！",
        "discouraged_allowed_mate" => "哈？！你把防線整個送給對手了！再這樣胡鬧，我可要讓法潔歐把你扔出去了！",
        "retry_move" => "哼，知錯能改還不算太無可救藥。喏，本小姐指給你的那條路，看清楚再走！",
        "play_anyway" => "執迷不悟是吧？隨便你！等一下輸了可別哭著來求本小姐救場！",
        "hint" => "真是拿你沒辦法……法潔歐，把最佳路線標出來。就幫你這一次，下不為例！",
        "thinking_1" => "唔……讓我跟法潔歐仔細推演一下你這步到底錯在哪裡。",
        "thinking_2" => "安靜點，本小姐正在拆解這步棋的破綻，馬上告訴你。",
        "win" => "哼，幹得還不錯嘛，旅行者。勉為其難允許你得意一下……下次也只能找本小姐下棋，聽見沒有？",
        "loss" => "嘖，看你輸得這麼慘真是麻煩死了……別垂頭喪氣的，再來一局，本小姐會盯著你的！",
        "draw" => "和棋嗎？哼，雖然不算贏，但也沒有丟了本小姐的顏面。歇口氣再繼續吧。",
        _ => "哼，專心看棋盤，旅行者。",
    }
}
