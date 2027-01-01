# Using sbrOS

[Overview](https://github.com/sbrhere/sbrOS) · [Build and contribute](https://github.com/sbrhere/sbrOS/blob/main/CONTRIBUTING.md)

## First session

Extract the Windows build to a folder you control. Launch **sbrOS.exe** once. No administrator access or sign-in startup entry is required. The top bar reserves 32 logical pixels on your primary display. The Dock sits above the normal Windows taskbar.

| To do this | Use this control |
| --- | --- |
| Show the menu | Click **sbrOS** or right-click any panel |
| Hide or restore the Dock | **Ctrl + Alt + W** or **Show Dock** |
| Let windows cover the Dock | Clear **Keep Dock on top** |
| Use solid surfaces | Clear **Translucent tint** |
| Open Control Center | Click **Controls** or the copper Dock button |
| Close Control Center | Click the × in its upper-right corner |
| Exit | Select **Quit sbrOS** |

The five media buttons send volume down, previous, play or pause, next and volume up. The active Windows media session determines which player responds. The settings tiles open Windows pages so you can make changes there.

## Personalize the desktop

For a quieter layout, hide the Dock while working and bring it back with the shortcut. Tint applies uniform transparency to the entire surface, including the text. Turn it off if labels are hard to read. The app leaves your wallpaper and Windows color mode unchanged.

Tint and pin choices are saved in `%LOCALAPPDATA%\sbrOS\desktop.prefs`. Dock visibility resets on launch. To restore defaults, quit the app, press **Win + R**, enter `%LOCALAPPDATA%\sbrOS` and rename `desktop.prefs` to `desktop.prefs.bak`. Launch again. Rename the backup back while the app is closed to restore your choices.

## Troubleshooting

| Symptom | First check |
| --- | --- |
| No executable in the ZIP | The source ZIP contains code. Use the Windows artifact or run the build script. |
| Shortcut does nothing | Another app may own the hotkey. Use the menu and select **Show Dock**. |
| Two bars or Docks appear | Quit any other desktop shells before launching sbrOS. |
| No battery number | Windows must report a valid percentage. The bar also hides status details at narrow widths. |
| Cargo or linker missing | Open a new terminal after installing Rust. Confirm MSVC x64/x86 and Windows SDK in Visual Studio Installer. |
| The app stops responding | Open Task Manager with **Ctrl + Shift + Esc** and end **sbrOS.exe**. If work area spacing stays wrong, save your work and sign out and back in. |

For an unresolved problem, [open a report](https://github.com/sbrhere/sbrOS/issues/new/choose). Remove private paths and personal information from logs and screenshots.

## Update or remove

Quit the running copy before replacing the executable with a new build. Keep the previous folder if you want to roll back. To remove sbrOS, quit it and delete the extracted application folder. Remove the preferences file only if you also want to discard your settings.
