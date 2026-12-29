# CAIPIRINHA 1.0.5

This release fixes the in-game overlay colors and adds system diagnostics to the launcher benchmark.

## What's new

- **Overlay palette fixed:** the in-game performance and settings overlays now use CAIPIRINHA's graphite and silver palette instead of the old purple colors.
- **More useful benchmark diagnostics:** each benchmark run now records one-second samples for system CPU, benchmark process-tree CPU, system RAM, dedicated and shared GPU memory, and process-tree read/write activity.
- **Hardware details saved with each run:** the report includes the Windows version, processor identifier, logical processor count, graphics card, driver, and dedicated VRAM capacity when available.
- **Time-correlated samples:** resource samples include QPC timestamps so they can be compared with VIrage's frame-time timeline.
- **Benchmark history summary:** run details show peak and average resource figures, with the full sample timeline saved as `resources.json` in the run folder.

## Reading the benchmark data

- GPU memory values are for the whole graphics adapter, not just the game.
- Benchmark CPU and RAM cover the VIrage runner, CAIPIRINHA runtime, and game process tree.
- Benchmark CPU uses a per-core scale: 100% represents one fully used logical processor, so multithreaded use can exceed 100%.
- Resource samples are taken once per second. GPU temperature, clock speeds, and GPU utilization are not included.

## Validation

- `cargo check --locked --manifest-path launcher/src-tauri/Cargo.toml`
- `pnpm --dir launcher exec tsc --noEmit`
