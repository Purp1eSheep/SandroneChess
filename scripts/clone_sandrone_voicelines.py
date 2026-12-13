#!/usr/bin/env python3
"""Clone Sandrone's official Chinese voice (CV: 洪海天) into custom coaching MP3s using F5-TTS."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import soundfile as sf
import torch
import torchaudio
import zhconv
from f5_tts.api import F5TTS


def _soundfile_torchaudio_load(
    uri,
    frame_offset=0,
    num_frames=-1,
    normalize=True,
    channels_first=True,
    format=None,
    buffer_size=4096,
    backend=None,
):
    data, sr = sf.read(str(uri), dtype="float32", always_2d=True)
    if frame_offset:
        data = data[frame_offset:]
    if num_frames is not None and num_frames > 0:
        data = data[:num_frames]
    tensor = torch.from_numpy(data.T.copy() if channels_first else data.copy())
    return tensor, sr


torchaudio.load = _soundfile_torchaudio_load

REPO_ROOT = Path(__file__).resolve().parent.parent
SANDRONE_RS = REPO_ROOT / "src" / "persona" / "sandrone.rs"

def _resolve_ref_wav(filename: str) -> Path:
    repo_ref = REPO_ROOT / "assets" / "refs" / filename
    if repo_ref.is_file():
        return repo_ref
    return Path("/tmp/sandrone_refs") / filename


DEFAULT_REFS = {
    "neutral": (
        _resolve_ref_wav("linchpin.wav"),
        "挺好的，冰元素很实用。不用烦心大量计算后机体过热的问题了。",
        "VO ZH Sandrone About the Stellar Linchpin.ogg",
    ),
    "pleased": (
        _resolve_ref_wav("piano.wav"),
        "我喜欢音乐，自学过很多乐器。你不信？哈，要是哪里有钢琴的话，我让你见识见识。",
        "VO ZH Sandrone Chat - Piano.ogg",
    ),
    "annoyed": (
        _resolve_ref_wav("good_night.wav"),
        "你去睡吧。我要趁晚上安静没人打扰的时候搞些研究。我没有作息不规律！",
        "VO ZH Sandrone Good Night.ogg",
    ),
}

LINE_MOOD_MAP = {
    "greeting": "neutral",
    "encouraged_best": "pleased",
    "encouraged_best_2": "pleased",
    "encouraged_good": "pleased",
    "encouraged_good_2": "pleased",
    "encouraged_good_3": "pleased",
    "encouraged_castle": "pleased",
    "encouraged_capture": "pleased",
    "encouraged_check": "pleased",
    "discouraged_inaccuracy": "annoyed",
    "discouraged_inaccuracy_2": "annoyed",
    "discouraged_mistake": "annoyed",
    "discouraged_mistake_2": "annoyed",
    "discouraged_blunder": "annoyed",
    "discouraged_blunder_2": "annoyed",
    "discouraged_missed_mate": "annoyed",
    "discouraged_allowed_mate": "annoyed",
    "retry_move": "neutral",
    "play_anyway": "annoyed",
    "hint": "neutral",
    "thinking_1": "neutral",
    "thinking_2": "neutral",
    "win": "pleased",
    "loss": "annoyed",
    "draw": "neutral",
}


def load_lines_from_rust() -> list[tuple[str, str]]:
    """Read all voiceline IDs and Traditional Chinese lines from src/persona/sandrone.rs."""
    src = SANDRONE_RS.read_text(encoding="utf-8")
    pattern = re.compile(r'"([a-z0-9_]+)"\s*=>\s*"([^"]+)"')
    lines = [(k, v) for k, v in pattern.findall(src) if k in LINE_MOOD_MAP]
    if len(lines) != len(LINE_MOOD_MAP):
        found = {k for k, _ in lines}
        missing = sorted(set(LINE_MOOD_MAP) - found)
        raise RuntimeError(f"Missing voicelines in {SANDRONE_RS}: {missing}")
    return lines


def normalize_for_f5(text: str) -> str:
    """Convert Traditional Chinese to Simplified Chinese with clean pauses for F5-TTS."""
    simplified = zhconv.convert(text, "zh-cn")
    simplified = simplified.replace("……", "，").replace("…", "，")
    simplified = simplified.replace("「", "").replace("」", "")
    simplified = simplified.replace("法洁欧", "法杰欧")
    return simplified


def probe_mp3(mp3_path: Path) -> dict[str, object]:
    """Inspect MP3 duration, volume stats, size, and SHA-256."""
    dur_raw = subprocess.check_output(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            str(mp3_path),
        ],
        text=True,
    ).strip()
    vol_proc = subprocess.run(
        ["ffmpeg", "-hide_banner", "-i", str(mp3_path), "-af", "volumedetect", "-f", "null", "-"],
        capture_output=True,
        text=True,
        check=True,
    )
    mean_db = None
    max_db = None
    for line in vol_proc.stderr.splitlines():
        if "mean_volume:" in line:
            mean_db = line.split("mean_volume:", 1)[1].strip()
        elif "max_volume:" in line:
            max_db = line.split("max_volume:", 1)[1].strip()
    data = mp3_path.read_bytes()
    return {
        "bytes": len(data),
        "duration_sec": round(float(dur_raw), 3),
        "mean_volume": mean_db,
        "max_volume": max_db,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def resolve_cached_f5_paths() -> tuple[str, str | None]:
    """Locate cached F5TTS_v1_Base checkpoint and Vocos vocoder for offline synthesis."""
    hf_hub = Path.home() / ".cache" / "huggingface" / "hub"
    ckpts = sorted((hf_hub / "models--SWivid--F5-TTS" / "snapshots").glob("*/F5TTS_v1_Base/model_1250000.safetensors"))
    vocoders = sorted((hf_hub / "models--charactr--vocos-mel-24khz" / "snapshots").glob("*"))
    ckpt_file = str(ckpts[-1]) if ckpts else ""
    vocoder_dir = str(vocoders[-1]) if vocoders and (vocoders[-1] / "pytorch_model.bin").is_file() else None
    return ckpt_file, vocoder_dir


def run_daemon(tts: F5TTS, default_nfe_step: int) -> None:
    """Serve live JSON-line synthesis requests on stdin/stdout using the warm F5-TTS model."""
    print(json.dumps({"ready": True}), flush=True)
    for raw_line in sys.stdin:
        raw_line = raw_line.strip()
        if not raw_line:
            continue
        try:
            req = json.loads(raw_line)
            if req.get("quit"):
                break
            text = str(req["text"])
            mood = str(req.get("mood", "neutral"))
            if mood not in DEFAULT_REFS:
                mood = "neutral"
            out_path = Path(req["out"])
            nfe_step = int(req.get("nfe_step", default_nfe_step))
            speed = float(req.get("speed", 1.05))
            ref_wav, ref_text, _wiki_file = DEFAULT_REFS[mood]
            gen_text = normalize_for_f5(text)
            wav, sr, _spec = tts.infer(
                ref_file=str(ref_wav),
                ref_text=ref_text,
                gen_text=gen_text,
                nfe_step=nfe_step,
                speed=speed,
                seed=42,
            )
            out_path.parent.mkdir(parents=True, exist_ok=True)
            sf.write(str(out_path), wav, sr, subtype="PCM_16")
            print(json.dumps({"ok": True, "out": str(out_path)}), flush=True)
        except Exception as exc:
            print(json.dumps({"ok": False, "error": str(exc)}), flush=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir", type=Path, default=REPO_ROOT / "assets" / "audio")
    parser.add_argument("--manifest", type=Path, default=Path("/tmp/sandrone_voicelines_manifest.json"))
    parser.add_argument("--only", type=str, default=None)
    parser.add_argument("--missing-only", action="store_true")
    parser.add_argument("--daemon", action="store_true")
    parser.add_argument("--nfe-step", type=int, default=16)
    parser.add_argument("--threads", type=int, default=8)
    args = parser.parse_args()

    for mood, (wav_path, _ref_text, _wiki_file) in DEFAULT_REFS.items():
        if not wav_path.is_file():
            raise FileNotFoundError(f"Missing reference WAV for {mood}: {wav_path}")

    torch.set_num_threads(args.threads)

    t0 = time.monotonic()
    ckpt_file, vocoder_local_path = resolve_cached_f5_paths()
    tts = F5TTS(
        model="F5TTS_v1_Base",
        ckpt_file=ckpt_file,
        vocoder_local_path=vocoder_local_path,
        device="cpu",
    )

    if args.daemon:
        run_daemon(tts, args.nfe_step)
        return

    args.out_dir.mkdir(parents=True, exist_ok=True)
    print(f"Loaded F5TTS_v1_Base on CPU in {time.monotonic() - t0:.2f}s", flush=True)

    lines = load_lines_from_rust()
    if args.only:
        lines = [(k, v) for k, v in lines if k == args.only]
        if not lines:
            raise ValueError(f"Unknown voiceline id: {args.only}")
    elif args.missing_only:
        lines = [
            (k, v)
            for k, v in lines
            if not ((args.out_dir / f"{k}.mp3").is_file() and (args.out_dir / f"{k}.mp3").stat().st_size > 0)
        ]
        if not lines:
            print("All voiceline MP3s already exist; nothing to synthesize.", flush=True)
            return

    manifest: dict[str, object] = {
        "model": "F5TTS_v1_Base",
        "device": "cpu",
        "nfe_step": args.nfe_step,
        "items": [],
    }

    with tempfile.TemporaryDirectory() as tmpdir:
        tmp_path = Path(tmpdir)
        for line_id, zh_tw_text in lines:
            mood = LINE_MOOD_MAP[line_id]
            ref_wav, ref_text, wiki_file = DEFAULT_REFS[mood]
            gen_text = normalize_for_f5(zh_tw_text)
            wav_out = tmp_path / f"{line_id}.wav"
            mp3_out = args.out_dir / f"{line_id}.mp3"

            step_t0 = time.monotonic()
            wav, sr, _spec = tts.infer(
                ref_file=str(ref_wav),
                ref_text=ref_text,
                gen_text=gen_text,
                nfe_step=args.nfe_step,
                speed=1.0,
                seed=42,
            )
            sf.write(str(wav_out), wav, sr)
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-v",
                    "error",
                    "-i",
                    str(wav_out),
                    "-c:a",
                    "libmp3lame",
                    "-b:a",
                    "128k",
                    str(mp3_out),
                ],
                check=True,
            )
            stats = probe_mp3(mp3_out)
            elapsed = round(time.monotonic() - step_t0, 2)
            item = {
                "id": line_id,
                "mood": mood,
                "reference_wiki_file": wiki_file,
                "reference_text": ref_text,
                "ui_text_zh_tw": zh_tw_text,
                "synth_text_zh_cn": gen_text,
                "synth_elapsed_sec": elapsed,
                **stats,
            }
            manifest["items"].append(item)
            print(
                f"[{line_id}] {stats['duration_sec']}s {stats['mean_volume']} ({elapsed}s) <- {wiki_file}",
                flush=True,
            )

    args.manifest.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Wrote manifest to {args.manifest}", flush=True)


if __name__ == "__main__":
    main()
