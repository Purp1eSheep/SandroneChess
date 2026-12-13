use std::f32::consts::TAU;

pub const SFX_SAMPLE_RATE: u32 = 44_100;

/// Tactile board and game lifecycle sound effects synthesized cleanly in pure Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SfxKind {
    Move,
    Capture,
    Castle,
    Check,
    Promote,
    GameStart,
    GameWin,
    GameLoss,
    GameDraw,
    Retry,
    Click,
}

/// Synthesize a mono 44.1 kHz `f32` PCM buffer for the requested sound effect.
pub fn synthesize_sfx(kind: SfxKind) -> Vec<f32> {
    match kind {
        SfxKind::Move => wood_thock(68.0, 235.0, 560.0, 58.0, 0.42, 0.16),
        SfxKind::Capture => wood_thock(85.0, 175.0, 490.0, 46.0, 0.56, 0.28),
        SfxKind::Castle => {
            let first = wood_thock(64.0, 230.0, 540.0, 60.0, 0.40, 0.15);
            let second = wood_thock(68.0, 260.0, 600.0, 58.0, 0.44, 0.16);
            concat_with_offset(&first, &second, 95.0)
        }
        SfxKind::Check => {
            let thock = wood_thock(68.0, 240.0, 560.0, 56.0, 0.38, 0.14);
            let ping = tone_env(220.0, 880.0, 1320.0, 14.0, 0.22);
            mix_buffers(&thock, &ping)
        }
        SfxKind::Promote => {
            let thock = wood_thock(64.0, 240.0, 560.0, 56.0, 0.34, 0.12);
            let c1 = tone_env(130.0, 523.25, 1046.5, 18.0, 0.22);
            let c2 = tone_env(220.0, 783.99, 1567.98, 12.0, 0.24);
            let chime = concat_with_offset(&c1, &c2, 75.0);
            mix_buffers(&thock, &chime)
        }
        SfxKind::GameStart => {
            let n1 = tone_env(140.0, 440.0, 880.0, 16.0, 0.18);
            let n2 = tone_env(240.0, 659.25, 1318.5, 11.0, 0.20);
            concat_with_offset(&n1, &n2, 85.0)
        }
        SfxKind::GameWin => {
            let n1 = tone_env(140.0, 523.25, 1046.5, 15.0, 0.18);
            let n2 = tone_env(160.0, 659.25, 1318.5, 14.0, 0.19);
            let n3 = tone_env(300.0, 783.99, 1567.98, 9.0, 0.22);
            let a = concat_with_offset(&n1, &n2, 90.0);
            concat_with_offset(&a, &n3, 180.0)
        }
        SfxKind::GameLoss => {
            let n1 = tone_env(180.0, 392.0, 588.0, 12.0, 0.18);
            let n2 = tone_env(280.0, 311.13, 466.7, 9.0, 0.20);
            concat_with_offset(&n1, &n2, 120.0)
        }
        SfxKind::GameDraw => {
            let a = tone_env(240.0, 440.0, 660.0, 10.0, 0.16);
            let b = tone_env(240.0, 554.37, 830.6, 10.0, 0.14);
            mix_buffers(&a, &b)
        }
        SfxKind::Retry | SfxKind::Click => wood_thock(42.0, 340.0, 720.0, 85.0, 0.26, 0.08),
    }
}

fn wood_thock(
    duration_ms: f32,
    base_hz: f32,
    overtone_hz: f32,
    decay: f32,
    amp: f32,
    noise_amp: f32,
) -> Vec<f32> {
    let n = ((duration_ms / 1000.0) * SFX_SAMPLE_RATE as f32).round() as usize;
    let attack_samples = (0.002 * SFX_SAMPLE_RATE as f32).max(1.0);
    let mut rng: u32 = 0x5A17_93E1;
    let mut lp = 0.0f32;
    let mut out = Vec::with_capacity(n);

    for i in 0..n {
        let t = i as f32 / SFX_SAMPLE_RATE as f32;
        let attack = (i as f32 / attack_samples).min(1.0);
        let env = (-decay * t).exp() * attack;
        let body = (TAU * base_hz * t).sin() * 0.72 + (TAU * overtone_hz * t).sin() * 0.28;

        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        let white = (rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        lp = lp * 0.68 + white * 0.32;
        let transient = lp * (-140.0 * t).exp() * noise_amp;

        let sample = (body * amp * env + transient).clamp(-0.95, 0.95);
        out.push(sample);
    }
    out
}

fn tone_env(duration_ms: f32, base_hz: f32, harmonic_hz: f32, decay: f32, amp: f32) -> Vec<f32> {
    let n = ((duration_ms / 1000.0) * SFX_SAMPLE_RATE as f32).round() as usize;
    let attack_samples = (0.005 * SFX_SAMPLE_RATE as f32).max(1.0);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SFX_SAMPLE_RATE as f32;
        let attack = (i as f32 / attack_samples).min(1.0);
        let env = (-decay * t).exp() * attack;
        let sig = (TAU * base_hz * t).sin() * 0.8 + (TAU * harmonic_hz * t).sin() * 0.2;
        out.push((sig * amp * env).clamp(-0.95, 0.95));
    }
    out
}

fn mix_buffers(a: &[f32], b: &[f32]) -> Vec<f32> {
    let len = a.len().max(b.len());
    let mut out = vec![0.0f32; len];
    for (i, v) in out.iter_mut().enumerate() {
        let sa = a.get(i).copied().unwrap_or(0.0);
        let sb = b.get(i).copied().unwrap_or(0.0);
        *v = (sa + sb).clamp(-0.95, 0.95);
    }
    out
}

fn concat_with_offset(first: &[f32], second: &[f32], offset_ms: f32) -> Vec<f32> {
    let offset = ((offset_ms / 1000.0) * SFX_SAMPLE_RATE as f32).round() as usize;
    let len = first.len().max(offset + second.len());
    let mut out = vec![0.0f32; len];
    for (i, &s) in first.iter().enumerate() {
        out[i] = (out[i] + s).clamp(-0.95, 0.95);
    }
    for (i, &s) in second.iter().enumerate() {
        out[offset + i] = (out[offset + i] + s).clamp(-0.95, 0.95);
    }
    out
}
