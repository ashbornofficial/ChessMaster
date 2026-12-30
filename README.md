<div align="center">

<img src="assets/banner.svg" width="100%" alt="ChessMaster — Offline Desktop Chess Engine & Coach" />

<br />

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-181A1F?style=flat-square&logo=windows&logoColor=ECEEF2)](#windows-installer)
[![Engine](https://img.shields.io/badge/Engine-Stockfish%2019%20%2B%20Maia-1E2F1E?style=flat-square&labelColor=181A1F&color=629F5E)](#features)
[![Core](https://img.shields.io/badge/Core-Rust%20%2B%20Flutter-181A1F?style=flat-square&logo=rust&logoColor=ECEEF2)](#project-structure)
[![Tests](https://img.shields.io/badge/Tests-154%20Rust%20%2B%2026%20Flutter-1E2F1E?style=flat-square&labelColor=181A1F&color=629F5E)](#verification--tests)
[![License](https://img.shields.io/badge/License-MIT-181A1F?style=flat-square)](LICENSE)

<p>
  <strong><a href="#features">Features</a></strong> ·
  <strong><a href="#windows-installer">Installer</a></strong> ·
  <strong><a href="#quick-start">Quick Start</a></strong> ·
  <strong><a href="#keyboard-shortcuts">Shortcuts</a></strong> ·
  <strong><a href="#themes">Themes</a></strong> ·
  <strong><a href="#build-from-source">Build</a></strong>
</p>

</div>

---

## Overview

**ChessMaster** is a fast, offline-first desktop chess assistant built with a **Rust native runtime**, **ONNX board vision**, **Stockfish 19**, **Maia human-style play**, and a clean **Flutter Windows UI** locked to a fixed `420×680` panel so controls never shrink or disappear mid-game.

It includes a custom matte **Graphite** Windows setup wizard (`ChessMaster-Setup.exe`) that bundles Stockfish 19 offline with zero administrator prompt required.

<p align="center">
  <img src="assets/features.svg" width="100%" alt="ChessMaster Core Modules" />
</p>

<p align="center">
  <img src="assets/architecture.svg" width="100%" alt="ChessMaster Live Pipeline: Capture → ONNX Vision → Engine & Analysis → Overlay & Auto" />
</p>

---

## Features

| Area | Highlights |
| :--- | :--- |
| **Deep AI & Coaching** | **Opponent Threat Radar** (null-move red warning arrow) · Pure-Rust **Tactical Motif Detector** (Fork, Pin, Skewer, Discovered Attack, Back-Rank, Hanging Piece, Mate Threat) · **Polyglot `.bin` Opening Book** reader · **Syzygy Endgame Tablebase** folder picker & WDL/DTZ badge · **Plain-English Coach Notes** |
| **Vision & Performance** | Local **ONNX piece & board detection** · **Auto re-lock window tracker** · **Smart contrast / theme recovery** for dark or custom boards · **Clock OCR** for time-pressure adaptive depth · Multi-monitor support & parallel `Arc`-cached preprocessing |
| **Analytics & Review** | Interactive **Advantage Graph (Eval Chart)** · **"Find the Better Move" Mistake Replay** · Local **Game Archive & Weakness Dashboard** (ACPL trend, opening win rates, phase accuracy) · **Live Clipboard FEN/PGN Auto-Analyze** · PGN export |
| **Desktop UX** | **Fixed `420×680` always-on-top window** (no accidental resize/shrink) · **Ultra-slim HUD Strip** toggle · **Offline Voice Coach** (Windows SAPI TTS) · Built-in **Local Sparring Board** · **Custom Global Hotkey Recorder** · Optional **Lichess Cloud Eval** toggle (off by default) |

---

## Windows Installer

ChessMaster ships with a custom single-file Windows installer wizard (`installer/ChessMasterSetup.cs`) matching the app's matte Graphite theme:

- **No Admin / UAC Prompt** — per-user install to `%LOCALAPPDATA%\Programs\ChessMaster`
- **4-Step Custom Wizard** — *Welcome* (License viewer) → *Options* (path picker, live disk space, shortcuts, optional bundled Stockfish 19) → *Installing* (live progress) → *Complete*
- **Standalone Uninstaller** — `56 KB` `Uninstall.exe`, Desktop & Start Menu shortcuts, and **Windows Apps & Features** registration
- **Silent Mode** — supports `/S` and `/D="<path>"`:
  ```powershell
  ChessMaster-Setup.exe /S /D="C:\Apps\ChessMaster"
  Uninstall.exe --uninstall /S
  ```

---

## Quick Start

1. Download `ChessMaster-Setup.exe` from the [Releases](https://github.com/ashbornofficial/ChessMaster/releases) page *(files over 100 MB belong in Releases rather than the git tree)*.
2. Run the wizard, accept the license, pick your folder & shortcuts, and click **Install**.
3. Launch **ChessMaster** from the Desktop or Start Menu shortcut.

> **Auto-Update Ready:** In-app update checks and links are configured for [ashbornofficial/ChessMaster](https://github.com/ashbornofficial/ChessMaster/releases).

---

## Keyboard Shortcuts

| Key | Action | Screen |
| :--- | :--- | :--- |
| `F` / `W` / `B` | Auto-detect / Play White / Play Black | Color picker |
| `P` | Play next best move | Active game |
| `A` | Toggle Auto-Play mode | Active game |
| `H` | Toggle Coach mode (hint arrows only) | Active game |
| `K` / `Q` | Toggle kingside / queenside castling | Active game |
| `←` / `→` | Adjust Stockfish depth or Maia rating | Any |
| `↑` / `↓` | Adjust screenshot delay | Color picker |
| `D` / `C` | Drag / Click move mode | Color picker |
| `Esc` | Stop & return to color picker | Active game |

---

## Themes

Four understated, matte desktop themes persisted to `%LOCALAPPDATA%\ChessMaster\theme.txt`:

| Theme | Palette | Character |
| :--- | :--- | :--- |
| **Graphite** *(default)* | `#121316` · `#181A1F` · `#629F5E` | Matte charcoal & classic board green |
| **Walnut** | `#141210` · `#1B1815` · `#C9A255` | Warm espresso & tournament brass |
| **Slate** | `#111419` · `#171B22` · `#5B8DEF` | Cool steel gray & muted cobalt |
| **Stone** | `#141414` · `#1B1B1C` · `#CC7A55` | Deep ash & warm terracotta |

---

## Project Structure

```text
ChessMaster/
├── assets/
│   ├── banner.svg              # Animated hero banner
│   ├── features.svg            # Animated 4-module showcase
│   ├── architecture.svg        # Animated pipeline diagram
│   ├── logo.png / logo.ico     # Flat geometric Rook emblem
│   └── models/chess_detection.onnx
├── native/
│   ├── core/                   # Zero-dependency pure Rust chess core
│   └── runtime/                # Capture, overlay, ONNX, Stockfish, Maia, FFI
├── app/
│   ├── lib/                    # Flutter UI, controller & FFI client
│   ├── cmake/native_bundle.cmake
│   ├── windows/runner/         # Fixed 420×680 Win32 runner
│   └── test/                   # Widget & integration tests
├── installer/
│   ├── ChessMasterSetup.cs     # Custom dark Graphite setup & uninstaller
│   └── build_installer.ps1     # Packages ChessMaster-Setup.exe
└── docs/                       # Engineering & build guides
```

---

## Build from Source

```powershell
# 1. Prepare ONNX Runtime assets
cmake -P tool/prepare_desktop.cmake

# 2. Check & test Rust runtime
cargo clippy --manifest-path native/Cargo.toml --workspace --all-targets --locked -- -D warnings
cargo test --manifest-path native/Cargo.toml --workspace --locked

# 3. Build Windows Release (chessmaster.exe + chessmaster_runtime.dll)
cd app
flutter build windows --release

# 4. Build custom single-file installer
cd ..
powershell -ExecutionPolicy Bypass -File installer\build_installer.ps1
```

---

## Verification & Tests

| Check | Result |
| :--- | :--- |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **0 warnings, 0 errors** |
| `cargo test --workspace --locked` | **154 / 154 passed** |
| `flutter analyze` | **No issues found** |
| `flutter test` | **26 / 26 passed** *(2 opt-in live tests skipped)* |
| `ChessMaster-Setup.exe` silent install / launch / uninstall | **Exit 0, clean removal** |

---

## License

Licensed under the [MIT License](LICENSE). Powered by open-source projects including Stockfish, ONNX Runtime, and Maia Chess.