# Tiketto

A lightweight, native, cross-platform focus & Pomodoro timer for **Windows**, **Linux**, and **Android** — built with **Rust** (`egui`/`eframe` on desktop) and **Kotlin / Jetpack Compose** (on Android), sharing a single core engine.

No Electron, no WebView, minimal memory footprint, and an OLED-inspired physical desk-timer aesthetic.

> **Project Scope:** I built Tiketto primarily as a daily-driver tool for my own workflow. I'm sharing it here with pre-built binaries in case anyone else finds it useful. While I plan to keep it working for my own setups (Windows, Linux, Android), I'm not actively taking feature requests or maintaining it as a full-time product — forks and PRs are welcome under GPLv3.

---

## Why Tiketto?

Most Pomodoro apps available today fall short in at least one critical area: they are either bloated Electron/web wrappers, cluttered with accounts and telemetry, visually uninspired, locked to a single operating system, or missing the tactile focus of a real desk timer.

**Tiketto** was created to solve that gap from scratch:
- **Genuinely lightweight**: compiled native binaries with minimal RAM and near-zero idle CPU usage.
- **Tactile widget aesthetics**: inspired by physical OLED cube timers — borderless on desktop and clean on Android's home screen.
- **Zero telemetry, 100% offline**: no accounts, no analytics, no background tracking — your settings and focus cycles stay strictly on your device.
- **Proper Pomodoro mechanics**: presets plus arbitrary custom durations, flexible long-break intervals, manual or automatic transitions, and customizable tick-tock & bell audio.

---

## Screenshots

### Desktop (Windows & Linux)

| Windows — Full Widget | Fedora (GNOME) — Full Widget |
| :---: | :---: |
| <img src="screenshots/windows.png" alt="Tiketto on Windows" width="420" /> | <img src="screenshots/fedora.png" alt="Tiketto on Fedora Linux" width="420" /> |

| Windows — Compact Mode | Fedora (GNOME) — Compact Mode |
| :---: | :---: |
| <img src="screenshots/windows-small.png" alt="Tiketto compact on Windows" width="420" /> | <img src="screenshots/fedora-small.png" alt="Tiketto compact on Fedora Linux" width="420" /> |

### Android (App, Home Screen Widget & Media Notification)

| App — Timer | App — Settings / Themes | Home Screen Widget (`2x2`) | Lockscreen / Notification |
| :---: | :---: | :---: | :---: |
| <img src="screenshots/android-app-1.png" alt="Tiketto Android App" width="200" /> | <img src="screenshots/android-app-2.png" alt="Tiketto Android App Alt" width="200" /> | <img src="screenshots/android-widget.png" alt="Tiketto Android Home Widget" width="200" /> | <img src="screenshots/android-notification.png" alt="Tiketto Android Notification" width="200" /> |

---

## Download

