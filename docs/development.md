# Development

[Build instructions](../README.md#build-from-source)

## Windows smoke test

1. Launch with no media session. Verify the clock, expand and collapse, drag, and recenter.
2. Start playback in a supported player. Check title, artist, artwork, pause, resume, and skip.
3. Switch players, then close them. Check that the clock returns once Windows releases the last session.
4. Inspect idle and playback CPU and memory in Task Manager. Record the Windows version and display scaling with any measurements.
5. Choose **Exit** and confirm the process closes.

## Publishing a stable build

Only change `STABLE` when shipping. Set `Cargo.toml` and `STABLE` to the same new numeric version and update `Cargo.lock`. A push to main with `STABLE` changed in the final commit triggers publication after Windows tests, the release build, and a window smoke test. Keep the asset name `simo-island.exe` so existing download links and updaters continue working. Never reuse a version tag.

Run [Test published upgrade](https://github.com/sbrhere/windOS/actions/workflows/update-test.yml) to check installation, backup, and restart on a disposable Windows runner.
