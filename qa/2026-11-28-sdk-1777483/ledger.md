# OpenPluginSDK d93d926 -> 1777483, 2026-11-28

SDK commits: 3e849ef (PR #63, shells store a plain parameter event with `store_host`) and cd8c27d (PR #64, the
conformance kit's `bounded_output` warns instead of failing). Changed here: the pins in `scripts/build.sh`,
`.github/workflows/build.yml`, the `Cargo.toml` comment and the changelog. No source change.

| Check | Result |
|---|---|
| PR #63 for this plugin: no parameter uses `with_normalized_in`, so `from_host` clamps, as `plane.store` did | no change (read) |
| PR #64: tests match on no `Status`; `max_output` (+132 dB, the design ceiling) kept; no warning in the run | no change |
| Full tier on the working tree (lint, clippy, tests, soak, strict fuzz, bench), 265 s | PASS (`tests.out`) |
| `scripts/build.sh`: five formats, universal, SDK HEAD = SDK_REV (no note) | PASS (`build.out`) |
| Validators and host tests on the new bundles | not run |
