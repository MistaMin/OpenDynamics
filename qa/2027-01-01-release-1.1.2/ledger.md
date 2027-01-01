# Release QA, 2027-01-01: OpenDynamics 1.1.2

Source: f5c5c5d (version 1.1.2, OpenPluginSDK 6322633), branch `release-1.1.2`; later commits change text only. Built on the
owner's Mac (Apple silicon, macOS 15): universal x86_64 + arm64, minimum 11.0, all five formats, signed ad hoc. Windows x64
and Linux x86_64: GitHub Actions run 53128792118 on the same commit.

Signing, notarization, the installers and the checks of the signed bundles follow when the owner releases it.

## What changed since 1.1.1

- The CLAP starts with the layout that has the sidechain, and lists it before plain stereo, because REAPER selects the first
  one that fits the track (OpenPluginSDK). Every layout id keeps its meaning.
- The external key is delayed by the sections before, as the sound is (3eee92c).
- OpenPluginSDK 247999b -> 1461b36 (`qa/2026-12-28-sdk-1461b36`) -> 6322633, and the corrected spectrum displays.
- The LV2's editor requires the engine, because REAPER gives it to no other; its meters and displays move (OpenPluginSDK).
- No parameter, id or state format changed.

## Checks

| Check | Result |
|---|---|
| Test list on f5c5c5d: lint, clippy, tests, soak over 200 seeds, strict fuzz, bench | PASS, 6 of 6 |
| `cargo test --release --workspace` on macOS (Apple silicon), Windows x64, Linux x86_64 | 127 passed, 0 failed, 14 ignored on each |
| ARA SDK TestHost, Windows x64 and Linux x86_64 | exit 0, 12 test cases, 0 violations on each |
| Build: five formats, both slices, minos 11.0, version 1.1.2, signatures whole | PASS |
| auval | PASS, 131 checks; 2 known warnings (Tail Time; Make-Up -0.000000) |
| pluginval strictness 10 without its window tests: VST3, AU, LV2 | PASS; the AU warns "Disabling non-main buses failed", as 1.1.1 does |
| clap-validator | 34 passed, 0 failed, 10 skipped |
| AAX Validator | 6 of 6; known warning (gaps between registered fields) |
| Pictures in the manual beside today's editor, 2x | 11 of 11 the same, pixel by pixel |

## In REAPER, beside 1.1.1

REAPER 7.80, hidden, 48 kHz, no audio device (for the last two rows a silent virtual one). 1.1.1 came from
its installer. Which file was loaded was read from the process.

| Check | VST3 | CLAP | AU | LV2 |
|---|---|---|---|---|
| Parameters: place, id, name, default, steps | 112, all the same | 111, all the same | 111, all the same | 112, all the same |
| Inputs on a track with four channels | 4 | 4 | 4 | 4 |
| A tone on the sidechain for one second, Compressor with external key: level before, during, after (the VST3's ratio control has another curve, so the same position is a lower ratio) | 0.0, -27.2, 0.0 dB | 0.0, -31.9, 0.0 dB | 0.0, -31.9, 0.0 dB | 0.0, -31.9, 0.0 dB |
| External key = internal key when both get the same sound: Decompressor, Gate, Compressor, De-Expander | -212 dB or better | -212 dB or better | -212 dB or better | -212 dB or better |
| Opened and rendered at once, and from the render queue: defaults, Zero Latency on, Look-Ahead 10 ms | in time, 6 of 6 | in time, 6 of 6 | in time, 6 of 6 | in time, 6 of 6 |
| Four sessions of 1.1.1 with settings at random: values that come back | all | all | all | all |
| The same sessions, opened and rendered: how far off in time, 1.1.1 -> 1.1.2 | up to 1710 samples -> 0 | up to 1162 samples -> 0 | up to 1162 samples -> 0 | 0 -> 0 |
| The same sessions, Auto Gain off and the start past: difference from 1.1.1 | -214, -216, -129, -221 dB | -180, -216, -129, -221 dB (external keys set to Internal) | -179, -216, -129, -221 dB | -167, -216, -129, -221 dB |
| The editor's first pictures (from 0.1 to 1.9 s after it opens) beside a later one: pixels in another colour, 1.1.1 -> 1.1.2 | 93 % -> 0 % | 93 % -> 0 % | 93 % -> 0 % | 93 %, and it stays -> 0 % |
| Noise plays while the editor is open: how much of its picture moves, 1.1.1 -> 1.1.2 | 24 % -> 23 % | 24 % -> 23 % | 24 % -> 23 % | 0 % -> 23 % |
| While it plays: the window closed and opened five times, the plug-in switched offline and back, and removed, with its window open | PASS | PASS | PASS | PASS |

The third session is nearly silent (-111 dBFS), so its -129 dB says little.

## Different from 1.1.1, on purpose

- **The start of a render.** 1.1.1 began every render on its default settings, and early or late when the delay was not the
  default one; the AU could jump into place in the middle. Auto Gain learned from that start, so a render differs at first:
  at worst 21 dB below the sound in the first half second, 49 dB in the second, 61 dB in the fifth.
- **External key with nothing connected.** In REAPER, such a section of the 1.1.1 CLAP used its own input. It hears silence
  now, as in the VST3 of both versions. Set to Internal, such keys sound as in 1.1.1 (each section alone and all four
  together, -211 dB or better).

## Known

- With no audio device open, REAPER passes a changed Zero Latency or Look-Ahead to the VST3, the CLAP and the AU only in the
  next render. That render is shifted by the difference, the one after it is in time; the LV2 is in time in both. With an
  audio device open, the delay shown changes at once and every render is in time (VST3, CLAP, AU).

## Not run here

- The sweep over every parameter (heard and shown), save and reopen, editor open and close in REAPER; OpenGrid9: a QA run of
  its own on this branch.
- Pro Tools (1.1.0 was checked there), Logic Pro (not installed), any host on Windows and Linux.
