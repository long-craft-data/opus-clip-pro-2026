<h1 align="center">Opus Clip Pro 2026 - AI Video Highlight Clipping for Windows 10/11</h1>

<p align="center"><i>Opus Clip Pro 2026 is a Windows desktop application that analyzes long-form video, detects highlight moments, reframes them to 9:16, and burns in captions. This page documents system requirements, settings, shortcuts, CLI flags, and fixes for editors and content teams running it on Windows 10 and 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-23a5d5?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Opus Clip Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://long-craft-data.github.io/opus-clip-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Opus Clip Pro 2026 ingests a long recording, scores candidate moments against a highlight model, and exports finished vertical clips with captions and reframing already applied. The pipeline runs locally on GPU, with cloud assist optional.

### What It Does

Loads MP4, MOV, MKV, and WAV/MP3 sources, segments the timeline into candidate beats, and scores each beat for retention potential. Selected segments are reframed to 9:16, 1:1, or 16:9 with subject tracking, then captioned via ASR and burned in or exported as SRT.

### Who It Is For

Podcast editors, course creators, streamers, and social teams who publish to TikTok, Reels, and Shorts and want a batch workflow instead of manual cutdown. It suits users who want deterministic local rendering and scriptable output.

### What Ships in the Build

The installer bundles the desktop UI, the `opusclip` CLI helper, the highlight and ASR model packs (downloaded on first run), FFmpeg binaries, and a caption template library. A portable ZIP build is also published.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x86-64, AVX2 | 8-core x86-64, AVX2 |
| RAM | 8 GB | 16 GB or more |
| GPU / display | DirectX 11 GPU, 1920x1080 | NVIDIA RTX 20-series or newer, CUDA 12, 2560x1440 |
| Storage | 10 GB free (SSD) | 50 GB free NVMe for project and cache |
| Export codec | H.264 1080p | H.264/H.265 1080p or 4K with hardware encoder |

## Key Features

* **Highlight Scoring**, ranks candidate segments by predicted retention and lets you accept or trim each before export.
* **Subject Reframing**, tracks faces and speakers to keep them centered in 9:16 and 1:1 crops.
* **Auto Captions**, transcribes speech with word-level timestamps, applies templates, and burns captions in.
* **Batch Export**, queues multiple sources and renders clip sets in one pass to a chosen output folder.
* **Speaker Detection**, labels active speakers and switches framing when the speaker changes.
* **SRT Sidecar Export**, writes subtitle files alongside video for platforms that accept external captions.
* **CLI Automation**, drives the same render pipeline headlessly for scheduled or scripted jobs.
* **Project Presets**, stores aspect ratio, caption style, and encoder settings as reusable presets.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\OpusClipPro\config.json` | Per-user application settings and preset references |
| `%LOCALAPPDATA%\OpusClipPro\cache\` | Thumbnail, waveform, and proxy cache (safe to clear) |
| `%APPDATA%\OpusClipPro\presets\` | User export and caption presets |
| `%PROGRAMDATA%\OpusClipPro\models\` | Shared highlight and ASR model packs |
| `%LOCALAPPDATA%\OpusClipPro\logs\` | Rotating application and render logs |
| `%USERPROFILE%\Videos\OpusClipPro\` | Default export destination |

| Setting | Default | Notes |
|---|---|---|
| Export destination | `%USERPROFILE%\Videos\OpusClipPro` | Accepts any writable local or mapped path |
| Default aspect ratio | 9:16 | Options: 9:16, 1:1, 16:9 |
| Hardware encoder | Auto | Set to NVENC, QSV, AMF, or CPU-only |
| Caption language | Auto-detect | Pin to a language to skip detection on batch runs |
| Update channel | Stable | Switch to Beta for pre-release builds |
| Log level | Info | Set to Debug when filing a support report |
| Start minimized to tray | Off | Enable for background batch processing |
| Telemetry | On (anonymous) | Disable in Settings, Privacy |

## Format Comparison

| Output profile | Resolution | Bitrate (target) | Relative render time | When to pick |
|---|---|---|---|---|
| Shorts 1080p (H.264) | 1080x1920 | 8 Mbps | 1.0x baseline | Default for TikTok, Reels, Shorts |
| Shorts 1080p (H.265) | 1080x1920 | 5 Mbps | 0.85x | Smaller files, hardware H.265 available |
| Square 1080p | 1080x1080 | 8 Mbps | 1.0x | Feed and grid placements |
| Landscape 4K | 3840x2160 | 35 Mbps | 3.2x | YouTube uploads and archive masters |
| Captions-only (SRT) | Source | N/A | 0.2x | Platforms that accept external captions |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Import media | `Ctrl+I` |
| Run highlight analysis | `F5` |
| Accept selected clip into queue | `Ctrl+Enter` |
| Reject selected clip | `Delete` |
| Cycle preview aspect ratio | `Ctrl+R` |
| Jump to next highlight | `Alt+Right` |
| Jump to previous highlight | `Alt+Left` |
| Toggle caption overlay | `Ctrl+Shift+C` |
| Start export queue | `Ctrl+E` |
| Open Settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--input` | `path` | Source video or audio file to process |
| `--output` | `dir` | Export directory for rendered clips |
| `--ratio` | `9:16\|1:1\|16:9` | Output aspect ratio |
| `--clips` | `int` | Maximum number of clips to emit |
| `--min-duration` | `seconds` | Discard candidate clips shorter than this |
| `--captions` | `none\|burn\|srt` | Caption handling mode |
| `--encoder` | `auto\|nvenc\|qsv\|amf\|cpu` | Hardware or software encoder selection |
| `--preset` | `name` | Load a saved export preset |
| `--headless` | (no value) | Run without the UI, log to stdout |

