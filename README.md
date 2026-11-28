<h1 align="center">Phase One Capture Pro 16 - Professional Tethered Capture Suite on Windows 10/11</h1>

<p align="center"><i>A workstation-grade application for studio, product, and architectural photographers who tether cameras to a Windows desktop. This page documents system requirements, configuration paths, comparison of capture modes, keyboard shortcuts, command-line flags, and known troubleshooting steps for Capture Pro 16.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Phase One Capture Pro 16 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://westping6495.github.io/phase-one-capture-pro-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Capture Pro 16 is the desktop tethering and RAW processing environment for Phase One digital backs and a broad set of third-party DSLR and mirrorless bodies on Windows. It separates capture, session management, and output processing into discrete workspaces.

### What It Does

Connects a camera over USB 3 or tethered Ethernet, writes each frame directly into a session folder, applies non-destructive color and tone adjustments in the RAW pipeline, and exports processed deliverables to TIFF, JPEG, or PSD at the client's required profile.

### Who It Is For

Studio and product photographers running live-view sessions with an art director on a second monitor, digital techs managing multi-hour shoots with hundreds of frames, and post operators who need a deterministic RAW-to-export path without leaving the capture application.

### What Ships in the Build

The installer provisions the capture binary, the RAW processing engine, a session database service, a color-editor plugin host, and a headless CLI helper. A camera tether driver pack for supported Phase One backs is bundled separately in the drivers subfolder.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Intel Core i5-8400 / Ryzen 5 2600 | Intel Core i7-12700 / Ryzen 7 5800X |
| RAM | 16 GB | 32 GB or higher |
| GPU / Display | DirectX 11 GPU, 1920x1080 | DirectX 12 GPU, 2560x1440, 10-bit panel |
| Storage | 40 GB free SSD | 500 GB NVMe scratch + separate export volume |
| Camera Interface | USB 3.0 host controller | USB 3.2 Gen 2 or dedicated GigE tether NIC |

## Key Features

* **Live View Tethering** , streams camera preview to the desktop at up to 60 fps with focus peaking and grid overlays.
* **Session Capture** , writes each frame into a timestamped session folder with sidecar metadata and capture rating.
* **RAW Color Editor** , applies white balance, curves, and LCC corrections non-destructively before export.
* **Variant Stacking** , stores multiple processing variants of one RAW file and exports them independently.
* **Next Capture Naming** , drives filename sequences from a token template with counter, date, and job code fields.
* **Client Review Mode** , presents a filtered subset of the session in a fullscreen viewer with rating controls.
* **Batch Export Queue** , processes queued exports to TIFF, JPEG, PSD, or DNG with per-queue output recipes.
* **Headless CLI Helper** , runs session creation, import, and export operations from scripts with exit codes.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\PhaseOne\CapturePro16\CapturePro.ini` | Main application preferences and window layout |
| `%APPDATA%\PhaseOne\CapturePro16\Sessions\` | Per-session databases and preview cache |
| `%APPDATA%\PhaseOne\CapturePro16\ColorProfiles\` | Installed ICC input and output profiles |
| `%PROGRAMDATA%\PhaseOne\CapturePro16\Devices\` | Camera tether driver pack and device mappings |
| `%LOCALAPPDATA%\PhaseOne\CapturePro16\Logs\` | Rotating diagnostic logs for capture and export services |
| `%PROGRAMDATA%\PhaseOne\CapturePro16\Presets\` | Shared export recipes and naming templates |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-launch on login | Off | Toggle via Preferences > Startup; registers a Run key entry |
| Update channel | Stable | Options: Stable, Release Candidate, Beta |
| Log level | Info | Set to Debug for tether driver diagnosis; increases log size |
| Telemetry | Off | Anonymous usage counters; opt-in only |
| Default export recipe | TIFF 16-bit AdobeRGB | Overridden per queue or per session |
| Preview cache size | 4 GB | Stored under Sessions; capped by preference slider |
| Session auto-save interval | 60 s | Frequency of session database flush to disk |

## Format Comparison

| Format | Bit Depth | Compression | Relative Export Time | Best For |
|--------|-----------|-------------|----------------------|----------|
| TIFF | 16-bit | None / LZW | Baseline (1.0x) | Client delivery, print prep |
| PSD | 16-bit | None | 1.3x | Layered retouch handoff |
| JPEG | 8-bit | Quality 90 | 0.4x | Web preview, contact sheets |
| DNG | 16-bit | Lossless | 0.9x | Archival RAW interchange |
| PNG | 16-bit | Lossless | 0.7x | Transparency-aware web assets |

Export time multiplier measured on a 24 MP frame with standard color pipeline active on the recommended spec.

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Capture next frame | `F12` or `Enter` |
| Toggle live view | `L` |
| Rate selected frame 1 star | `1` (through `5` for higher stars) |
| Reject selected frame | `Ctrl+Backspace` |
| Next / previous frame | `Right` / `Left` arrow |
| Open color editor | `Ctrl+E` |
| Add processing variant | `Ctrl+Shift+V` |
| Start export queue | `Ctrl+Shift+E` |
| Toggle client review mode | `F11` |
| Send frame to system clipboard | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--session` | `<path>` | Open or create a session at the given folder |
| `--import` | `<folder>` | Batch-import RAW files into the active session |
| `--recipe` | `<name>` | Apply a named export recipe from Presets |
| `--export` | `<folder>` | Run export queue to the target directory |
| `--format` | `tiff\|jpeg\|psd\|dng` | Override output format for the current export |
| `--headless` | none | Run without UI, suitable for scheduled jobs |
| `--log-level` | `info\|debug\|warn\|error` | Set log verbosity for the invocation |
| `--silent` | none | Suppress console progress output |

