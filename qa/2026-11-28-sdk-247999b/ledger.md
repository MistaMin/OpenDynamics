# OpenPluginSDK 1777483 -> 247999b, 2026-11-28

SDK commits: 89bb5c0 (an Audio Unit effect with a sidechain starts with its sidechain input element, named
"Sidechain") and 384c123 (the macOS editor gets `mouse_move(-1, -1)` when the pointer leaves, so hover clears; not
while a button is held). Changed here: the pins in `scripts/build.sh`, `.github/workflows/build.yml`, the `Cargo.toml`
comment, and the 1.1.1 text in the changelog, README and release notes. No source change.

| Check | Result |
|---|---|
| 89bb5c0 for this plugin: OpenDynamics declares stereo and mono sidechain layouts (`src/lib.rs` IoConfig), so its AU now starts with two input buses; an unconnected key is silent, and a silent key counts as no key (KEY IN rule) | read |
| 384c123: hover comes from the SDK's `ControlSet::mouse_move`; a point outside every control clears it | read |
| Full tier on the working tree (lint, clippy, tests, soak, strict fuzz, bench), 372 s | PASS (`tests.out`) |
| `scripts/build.sh`: five formats, universal | PASS (`build.out`) |
| auval on the new AU: default input bus count 2, bus 1 "Sidechain" (1.1.0: one bus); 2 known warnings (Tail Time, Make-Up -0.0) | PASS (`auval.txt`) |
| pluginval strictness 10, AU | PASS (`pluginval-component.txt`) |
| Sidechain offered in Logic | not run: Logic is not installed |
| Hover clearing on screen | not run: needs a visible editor |
| Host suites (REAPER, OpenGrid9), VST3/CLAP validators, AAX Validator | not run |
