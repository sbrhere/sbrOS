# windOS

A dark desktop bar, animated launcher and compact Control Center for Windows x64. Written in Rust with Win32. No web runtime, widgets, assistant or background service.

**Developer preview · 0.1.0** · [Windows builds](https://github.com/sbrhere/windOS/actions/workflows/windows.yml) · [Source ZIP](https://github.com/sbrhere/windOS/archive/refs/heads/main.zip)

## Run

Close any other desktop shell before testing. On Windows 11 x64, extract the source and double-click **run.cmd** with Rust MSVC, Visual Studio C++ Build Tools and a Windows SDK installed. Alternatively, download the windOS-x64 artifact from a successful Windows build and extract windos.exe. Run as a normal user. Builds are unsigned.

## Controls

| Action | Where |
| --- | --- |
| Open the desktop menu | Click windOS or right-click any panel |
| Hide or show the Dock | Ctrl+Alt+W if available, or use the menu |
| Launch apps | Files, default browser (Google), Notepad, Calculator, Command Prompt, Settings |
| Open Control Center | Click Controls or the copper Dock button |
| Change Windows settings | Choose Network, Bluetooth, Display, Sound or Personalize |
| Control playback | Volume down, previous, play/pause, next, volume up |
| Restore desktop space and exit | Desktop menu → Quit windOS |

The top strip reserves 32 logical pixels on the primary monitor. The Dock floats above the standard taskbar. Disable **Keep Dock on top** to let other windows cover it. Tint and pin preferences are stored in `%LOCALAPPDATA%\windOS\desktop.prefs`. Delete that file while the program is closed to reset them.

Glass uses uniform translucency. The launcher has fixed shortcuts. No shell replacement, automatic startup or silent updater is installed. Updates are manual during preview. Earlier releases belong to the archived project. Use the current branch or Actions artifacts for this preview.

## Develop

Open this folder in VS Code. Run these commands in a Windows terminal.

```powershell
cargo fmt --check
cargo test --locked
cargo run --release --locked
```

- [Layout](src/layout.rs) defines geometry, hit testing and the hover animation.
- [Desktop](src/desktop.rs) owns the Win32 message loop, drawing, shortcuts and shell integration.
- [Windows workflow](.github/workflows/windows.yml) builds, checks window startup, exercises the Dock toggle and tests clean shutdown.

Check on Windows at 100% and 125% display scaling. Verify that a maximized window fits under the bar, switching to full screen works, and quitting restores the work area. Measure idle CPU and memory in Task Manager after two minutes. The animation timer runs only during a hover transition.