```
capturepro-cli.exe --session "D:\Jobs\2024\ClientA" --import "D:\Cards\Slot1" --recipe ClientDeliver --export "D:\Out" --headless
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success, session and export completed |
| 1 | Session path invalid or not writable |
| 2 | Import completed with skipped unreadable files |
| 3 | Export failed for one or more frames |
| 4 | Tether device not present or disconnected mid-run |

## Troubleshooting

### Live view stalls every few seconds on USB 3

Camera preview freezes and recovers, indicating USB bandwidth contention or power management.

1. Move the camera to a USB 3.2 Gen 2 port on the rear I/O, not a front-panel hub.
2. In Device Manager, open the USB host controller and disable "Allow the computer to turn off this device to save power".
3. Set Windows Power Plan to High Performance or Ultimate Performance.
4. Reduce live view resolution to the Medium preset in Preferences > Capture.
5. Reboot and re-tether; check the Logs folder for driver reset entries.

### Export queue fails with "profile not found"

Color pipeline aborts because an ICC profile referenced by the recipe is missing from the ColorProfiles folder.

1. Open `%APPDATA%\PhaseOne\CapturePro16\ColorProfiles\` and confirm the profile file exists.
2. Reinstall the job's output profile from the original source packaging.
3. Re-open the recipe in Preferences > Export and re-bind the profile.
4. Re-run the queue with `--log-level debug` and confirm the profile resolves.

### CLI helper hangs when run under Task Scheduler

The headless invocation appears to run indefinitely with no output or exit.

1. Confirm `--headless` is passed and no GUI session is required.
2. Set the Task Scheduler action to "Start in" the Capture Pro 16 install folder.
3. Grant the service account read/write on the session and export paths.
4. Add an explicit `--silent` flag and redirect stdout to a log for review.
5. Test the same command interactively from an elevated prompt first.

### Session database grows unexpectedly large

The Sessions folder exceeds the configured preview cache and disk fills.

1. Open Preferences > Storage and lower the Preview cache size cap.
2. Purge older session folders from `%APPDATA%\PhaseOne\CapturePro16\Sessions\` after archiving.
3. Confirm the auto-save interval is not set to a very low value.
4. Compact the active session via Session > Maintenance > Compact Database.

## FAQ

### Can two workstations tether the same camera back simultaneously?

No. A single Phase One back or supported body exposes one tether endpoint. For dual-operator workflows, run one capture instance and route the review output to the second workstation over a shared session folder in a network location.

### How do processing variants differ from duplicated sessions?

Variants live inside the session database and share the source RAW file, so they cost metadata only. Duplicating a session copies the RAW files. Use variants when iterating color treatments on the same frames, and sessions when separating distinct jobs or clients.

### Does the CLI helper require the desktop application to be running?

No. The helper initializes the capture engine and session database in headless mode. The GUI does not need to be open, but the installer's service components and driver pack must be present for tether operations done via CLI.

## Notes

Phase One and Capture One are trademarks of Phase One A/S. Windows is a trademark of Microsoft Corporation. Documentation reflects Capture Pro 16 behavior on Windows 10/11; camera compatibility varies by back and firmware revision.