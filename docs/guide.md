# Simo Island user guide

[Back to the README](../README.md)

## The clock is visible but my music is playing

Try the media controls in Windows. If Windows cannot control the player, Simo Island may not receive its track information either. If several tabs or players are open, start playback in the one you want to control. Windows selects the active session and may keep a paused session available.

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
