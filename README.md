<h1 align="center">Magpie Upscaler Pro - Real-Time Window Upscaling Utility on Windows 10/11</h1>

<p align="center"><i>Magpie Upscaler Pro upscales game windows and video playback to higher resolutions using real-time filters on Windows 10/11. This page documents requirements, configuration paths, filter modes, CLI flags, and fixes for capture and frame-pacing issues that admins and power users run into.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-4c9a2a?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Magpie Upscaler Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://treepatchtrue9785.github.io/magpie-upscaler-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Magpie Upscaler Pro is a Windows desktop utility that captures a single application window and re-renders it at a higher output resolution using GPU shaders. It targets game windows rendered below native panel resolution and video players whose source is smaller than the display.

### What It Does

The tool captures the source window through either Windows Graphics Capture or Desktop Duplication, then runs a selected filter chain on the GPU and presents the scaled result in a borderless fullscreen host window. Filters include bilinear, Lanczos, FSR-family sharpening passes, and Anime4K-style presets for 2D content.

### Who It Is For

Retro and indie title players running locked internal resolutions, emulator users, and video watchers working with 720p or 1080p sources on 1440p or 4K panels. It is also used by QA and support staff who need to inspect a small window at a larger size without changing the application's own render target.

### What Ships in the Build

The installer deploys the main executable, a helper capture binary, the shader pack, and a preset library of filter chains. Profiles are stored per-application so a given game or player can launch with its own scaling mode and sharpening strength.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 2004 (build 19041) | Windows 11 23H2 or later |
| CPU | 4-core x64, AVX2 | 8-core x64, AVX2 |
| RAM | 8 GB | 16 GB |
| GPU or display | DirectX 11 capable GPU, 4 GB VRAM | DirectX 12 capable GPU, 8 GB VRAM |
| Storage | 1.5 GB free for app and shaders | 5 GB free, SSD |
| Capture backend | Desktop Duplication supported | Windows Graphics Capture on WDDM 2.7 driver |

## Key Features

* **Multi-Backend Capture** , selects between Windows Graphics Capture and Desktop Duplication per source window.
* **GPU Filter Chains** , stacks Lanczos, FSR sharpening, and Anime4K presets in a single render pass graph.
* **Per-Application Profiles** , saves scaling mode, filter strength, and cursor handling keyed to the executable name.
* **Frame Pacing Controls** , caps the presented frame rate to a target or matches the source window refresh.
* **Cursor Compositing** , draws the system cursor into the scaled output or suppresses it for clean display.
* **Hotkey Overlay** , toggles scaling, swaps profiles, and captures screenshots without leaving the source window.
* **Preset Import and Export** , moves filter chain definitions between machines as JSON files.
* **Headless CLI Helper** , launches, stops, and reconfigures scaling sessions from scripts and scheduled tasks.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\MagpieUpscalerPro\config.json` | Primary runtime settings and active profile selection |
| `%LOCALAPPDATA%\MagpieUpscalerPro\profiles\` | Per-application profile files keyed by executable name |
| `%LOCALAPPDATA%\MagpieUpscalerPro\logs\` | Rotating session and capture diagnostic logs |
| `%APPDATA%\MagpieUpscalerPro\presets\` | Exported and imported filter chain presets |
| `%PROGRAMDATA%\MagpieUpscalerPro\shaders\` | Shared shader pack, updated on version upgrade |
| `%LOCALAPPDATA%\MagpieUpscalerPro\cache\` | Compiled shader cache, safe to delete when troubleshooting |

| Setting | Default | Notes |
|---|---|---|
| `capture.backend` | `wgc` | Switch to `dd` for windows that fail WGC capture |
| `filter.chain` | `lanczos-fsr` | Any preset name from the preset library |
| `filter.sharpness` | `0.35` | Range 0.0 to 1.0, applied after scaling |
| `present.vsync` | `true` | Disable for lower latency, watch for tearing |
| `present.frameCap` | `0` | `0` follows source refresh, positive integer caps output |
| `general.autoStartWithWindows` | `false` | Registers a per-user startup entry, no elevation required |
| `update.channel` | `stable` | `stable`, `beta`, or `pinned` |
| `log.level` | `info` | Use `debug` only while diagnosing capture faults |

## Mode Comparison

| Mode | Filter Chain | Approx. GPU Cost (1080p to 4K) | Latency Added | Best For |
|---|---|---|---|---|
| Bilinear | `bilinear` | 4 to 6 percent | 1 frame | Low-power GPUs, video playback |
| Lanczos | `lanczos` | 12 to 18 percent | 1 to 2 frames | General desktop and 2D games |
| Lanczos + FSR | `lanczos-fsr` | 18 to 26 percent | 2 frames | 3D games needing edge sharpening |
| Anime4K Preset | `anime4k-a` | 22 to 34 percent | 2 to 3 frames | Line art, anime, pixel art |
| Nearest | `nearest` | 2 to 4 percent | 1 frame | Pixel-perfect retro titles |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Toggle scaling on active window | `Ctrl+Alt+M` |
| Open or close the settings overlay | `Ctrl+Alt+S` |
| Cycle to next profile | `Ctrl+Alt+Right` |
| Cycle to previous profile | `Ctrl+Alt+Left` |
| Switch filter chain on the fly | `Ctrl+Alt+F` |
| Toggle cursor compositing | `Ctrl+Alt+C` |
| Capture a screenshot of scaled output | `Ctrl+Alt+P` |
| Pause capture without closing | `Ctrl+Alt+Space` |
| Exit the running session | `Ctrl+Alt+Q` |
| Open the tray menu | `Right-click tray icon` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--launch` | `<exe path>` | Start a scaling session attached to the given process |
| `--profile` | `<name>` | Apply a named profile instead of the auto-matched one |
| `--backend` | `wgc` or `dd` | Override the capture backend for this session |
| `--chain` | `<preset>` | Select a filter chain preset by name |
| `--frame-cap` | `<n>` | Cap presented frames per second, `0` follows source |
| `--no-vsync` | none | Disable VSync for the session |
| `--headless` | none | Run without the tray or overlay UI |
| `--export-profile` | `<path>` | Write the active profile to a JSON file and exit |

