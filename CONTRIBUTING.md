# Contributing to sbrOS

Build a version that works for you. You can change the layout, add shortcuts or develop a new panel. Sharing a pull request is optional. The [MIT License](LICENSE) describes your rights and the notice to retain in redistributed copies.

## Work on a change

1. [Fork the repository](https://github.com/sbrhere/sbrOS/fork) and install the [Windows build tools](README.md#build-from-source).
2. Replace YOUR-USERNAME below with your GitHub username.
3. Make one focused change and run the checks below.

```powershell
git clone https://github.com/YOUR-USERNAME/sbrOS.git
cd sbrOS
git switch -c feature/dock-spacing
cargo run --release --locked
```

Quit sbrOS from its menu before rebuilding. Windows can lock the running executable.

## Find your starting point

| File | Responsibility |
| --- | --- |
| [src/main.rs](src/main.rs) | Platform entry point |
| [src/layout.rs](src/layout.rs) | Logical sizes, pointer targets, animation steps and tests |
| [src/desktop.rs](src/desktop.rs) | Win32 windows, drawing, menus, preferences and commands |
| [Windows workflow](.github/workflows/windows.yml) | Windows build, window checks and artifact packaging |

For a first change, adjust the Dock palette in `COLORS` inside `src/desktop.rs`. When changing an app shortcut, keep its label, icon, click action and hit area in sync. Keep drawing and pointer coordinates in the same logical units.

## Verify your work

```powershell
cargo fmt
cargo fmt --check
cargo test --locked
cargo build --release --locked
```

- Check the Dock at 100% and 125% display scaling. Hover over the first and last icons and click their edges.
- Toggle the Dock, open Control Center and quit. Confirm maximized windows can use the whole work area again.
- For performance changes, compare the same workload before and after. Record CPU and memory after two idle minutes, along with the Windows version and screen scale.
- Keep timers idle when animations finish. Document new dependencies and release any Win32 resources you allocate.

## Share a pull request

Push your branch and open a pull request against **sbrhere/sbrOS → main**. Explain the problem, your solution and the checks you ran. Include a screenshot for visual changes if possible. Keep credentials, local preferences, executables and build output out of commits.

Only contribute material you have the right to share under the project license. Contributions submitted for inclusion are offered under MIT. Maintainers review pull requests before merging.
