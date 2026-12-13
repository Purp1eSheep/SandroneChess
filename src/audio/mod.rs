//! Embedded F5-TTS voice-cloned MP3 catalog, tactile board SFX, and native `rodio` playback controller.

mod catalog;
mod player;
mod sfx;

pub use catalog::embedded_mp3;
pub use player::VoicePlayer;
pub use sfx::{SfxKind, synthesize_sfx};