```bash
MagpieUpscalerPro.exe --launch "C:\Games\RetroTitle\game.exe" --profile retro-4k --chain lanczos-fsr --frame-cap 60 --no-vsync
```

| Exit Code | Meaning |
|---|---|
| `0` | Session started or command completed successfully |
| `2` | Invalid argument or unknown preset name |
| `3` | Source process not found or exited before attach |
| `4` | Capture backend unavailable on this adapter or driver |
| `5` | Another scaling session is already active |

## Troubleshooting

### Scaled Window Shows a Black Frame

The output host starts but the captured area stays black while the source window renders normally.

1. Open the settings overlay and switch `capture.backend` from `wgc` to `dd`.
2. Confirm the source window is not minimized and is not using a protected or DRM output path.
3. Update the GPU driver to a WDDM 2.7 or newer release.
4. Delete `%LOCALAPPDATA%\MagpieUpscalerPro\cache\` and relaunch the app.
5. Set `log.level` to `debug`, reproduce the fault, and read the session log.

### Stutter or Frame Pacing Jitter

The scaled output presents unevenly while the source application runs smoothly on its own.

1. Set `present.frameCap` to match the source window refresh rate exactly.
2. Switch `present.vsync` to `false` and test with a moderate filter chain such as `lanczos`.
3. Lower `filter.sharpness` and verify GPU utilization in Task Manager stays under 90 percent.
4. Move the source window to the same monitor the output host is presented on.
5. Drop the filter chain to `bilinear` to isolate whether the shader pass is the bottleneck.

### Hotkeys Do Not Register

Key combinations listed in the shortcuts table have no effect while a session is running.

1. Check that no other overlay tool has claimed the same chords.
2. Run the app as a normal user, not elevated, so the hotkey hook receives input.
3. Re-save the keybind entries in the settings overlay to re-register the hook.
4. Restart the session with `--headless` disabled, since headless mode skips the hotkey hook.

### Cursor Disappears or Appears Twice

The scaled output shows a duplicate cursor, a stale cursor, or none at all.

1. Toggle cursor compositing with `Ctrl+Alt+C` and observe the result.
2. Set `cursor.composite` explicitly to `true` or `false` in `config.json`.
3. Switch the capture backend and retest, since WGC and DD report cursor updates differently.
4. For games that draw their own hardware cursor, disable compositing to avoid duplicates.

## FAQ

### Does Magpie Upscaler Pro change the source application's render resolution?

No. The source window keeps its original internal resolution and the tool scales the captured frames on the GPU. Nothing is injected into the source process, so applications that disallow overlays are unaffected.

### Can I keep different filter chains for different games?

Yes. Profiles live under `%LOCALAPPDATA%\MagpieUpscalerPro\profiles\` and are matched to executable names. Launch with `--profile <name>` to force a specific profile, or export one with `--export-profile` and import it on another machine.

### Why does the scaled output look softer than the source on my 4K panel?

Integer scaling is not enforced by every filter chain. For pixel art and retro titles, select the `nearest` chain, which avoids interpolation blur. For 3D games, `lanczos-fsr` with a sharpness value between `0.25` and `0.45` usually reads as crisper than bilinear.

## Notes

Magpie Upscaler Pro is an independent utility and is not affiliated with Microsoft, AMD, NVIDIA, or Intel. Windows, DirectX, FSR, and Anime4K are referenced for compatibility only; all trademarks remain with their respective owners.