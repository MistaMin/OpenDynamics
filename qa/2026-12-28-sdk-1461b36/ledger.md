# OpenPluginSDK 25de1de -> 1461b36, 2026-12-28

Base: origin/main aadcc28. SDK: MistaMin/OpenPluginSDK 1461b36 (the merge of SDK PR #114, on the SDK's main; 158
commits after 25de1de, including the DRI speed-ups PR #101, #104, #109 with the same pixels). Machine: Apple silicon Mac,
rustc 1.98.0, other sessions loading it (load average 180 to 240 during the runs). Numbers below are Mac numbers.

## Pictures: byte for byte

- Set: the `screenshots` test (`SHOTS=<dir> SCALE=1|1.5|2 cargo test --release --lib screenshots -- --ignored`). Every theme
  (7), every tab (5): closed, 3D view, and for the Dark and Light themes each settings panel and the LOUDNESS panel.
  110 pictures per scale, 330 in all.
- Rendered at 25de1de and at 1461b36 from the same OpenDynamics code. `cmp` on every file: 330 identical, 0 different.
  The SHA-256 manifest is `pictures.sha256` next to this file (it lists the 1461b36 set; the 25de1de set's manifest is
  identical line for line).
- Renders are deterministic: a second 1x run at 25de1de is byte-identical to the first (110 of 110).
- Not blank: all 330 hashes differ from each other.
- The file names of 1.5x pictures keep their scale (`...-1.5x.ppm`); before this change `{scale:.0}` wrote them as `2x`.

## Frame cost of the 3D view (Mac, CPU time of the editor thread)

`cargo test --release --lib view3d_frame_cost -- --ignored --nocapture`. Per tab and scale: 60 editor ticks (2 s of host
time, 20 terrain rows, each row redraws the terrain), `tick` and `render` timed with the thread's CPU clock (wall time
on this loaded machine counted other programs). Median of three interleaved rounds per pin.

| Scale | Tab | Row ms 25de1de | Row ms 1461b36 | Other ms 25de1de | Other ms 1461b36 | Tick ms 25de1de | Tick ms 1461b36 | CPU ms per s 25de1de | CPU ms per s 1461b36 | Ratio |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1x | Compressor | 13.90 | 9.66 | 1.81 | 0.71 | 0.248 | 0.250 | 201.2 | 131.5 | 1.53 |
| 1x | De-Expander | 13.51 | 9.95 | 1.79 | 0.70 | 0.244 | 0.247 | 195.0 | 134.6 | 1.45 |
| 1x | Decompressor | 13.66 | 9.03 | 1.77 | 0.69 | 0.246 | 0.249 | 196.5 | 125.9 | 1.56 |
| 1x | Gate / Expander | 13.79 | 8.81 | 1.73 | 0.66 | 0.246 | 0.244 | 200.7 | 123.7 | 1.62 |
| 1x | Limiter | 13.14 | 9.67 | 1.73 | 0.68 | 0.243 | 0.247 | 191.9 | 130.6 | 1.47 |
| 1.5x | Compressor | 27.02 | 17.55 | 3.85 | 1.44 | 0.245 | 0.246 | 377.7 | 223.1 | 1.69 |
| 1.5x | De-Expander | 27.44 | 16.74 | 3.80 | 1.37 | 0.245 | 0.245 | 368.1 | 221.3 | 1.66 |
| 1.5x | Decompressor | 27.91 | 17.72 | 3.79 | 1.63 | 0.245 | 0.250 | 380.8 | 228.1 | 1.67 |
| 1.5x | Gate / Expander | 27.86 | 18.43 | 3.73 | 1.39 | 0.245 | 0.252 | 375.3 | 236.9 | 1.58 |
| 1.5x | Limiter | 26.65 | 17.22 | 3.67 | 1.39 | 0.244 | 0.248 | 369.3 | 225.0 | 1.64 |
| 2x | Compressor | 40.40 | 22.28 | 6.47 | 2.08 | 0.246 | 0.248 | 560.9 | 289.5 | 1.94 |
| 2x | De-Expander | 42.15 | 21.96 | 6.43 | 2.02 | 0.248 | 0.248 | 580.3 | 284.7 | 2.04 |
| 2x | Decompressor | 41.58 | 21.97 | 6.38 | 2.16 | 0.250 | 0.249 | 585.4 | 287.6 | 2.04 |
| 2x | Gate / Expander | 41.84 | 22.66 | 6.39 | 1.93 | 0.249 | 0.246 | 576.9 | 286.4 | 2.01 |
| 2x | Limiter | 42.27 | 21.61 | 6.28 | 1.93 | 0.245 | 0.246 | 579.3 | 283.2 | 2.05 |

Summed over the five tabs (CPU ms per second): 1x 985.3 -> 646.3 (1.52); 1.5x 1871.2 -> 1134.4 (1.65); 2x 2882.8 -> 1431.4 (2.01).

Wall-clock medians taken earlier on the same machine, at load 180 to 205, swung by up to 2x between identical runs, so
the CPU clock was used for the table. The first number of each row is the redraw of a frame that drew a terrain row
(10 a second at the host's 30 ticks); "other" is every other frame; "tick" is the editor tick (its spectrum work).

## Tests

- `cargo test --release --workspace` at 25de1de (baseline, before this change): 124 passed, 0 failed, 12 ignored.
- Same at 1461b36 with this change: 124 passed, 0 failed, 13 ignored (the 13th is `view3d_frame_cost`).

## Not verified

- Windows and Linux builds and tests: the workflow builds only on tags and manual runs, so no check runs on this pull
  request. The SDK at 1461b36 changed the Windows and Linux shells too.
- The on-screen macOS editor (the SDK's Cocoa view changed in this range) and the VST3, AU, CLAP, LV2 bundles: not built
  or loaded in a host. No DAW or validator was run.
- Parameters and saved state unchanged: checked only by the in-process tests (conformance and host behaviour).
