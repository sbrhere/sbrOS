# Dusk for windOS

A lightweight desktop preference tool for an existing personal WacOS installation. The independent Simo Island project at the repository root is unchanged. Keep its overlay closed when using the built-in Island.

## Try it without rebuilding

Download this branch as a ZIP and extract it. Run the desktop tools as a normal Windows user with Python 3.9 or later.

1. Save your work, close WacOS Settings and quit WacOS with Ctrl+Alt+Shift+F12.
2. Run Dusk.cmd from this folder. Choose 1 to apply or 2 to restore the previous values.
3. Reopen WacOS from Start or sign out and back in after saving your work.

The preset sets Dark, light mode, frosted glass, 42% Dock opacity, Island on, Scale minimize and no launch bounce. It switches off the ten desktop widgets, Island AI and Claude status. Real refraction is off. Adjust Dock opacity in WacOS settings if desired.

The tool reads %APPDATA%\\Shell\\ajustes.txt. It keeps only the original affected keys in windOS-dusk-original.json beside the settings until restore. Applying again keeps that first backup. Restoring replaces subsequent changes to those keys and preserves other preferences. No upload or automatic restart. Run python -m unittest -v here for local preference tests.

## Optional build from upstream

Source: https://github.com/renzyxreal/WacOS
Revision: a3b23a4c0bf41bf5ab3d21323777216c496dc336
Read the upstream LICENSE. Keep your build private. No WacOS binaries or assets are bundled.

1. Extract to a short writable path. Open START.cmd as a normal user.
   Requires Python 3.9+, Rust via rustup, Visual Studio 2022 Build Tools with
   Desktop development with C++ and Windows SDK. No Git needed. Allow several GB
   for build files. Close heavy apps first. Download and build require internet.
2. Type y to fetch tools/targets and code and build. One Cargo job limits concurrency.
   If a step fails, keep the error, correct the prerequisite and rerun in the same folder.
   Use a fresh folder to start over. Respect Windows execution policies.
3. On success, the output folder opens. Keep bin and all other files next to WacOSSetup.exe.
   Save your work and exit Simo Island before running setup. WacOS changes your desktop
   and may start at sign-in. Avoid installing over a different WacOS build.
4. Choose full WacOS to test the Dock and menu bar. If needed enable Island in Settings.
   This shell forces light mode and disables Siri, Island AI, Claude status and the built-in
   live wallpaper engine. Some settings and shared AI utilities remain. External wallpaper
   programs run separately. Upstream updates may replace modifications.
5. After two idle minutes, close Setup and run Measure.cmd. It samples private committed
   memory and approximate CPU of WacOS* and DialogoMac* processes for 30 seconds.
   Private memory differs from Task Manager working set. This excludes DWM and other hosts.
   Compare identical workloads. Results stay in a timestamped CSV beside the helper.
6. Ctrl+Alt+Shift+F12 quits. Ctrl+Alt+Shift+F11 restores Explorer in an emergency.
   To uninstall, use Windows Settings > Apps > Installed apps > WacOS > Uninstall.
If no PowerShell policy is configured, the build process uses RemoteSigned for that session only. Explicit restrictions are respected.
