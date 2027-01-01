![Simo Island for Windows. Expanded playback controls with sample track information.](docs/hero.png)

<p align="center">
  <a href="https://github.com/sbrhere/windOS/releases/latest/download/simo-island.exe"><img height="38" alt="Download for Windows x64" src="https://img.shields.io/badge/Download_for_Windows_x64-FFB396?style=for-the-badge&amp;labelColor=FFB396"></a>
</p>

<p align="center">
  <a href="https://github.com/sbrhere/windOS/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/sbrhere/windOS?color=99516b&amp;label=release"></a>
  <a href="https://github.com/sbrhere/windOS/actions/workflows/windows.yml"><img alt="Windows build" src="https://github.com/sbrhere/windOS/actions/workflows/windows.yml/badge.svg"></a>
  <a href="https://github.com/sbrhere/windOS/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/sbrhere/windOS/total?color=805378"></a>
</p>

# Simo Island

Play, pause, and skip tracks without switching away from your work. Simo Island is a small, always-on-top music player for **Windows 10 (1809 or later) and Windows 11, x64**. It runs as a single portable executable and leaves your taskbar in place.

## Get started

1. [Download simo-island.exe](https://github.com/sbrhere/windOS/releases/latest/download/simo-island.exe) and save it in a folder you can write to, such as `Documents\Simo Island`. If an older copy is running, right-click it and choose **Exit** first.
2. Run the file. The island appears at the top of your screen. No installer, admin access, or Rust setup is required.
3. Start playback in a player or browser that shares media controls with Windows. Click the island to expand it.

The executable is unsigned. Windows may show a publisher warning. You can [review the latest release](https://github.com/sbrhere/windOS/releases/latest) or [build from source](#build-from-source).

<details>
<summary>Preview the Control Center, Quick Dock, and microphone and charging indicators</summary>

![Simo Island interface preview with sample battery, playback and microphone states](docs/preview.png)

Illustrative layout with sample data. Windows supplies the actual text and icons.

</details>

## Microphone indicator

An orange dot and **Mic in use** replace the status meter when Windows reports an active audio capture session. Simo Island listens for session state changes. It does not open an audio input stream, save audio or identify the app. Calls and other capture devices may also trigger it. It cannot confirm that a recording was saved. Some drivers or exclusive sessions may not report their state.

## Controls

| Action | Result |
| --- | --- |
| Click the compact island | Show the track, artist, and playback controls |
| Click the expanded header | Return to the compact view |
| Drag the island | Remember its position on the primary display |
| Right-click → **Quick Dock** | Show or hide six shortcuts above the taskbar |
| Right-click → **Volume and power alerts** | Toggle brief alerts for volume, mute and charger changes |
| Right-click → **Control Center** | Open or close the controls below the player |
| Click the sliders icon beside Next | Switch between music and Control Center |
| Drag the volume slider or click the speaker | Adjust Windows output volume or toggle mute |
| Click Wi-Fi, Bluetooth, Display, or battery status | Open the corresponding Windows Settings page |
| Right-click → **Recenter** | Return it to the top center |
| Right-click → **Start with Windows** | Toggle launch at sign-in, off by default |
| Right-click → **Check for updates…** | Check for a newer stable version now |
| Right-click → **Exit** | Close the app |

The island and dock automatically hide when the foreground window fills the island’s monitor. The dock is off by default. Enable it to open Files, Downloads, Notepad, Calculator, Settings or Control Center.

The preview uses sample track information. Artwork, playback time, and skip controls depend on your player. The progress bar is read-only. When no media session is available, the island shows the clock.

## Updates and privacy

Automatic updates are on by default. After a successful check, the app waits at least 24 hours before checking again. Turn them off from the right-click menu. An update restarts the app and keeps the previous executable in the same folder.

Playback information comes from Windows. The updater contacts GitHub for release metadata and downloads. [Read about verification, recovery, and removal](docs/guide.md).

## Build from source

Install [Rust stable](https://rustup.rs/) with the MSVC toolchain and Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK. Run these commands in PowerShell.

```powershell
git clone https://github.com/sbrhere/windOS.git
cd windOS
cargo test --locked
cargo run --release --locked
```

The executable is at `target\release\simo-island.exe`. The app uses Rust, Win32, and Windows media sessions. [Development and release notes](docs/development.md)

## Feedback

[Report a bug](https://github.com/sbrhere/windOS/issues/new?template=bug.yml) · [Suggest a feature](https://github.com/sbrhere/windOS/issues/new?template=feature.yml) · [Browse releases](https://github.com/sbrhere/windOS/releases)

Built by [sbrhere](https://github.com/sbrhere).
