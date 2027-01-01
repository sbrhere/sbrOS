# Simo Island user guide

[Back to the README](../README.md)

## Quick Dock and alerts

Right-click the island and select **Quick Dock** to show six shortcuts. Hover to enlarge a shortcut and see its name. Right-click the dock itself to close it. Windows keeps its normal taskbar. The dock preference and the island's dragged location are saved locally. Choose **Recenter** to forget the custom position.

**Volume and power alerts** are enabled by default. While the island is compact, changing the output volume or connecting the charger briefly replaces the title. The microphone indicator takes priority. The volume listener is attached to the default multimedia output. If you change output devices and stop seeing alerts, toggle the alerts off and on.

The island checks once per second whether the foreground window fills its monitor. It hides both overlays during fullscreen playback, including the microphone indicator. Use Windows' privacy indicators when fullscreen. Borderless windows, remote desktops and multi-monitor setups may behave differently.

## Control Center

Right-click the island and choose **Control Center**. You can also open the player and click the two sliders next to the skip button. Click the sliders again to return to music, or click the header to collapse everything.

The speaker and slider control the default Windows multimedia output, including sound from other apps. A muted output stays muted when the level changes. Click the speaker to unmute. If Windows reports no audio device, the level shows **N/A**. Volume and battery status refresh every two seconds while the panel is open.

The Wi-Fi, Bluetooth, Display and power shortcuts open Windows Settings. Opening a shortcut does not change your connections or brightness. On a desktop without a battery, the panel shows AC power or a settings link.

## The clock is visible but my music is playing

Try the media controls in Windows. If Windows cannot control the player, Simo Island may not receive its track information either. If several tabs or players are open, start playback in the one you want to control. Windows selects the active session and may keep a paused session available.

## Check microphone activity

Start a voice message in a browser and grant that browser access to the microphone. An orange dot and **Mic in use** should appear. They disappear once all capture sessions stop. A muted call can still keep a session open. Use Windows privacy settings if you need to identify the app. The island only reads session status.

## If a check fails

Use **Check for updates** to see the stage and the Windows or HTTP error code. Version 0.5 retries transient failures once and can request the same asset through the release API if the direct link is unavailable. Identity, size and digest checks still apply. If an older version cannot update, exit it and replace the executable with the latest release from this repository. Keep the same path and name if startup is enabled.

## Check a download

Open the [latest release](https://github.com/sbrhere/windOS/releases/latest). In PowerShell, run the following command from the folder containing the EXE.

```powershell
Get-FileHash .\simo-island.exe -Algorithm SHA256
```

Compare the result with the SHA-256 digest for the same asset on GitHub. If the values differ, do not run the file. The digest verifies a match with GitHub's copy. It does not independently authenticate the publisher.

## Automatic updates

The first check runs about ten seconds after launch when due. After a successful check, the next one is due in 24 hours. Failed checks retry hourly while the app is running. The right-click menu lets you disable automatic checks or check manually.

The app checks the project and owner IDs, the release bot identity, the version, and the asset name, size, and SHA-256 digest over HTTPS. This process relies on the GitHub repository and its Actions workflow. The app does not have a separate publisher signature.

## Recover an earlier version

If the replacement fails to start, the updater attempts to restore the previous file. To roll back manually, exit the app, move the current EXE to a separate folder, and rename the versioned `.previous.exe` backup to the original file name. Launch it and turn off **Automatic updates** before the next check.

## Remove the app

Turn off **Start with Windows** if enabled. Choose **Exit**, then delete the executable and its backups. To remove the update preference and last check time, delete `%LOCALAPPDATA%\windOS`.
