# windOS · Simo Island

An experimental Rust + Win32 media island for Windows 10 (1809+) and Windows 11 x64. A small dark pill with warm amber accents, drawn with GDI. No WebView, network access, startup registration or taskbar replacement.

## 0.2.1 · Visual polish

Per-pixel rounded edges, smoother media controls and a warm dusk illustration when the player provides no cover. The tint adapts to album artwork. The raster tests cover channel clamping and transparency across all 13 sizes. Windows text and composition require an on-device check.

## 0.2 · Now Playing

Exit the previous version via right-click → Exit before launching this build. Compact cover and title expand into a 384 × 160 panel. Playback artwork and elapsed / total time depend on what the active Windows player shares. The progress strip is read-only. The meter is a status icon. Click the header to collapse.

## التجربة

شغّل **simo-island.exe**. كيبقى فوق النوافذ. ملي ما كاينش مشغّل متوافق كيبان الوقت. شغّل الموسيقى وكليك على الجزيرة باش يبان اسم الفنان وأزرار التحكم. جرّها بالماوس باش تحرّكها. كليك يمين واختار **Recenter** باش ترجع للوسط أو **Exit** باش تسدّها.

## Build from source

Install [Rust stable](https://rustup.rs/) with MSVC and the Visual Studio C++ Build Tools including the Windows SDK. In PowerShell from the project root:

```powershell
cargo test --locked
cargo run --release --locked
```

The portable executable is `target\release\simo-island.exe`. Build tools are not needed to run a compiled copy.

## Windows smoke test

1. Launch without media. Check the clock. Click to expand, drag, recenter via right-click.
2. Start playback in a Windows media session. Verify track and artist, pause, resume and skip. Some players do not support all commands.
3. Switch players and close them. Windows may retain a paused session. Check the clock returns once the session is gone.
4. Check CPU and memory in Task Manager at idle and during playback for a minute each. Right-click → Exit and confirm the process closes.

Media updates come from Windows session events on a worker thread. The clock ticks once per minute. The UI thread waits for messages. Unit tests cover button hit areas and transition geometry. Hardware performance, DPI scaling and player compatibility need testing. This preview has no fullscreen detection, dock, widgets or quick panel yet.
