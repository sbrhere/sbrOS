<p align="center">
  <img src="docs/desktop.svg" width="100%" alt="sbrOS for Windows x64. Press Ctrl + Alt + W to toggle the Dock."/>
</p>

<p align="center">
  <a href="https://github.com/sbrhere/sbrOS/actions/workflows/windows.yml"><img alt="Windows build" src="https://github.com/sbrhere/sbrOS/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-eabd97?style=flat-square&amp;labelColor=242428"></a>
  <img alt="Rust and Win32" src="https://img.shields.io/badge/Rust-Win32-e2dcd5?style=flat-square&amp;labelColor=242428">
</p>

<p align="center">
  <a href="https://github.com/sbrhere/sbrOS/actions/workflows/windows.yml"><b>Windows builds</b></a> ·
  <a href="https://github.com/sbrhere/sbrOS/archive/refs/heads/main.zip">Source ZIP</a> ·
  <a href="docs/guide.md">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

# sbrOS

A compact desktop companion for Windows 11 x64. Open apps from a floating Dock, control playback and jump to Windows settings from a dark menu bar. Your desktop, files and Windows taskbar stay in place.

**Developer preview 0.1.0** · The current build targets the primary display. Shortcuts are fixed, updates are manual and the executable is unsigned.

## Get started

1. Sign in to GitHub and open [Windows builds](https://github.com/sbrhere/sbrOS/actions/workflows/windows.yml). Choose a successful run on **main**.
2. Under **Artifacts**, download **sbrOS-x64** and extract the ZIP. If the artifact has expired, [build from source](#build-from-source).
3. Close any other desktop overlay. Run **sbrOS.exe** as a regular user.
4. Click **Controls** to open the panel. Choose **sbrOS → Quit sbrOS** to exit and release the space above your windows.

Older releases on this repository predate the desktop preview. Use the build linked above for the current application.

## At your fingertips

| Surface | What you can do |
| --- | --- |
| Menu bar | Open Files or Settings, check the time and see battery level when available |
| Dock | Launch Files, Google in your default browser, Notepad, Calculator, Command Prompt or Settings |
| Control Center | Open network, Bluetooth, display, sound, personalization and Task Manager shortcuts |
| Media controls | Adjust volume, change tracks or toggle playback using Windows media keys |

Press **Ctrl + Alt + W** to hide or show the Dock. Right-click any panel to change its tint or choose whether the Dock stays on top. See the [user guide](docs/guide.md) for preferences, troubleshooting and removal.

## Build from source

Install [Rust with the MSVC toolchain](https://rustup.rs/), [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**, and the Windows 10 or 11 SDK. Open a fresh PowerShell window.

```powershell
git clone https://github.com/sbrhere/sbrOS.git
cd sbrOS
.\run.cmd
```

Without Git, extract the [source ZIP](https://github.com/sbrhere/sbrOS/archive/refs/heads/main.zip) and double-click **run.cmd**. The launcher builds the locked dependencies and starts `target\release\sbrOS.exe`.

## Make it yours

**You are free to fork sbrOS, change the design, add features and share your own builds.** Commercial use is welcome too. Keep the copyright and permission notice from the [MIT License](LICENSE) in copies or substantial portions. Retain the applicable [third-party notices](THIRD-PARTY-NOTICES.txt) when distributing builds.

Want your change in this repository? Start with the [contributor guide](CONTRIBUTING.md) or [suggest an idea](https://github.com/sbrhere/sbrOS/issues/new/choose). You can also keep your changes private.
