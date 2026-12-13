use super::catalog::embedded_mp3;
use super::sfx::{SFX_SAMPLE_RATE, SfxKind, synthesize_sfx};
use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::io::Cursor;
use std::sync::Arc;

#[derive(Clone)]
enum LastAudio {
    Embedded(String),
    Bytes(Arc<[u8]>),
}

/// Native audio player for Sandrone's Mandarin voicelines and tactile board SFX.
/// Gracefully degrades to silent mode if no audio hardware is available.
pub struct VoicePlayer {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    current_sink: Option<Sink>,
    muted: bool,
    sfx_enabled: bool,
    volume: f32,
    last_audio: Option<LastAudio>,
}

impl VoicePlayer {
    pub fn new(muted_by_default: bool) -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            handle,
            current_sink: None,
            muted: muted_by_default,
            sfx_enabled: !muted_by_default,
            volume: 0.85,
            last_audio: None,
        }
    }

    pub fn is_available(&self) -> bool {
        self.handle.is_some()
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn is_sfx_enabled(&self) -> bool {
        self.sfx_enabled
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_speaking(&self) -> bool {
        !self.muted && self.current_sink.as_ref().is_some_and(|s| !s.empty())
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if muted && let Some(sink) = self.current_sink.take() {
            sink.stop();
        }
    }

    pub fn set_sfx_enabled(&mut self, enabled: bool) {
        self.sfx_enabled = enabled;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(sink) = &self.current_sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn play(&mut self, id: &str) {
        self.last_audio = Some(LastAudio::Embedded(id.to_owned()));
        if self.muted {
            return;
        }
        let Some(bytes) = embedded_mp3(id) else {
            return;
        };
        self.play_encoded_slice(bytes);
    }

    pub fn play_bytes(&mut self, bytes: Arc<[u8]>) {
        self.last_audio = Some(LastAudio::Bytes(Arc::clone(&bytes)));
        if self.muted {
            return;
        }
        self.play_encoded_slice(&bytes);
    }

    pub fn replay_last(&mut self) {
        let Some(last) = self.last_audio.clone() else {
            return;
        };
        let was_muted = self.muted;
        if was_muted {
            self.muted = false;
        }
        match last {
            LastAudio::Embedded(id) => self.play(&id),
            LastAudio::Bytes(bytes) => self.play_bytes(bytes),
        }
        if was_muted {
            self.muted = true;
        }
    }

    /// Play a tactile board/game SFX on an independent detached sink without interrupting voice.
    pub fn play_sfx(&self, kind: SfxKind) {
        if self.muted || !self.sfx_enabled {
            return;
        }
        let Some(handle) = &self.handle else {
            return;
        };
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };
        let samples = synthesize_sfx(kind);
        sink.set_volume((self.volume * 0.65).clamp(0.0, 1.0));
        sink.append(SamplesBuffer::new(1, SFX_SAMPLE_RATE, samples));
        sink.detach();
    }

    fn play_encoded_slice(&mut self, bytes: &[u8]) {
        let Some(handle) = &self.handle else {
            return;
        };
        if let Some(prev) = self.current_sink.take() {
            prev.stop();
        }
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };
        sink.set_volume(self.volume);

        if bytes.starts_with(b"RIFF")
            && let Some((channels, sample_rate, samples)) = decode_pcm_wav_samples(bytes)
        {
            sink.append(SamplesBuffer::new(channels, sample_rate, samples));
            self.current_sink = Some(sink);
            return;
        }

        let owned = bytes.to_vec();
        if let Ok(source) = Decoder::new(Cursor::new(owned)) {
            sink.append(source);
            self.current_sink = Some(sink);
        }
    }
}

/// Pure-Rust RIFF/WAVE PCM (16-bit int / 32-bit float) decoder so F5-TTS WAVs play with zero extra crates.
fn decode_pcm_wav_samples(bytes: &[u8]) -> Option<(u16, u32, Vec<f32>)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut audio_format = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start.checked_add(size)?.min(bytes.len());
        let payload = &bytes[payload_start..payload_end];

        if id == b"fmt " && payload.len() >= 16 {
            audio_format = u16::from_le_bytes([payload[0], payload[1]]);
            channels = u16::from_le_bytes([payload[2], payload[3]]);
            sample_rate = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);
        } else if id == b"data" {
            data_slice = Some(payload);
            break;
        }
        pos = payload_start + size + (size & 1);
    }

    let data = data_slice?;
    if channels == 0 || sample_rate == 0 {
        return None;
    }
    let samples = match (audio_format, bits_per_sample) {
        (1, 16) => data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| i16::from_le_bytes(*c) as f32 / 32768.0)
            .collect(),
        (3, 32) => data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect(),
        _ => return None,
    };
    Some((channels, sample_rate, samples))
}