Download the latest pre-built binaries directly or browse all versions on the [**GitHub Releases**](https://github.com/gbrielgustavo/tiketto/releases) page:

| Platform | Direct Download | Quick Start |
| :--- | :--- | :--- |
| **Windows (x86_64)** | [**Download for Windows**](https://github.com/gbrielgustavo/tiketto/releases/latest/download/tiketto-windows-x86_64.exe) | Extract and run `tiketto.exe`. No installation required. |
| **Linux (x86_64)** | [**Download for Linux**](https://github.com/gbrielgustavo/tiketto/releases/latest/download/tiketto-linux-x86_64.tar.gz) | Extract, run `chmod +x tiketto`, and execute `./tiketto`. |
| **Android (arm64)** | [**Download APK**](https://github.com/gbrielgustavo/tiketto/releases/latest/download/tiketto-android-arm64.apk) | Open on your phone, allow unknown sources, and install. |
---

## Features

### Desktop (Windows & Linux)
- **Borderless Widget**: Frameless, rounded *squircle* window with transparent corners and smooth non-blocking drag-to-move.
- **Compact & Standard Modes**: Switch between the full corner-button layout and a minimal dial-only compact widget (double-click or corner icon).
- **Always on Top + Auto-Translucency**: Keep the widget above other windows and optionally fade it when unfocused.
- **Widget Scaling**: `85%`, `100%`, and `125%` scaling options for different screen DPIs and resolutions.
- **Keep Screen On**: Optional zero-CPU display keep-awake (`SetThreadExecutionState` on Windows, `systemd-inhibit` on Linux X11/Wayland).

### Android (App + Home Screen Widget)
- **Full-Screen Responsive UI**: Scales cleanly across phones and tablets with safe-area insets.
- **Background Foreground Service**: Runs reliably with the screen off using a `WakeLock` and low-overhead `MediaStyle` lockscreen/notification controls with a native progress bar.
- **Home Screen Widget (`2x2`, resizable)**: Circular OLED dial with native `Chronometer` countdown (zero 1-second battery wakeups), tap-to-Play/Pause, and Reset/Skip corner buttons.

### Shared Core & Customization
- **Timer & Cycles**: Focus, Short Break, and Long Break with presets (`5, 10, 15, 25, 30, 45, 60, 90` min) + free custom duration input (`1–240` min).
- **Smart Cycle Controls**: Configurable Long Break interval (`1–12` cycles), optional auto-start for breaks/focus, optional cycle counting when skipping focus, and 2-stage Reset (1st click resets current period; 2nd click when idle resets cycles).
- **Audio Engine**:
  - Built-in lightweight synthetic WAV sounds (`Mechanical Tick/Tock`, `Soft Wood`, `Classic Bell`, `Soft Chime`).
  - Supports custom `.wav`, `.mp3`, `.ogg`, and `.flac` files (with automatic loop detection for long tick-tock tracks on desktop, and a file importer on Android).
- **Themes & Editor**: 6 built-in themes (*Amber Cube*, *Crimson Arc*, *TickTime*, *Classic Time*, *Forest OLED*, *Neon Rainbow*) plus a live **Custom Theme Editor** with `.json` export/import on desktop.
- **Multi-Language (i18n)**: Automatic OS language detection on first launch (`pt-BR` and `en`, defaulting to English for unsupported locales).

---

## Project Structure

```text
.
├── assets/                  # App icon (.png / .ico) & embedded default WAVs
├── crates/
│   ├── pomodoro-core/       # Shared Rust timer, config, themes & i18n
│   ├── pomodoro-desktop/    # Windows & Linux egui/eframe widget
│   └── pomodoro-android/    # JNI bridge (cdylib) for Android
├── android/                 # Android Studio project (Kotlin, Compose, Service, Widget)
└── scripts/                 # Build & Linux install helper scripts
```

---

## Building from Source

### Prerequisites
- **Rust** (`1.85+`, edition 2024) via [rustup.rs](https://rustup.rs):
  - **Linux / macOS**:
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source "$HOME/.cargo/env"
    ```
  - *(Note: distro packages like `dnf install cargo` or `apt install cargo` may ship an older Rust version that does not support Rust 2024 edition; `rustup` is strongly recommended.)*

### 1. Windows

Requires the `x86_64-pc-windows-msvc` target (Visual Studio Build Tools / C++ workload).

Using the helper script:
```powershell
.\scripts\build-windows.ps1
```

Or manually:
```powershell
cargo +stable-x86_64-pc-windows-msvc build --release -p tiketto
# Output: target\release\tiketto.exe
```

### 2. Linux

1. **Install Rust (`rustup`)** (if not installed yet):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Install system development libraries**:
   - **Debian / Ubuntu**:
     ```bash
     sudo apt update
     sudo apt install build-essential pkg-config libasound2-dev libxkbcommon-dev libgtk-3-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev libfontconfig1-dev
     ```
   - **Fedora**:
     ```bash
     sudo dnf install gcc gcc-c++ pkgconf-pkg-config alsa-lib-devel libxkbcommon-devel gtk3-devel wayland-devel libX11-devel libXcursor-devel libXrandr-devel libXi-devel mesa-libGL-devel fontconfig-devel
     ```
3. **Build & install**:
   ```bash
   chmod +x scripts/build-linux.sh scripts/install-linux.sh scripts/uninstall-linux.sh
   ./scripts/build-linux.sh
   ./scripts/install-linux.sh
   ```

Or build manually without installing:
```bash
cargo build --release -p tiketto
# Output: target/release/tiketto
```

To uninstall from your user launcher (GNOME / KDE):
```bash
./scripts/uninstall-linux.sh
```

> **Wayland note (GNOME / KDE)**: By design, the Wayland protocol does not allow applications to force *Always on Top* or remember/set their own screen coordinates. You can toggle *Always on Top* from your desktop window menu (`Alt + Space` on GNOME, `Alt + F3` on KDE), or launch Tiketto via XWayland if you prefer app-controlled *Always on Top*:
> ```bash
> WINIT_UNIX_BACKEND=x11 tiketto
> ```

### 3. Android (APK)

Requires:
- **Android SDK** (`compileSdk 34`) + **Android NDK** (tested with NDK `30.0.16248370`)
- **JDK 17 or 21** (for Gradle 8.7)
- Rust target `aarch64-linux-android`:
  ```bash
  rustup target add aarch64-linux-android
  ```

Using the helper scripts:
- **Windows PowerShell**:
  ```powershell
  .\scripts\build-android.ps1
  ```
- **Linux / macOS**:
  ```bash
  chmod +x scripts/build-android.sh
  ./scripts/build-android.sh
  ```

Output APK: `android/app/build/outputs/apk/release/app-release.apk`.

*(For local builds without a custom keystore, Gradle falls back to the debug signing key while still running full R8 release optimization. Set `KEYSTORE_PATH`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`, and `KEY_PASSWORD` to sign with your own release `.jks`. In GitHub Actions, set `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD` as repository secrets.)*

---

## Running Tests

```bash
cargo test --workspace
```

---

## How It Was Built (Human + AI Collaboration)

Tiketto was designed and developed through a close collaboration between myself and Gemini / Antigravity.

### Roles & Responsibilities
- **Myself (Creator, Product Lead & QA)**:
  - Conceived the project, defined the core requirements, and curated the physical desk-timer visual inspirations.
  - Directed all UX, audio, theme, naming, and licensing decisions.
  - Tested every iteration hands-on across real Windows and Android devices, identifying subtle real-world issues (such as Win32 modal drag-loop freezing, Android widget aspect-ratio stretching, notification flickering, UI contrast, and cycle-indicator edge cases).
- **Gemini / Antigravity (AI Engineering Partner)**:
  - Proposed the modular Cargo workspace architecture (`pomodoro-core`, `tiketto` desktop, and `pomodoro-android` JNI bridge + Android Kotlin/Compose).
  - Implemented the Rust engine, `egui` borderless widget, Kotlin `ForegroundService` / `MediaStyle` / `AppWidget`, synthetic WAV assets, adaptive icons, and cross-platform build/install scripts.
  - Debugged platform-specific issues and iterated rapidly on fixes.

### Development Dynamic
Rather than generating everything blindly in one shot, development followed an **alignment-first, iterative loop**:
1. **Align before coding**: requirements, trade-offs, and platform constraints (such as Android battery rules and Linux Wayland/X11 compatibility) were discussed openly before touching code.
2. **Build & test on real targets**: each milestone was compiled and tested on actual hardware, with screenshots and feedback driving the next round of polish.
3. **Shared core, native UX**: keeping business logic in `pomodoro-core` while tailoring each UI to feel native on desktop and Android.

---

## License

Licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**. See [`LICENSE`](LICENSE) for details.