```bash
opusclip --input "D:\raw\episode42.mp4" --output "D:\out" --ratio 9:16 --clips 8 --captions burn --encoder nvenc --headless
```

| Exit Code | Meaning |
|---|---|
| 0 | Completed, all clips written |
| 2 | Invalid arguments or unreadable input |
| 3 | GPU encoding unavailable, fell back to CPU or aborted per config |
| 4 | Model pack missing or failed integrity check |
| 5 | Output path not writable |

## Troubleshooting

### Analysis stalls at 0 percent or GPU not detected

Progress bar sits at 0 percent and the status reads "initializing engine".

1. Open Settings, Encoder and confirm the detected GPU model is listed.
2. Update the NVIDIA or AMD driver to the current branch, then relaunch.
3. Verify the model pack under `%PROGRAMDATA%\OpusClipPro\models\` finished downloading.
4. Temporarily set Hardware encoder to CPU-only to confirm the rest of the pipeline runs.
5. If CPU-only works, force `--encoder nvenc` or `--encoder amf` in a CLI test to isolate the encoder layer.

### Captions drift out of sync on long recordings

Word timings gradually desync when the source has variable frame rate.

1. Remux the source to constant frame rate before import, e.g. `ffmpeg -i in.mp4 -vsync cfr -r 30 out.mp4`.
2. In Settings, Captions, set Caption language explicitly instead of Auto-detect.
3. Re-run analysis with `F5` rather than reusing the cached transcript under `cache\`.
4. Export as `--captions srt` to inspect timing before burning in.

### Export fails with exit code 5

Render completes analysis but aborts at write time.

1. Confirm the output folder is on a local disk, not a disconnected mapped drive.
2. Check free space: exports require roughly 3x the estimated clip size in headroom.
3. Clear `%LOCALAPPDATA%\OpusClipPro\cache\` to rule out a corrupt proxy file.
4. Retry with `--output` pointed at `%USERPROFILE%\Videos\OpusClipPro`.

### Tray icon missing after start-minimized

App runs but no tray icon appears to restore the window.

1. Open Task Manager and end all `OpusClipPro.exe` processes.
2. In `config.json`, set `"start_minimized": false`.
3. Relaunch, confirm the window appears, then re-enable the setting from Settings.
4. If it recurs, set Log level to Debug and check the last log in `logs\`.

## FAQ

### Can I process a batch overnight without leaving the UI open?

Yes. Configure a queued job, enable Start minimized to tray, and run the `opusclip` CLI with `--headless` from Task Scheduler. The CLI uses the same model packs and presets as the desktop app.

### Do my videos leave the machine during analysis?

Local rendering and ASR run on-device by default. Cloud assist is opt-in and disabled unless you sign in and enable it in Settings. Telemetry is anonymous and separate from media processing.

### How do I keep the original framing when a subject moves out of frame?

Switch the reframe mode to Manual and keyframe the crop per clip, or lower the tracking aggressiveness in Settings, Reframing. The 16:9 profile preserves the source framing entirely.

## Notes

Opus Clip Pro 2026 is a product of its respective vendor. Windows, NVIDIA, AMD, Intel, TikTok, Instagram, and YouTube are trademarks of their owners. Settings, default paths, and CLI flags reflect the current stable build and may change between releases.