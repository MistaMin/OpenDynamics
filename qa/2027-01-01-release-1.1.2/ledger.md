# Release QA, 2027-01-01: OpenDynamics 1.1.2

Source: d65fb8a (version 1.1.2, OpenPluginSDK 6322633), branch `release-1.1.2`; later commits change text only. Built on the
owner's Mac (Apple silicon, macOS 15): universal x86_64 + arm64, minimum 11.0, all five formats, signed ad hoc. Windows x64
and Linux x86_64: GitHub Actions run 53163982955 on the same commit.

The tests of the plug-in built from f5c5c5d found the faults under "Repairs". The checks in hosts below ran again after them,
with bundles of 28bd419, which is d65fb8a with other text.

Signing, notarization, the installers and the checks of the signed bundles follow when the owner releases it.

## What changed since 1.1.1

- The CLAP starts with the layout that has the sidechain, and lists it before plain stereo, because REAPER 7.80 selects
  the first one that fits the track (OpenPluginSDK). REAPER 7.79 always selects number 0, so number 0 has the stereo
  sidechain now. Numbers 1 and 2 are as in 1.1.1; plain stereo, which was 0, is 3.
- The external key is delayed by the sections before, as the sound is (3eee92c).
- OpenPluginSDK 247999b -> 1461b36 (`qa/2026-12-28-sdk-1461b36`) -> 6322633, and the corrected spectrum displays.
- The LV2's editor requires the engine, because REAPER gives it to no other; its meters and displays move (OpenPluginSDK).
- The repairs below (1c5bef8, and d65fb8a for the faded switches).
- No parameter, parameter id or state format changed.

## Repairs

Measured at 48 kHz. 1.1.1 has all of these faults too. Every test named here fails on the code of
5856da4, except `fixed_settings_match_the_biquad`, which compares with the old filter.

| What was wrong | Now | Test |
|---|---|---|
| Zero Latency switched while sound plays: a click, and too loud until the sections caught up (tone at -6 dBFS, Compressor at -40 dB and 10:1: up to 30 dB) | The level stays: 0.0 dB, no click, attack 1 to 250 ms, both directions. Switching it off leaves about 10 ms of silence at the defaults | `zero_latency_switch_keeps_the_level`, `zero_latency_brings_no_old_sound_back` |
| Delta with every section off let the input through for 25 ms when Zero Latency switched | Silence | `delta_stays_silent_through_a_zero_latency_switch` |
| Key Boost, Boost Freq jumps from 10 kHz to 100 Hz at +6 dB: the Compressor pressed 18 dB too much, the Gate opened 30 dB. Fast jumps ended in not-a-number until a reset | 1.9 dB and 8.3 dB for a moment, and always finite. Settings that stand still sound as before | `a_frequency_jump_shows_no_level_that_is_not_there`, `endless_jumps_stay_bounded_and_settle`, `fixed_settings_match_the_biquad` |
| Key Boost turned up again from 0 dB began with its old level (up to +2.9 dBFS for 2 s at 20 Hz, Q 10) | Begins with silence | `boosts_its_frequency_and_leaves_the_rest` |
| Auto Gain was too loud for a moment: up to 3 dB at the start of a render, 1.5 dB after a long pause, 12 dB after a Gate had been closed for 20 s over sound at -30 dBFS | 0.0 dB after the pause and the Gate. The start of a render: see "Saved sessions" | `auto_gain_leaves_an_unchanged_sound_alone`, `holds_while_the_output_is_silent` |
| CLAP in REAPER 7.79: no sidechain | Layout number 0 has it. In REAPER 7.79 on a second Mac (M1) the sidechain works: 14 checks, all passed | `layout_numbers_stay` |
| VST3, a value sent at the first sample: Zero Latency up to 1.3 dB off, Delta faded in over 40 ms | Both count from that sample. In the finished VST3, 57 controls change the sound, and none of them is late | `reset_lands_zero_latency_and_delta` |
| A faded switch looked off, also when it was on (the Decompressor's Ceiling Type, the Limiter's Auto Release) | Shows its value in grey, looked at in all seven themes | `a_faded_switch_shows_its_value` |
| The manual said the opposite of what Auto Attack and Auto Release do in the Gate and the De-Expander | Says what they do in every section. A sentence on the true peak after the first APPLY is new | |

**Saved sessions.** 100 sessions with fixed settings at random, 4 s each, rendered by 5856da4 and by d65fb8a. The 70 with Auto
Gain off are bit for bit the same; in 30 of them Key Boost is set, and changes the sound in 16. Of the 30 with Auto Gain on,
13 are bit for bit the same and 6 within 0.02 dB. 11 differ at the start by 0.5 to 3.2 dB, where 5856da4 was too loud (one was
1.2 dB too quiet for 50 ms), and by less than 0.1 dB after 3.7 s.

**The Zero Latency switch with settings at random** in all five sections, 120 in each direction, beside an instance that never
switched: for a moment at most 1.9 dB too loud or 2.8 dB too quiet. 5856da4 was up to 23 dB too loud.

**Times, ceilings, switching:** 86 measurements, 81 as they should be. The other five were known: Auto Release of the Gate and
of the De-Expander (now in the manual), and how far the Compressor, the Gate and the Decompressor move for a moment when Boost
Freq jumps (1.9, 8.3 and 3.1 dB).

**Load:** 7 % more than 5856da4, both measured alternately on the same Mac (0.82 instead of 0.77 % of one core at 48 kHz).

## Checks

| Check | Result |
|---|---|
| Test list on d65fb8a: lint, clippy, tests, soak over 200 seeds, strict fuzz, bench | PASS, 6 of 6. The bench failed once beside other builds (one case at its limit of 25 %) and passed alone |
| `cargo test --release --workspace` on macOS (Apple silicon), Windows x64, Linux x86_64 | 138 passed, 0 failed, 14 ignored on each |
| ARA SDK TestHost, Windows x64 and Linux x86_64 | exit 0, 12 test cases, 0 violations on each |
| Build: five formats, both slices, minos 11.0, version 1.1.2, signatures whole | PASS |
| clap-validator | 34 passed, 0 failed, 10 skipped |
| pluginval strictness 10 without its window tests: VST3, LV2 | PASS |
| AAX Validator | 6 of 6; known warning (gaps between registered fields) |
| 40 sessions with settings at random, saved by 1.1.1 and opened by 1.1.2, and the other way round (the finished VST3 in a small host without a window) | every value comes back |
| 108 controls changed before the audio starts, then saved (the finished AU, same host) | none lost |
| auval | PASS, 131 checks; 2 known warnings (Tail Time; Make-Up -0.000000) |
| pluginval strictness 10 without its window tests: AU | PASS; it warns "Disabling non-main buses failed", as 1.1.1 does |
| Saving without a pause while sound plays and 16 threads keep the Mac busy (the finished VST3 in the small host) | 257,794 saves in 30 s, every sample the same |
| Every control in the editor: it is on a page, its picture changes with its value, and the mouse moves its own parameter and no other (28bd419, a test without a host) | 108 of 108 |
| Pictures in the manual beside today's editor, 2x | 11 of 11 the same, one of them new (the faded Ceiling Type). In the two 3D views 125 and 165 of 3 million pixels differ by one colour step, as before the repairs |

## In REAPER, beside 1.1.1

The finished bundles of 28bd419. REAPER 7.80, hidden, 48 kHz, no audio device (for the two rows with sound playing a silent
virtual one). 1.1.1 came from its installer. Which file was loaded was read from the process.

| Check | VST3 | CLAP | AU | LV2 |
|---|---|---|---|---|
| Parameters: place, id, name, default, steps | 112, all the same | 111, all the same | 111, all the same | 112, all the same |
| Inputs on a track with four channels | 4 | 4 | 4 | 4 |
| A tone on the sidechain for one second, Compressor with external key: level before, during, after (the VST3's ratio control has another curve, so the same position is a lower ratio) | 0.0, -27.2, 0.0 dB | 0.0, -31.9, 0.0 dB | 0.0, -31.9, 0.0 dB | 0.0, -31.9, 0.0 dB |
| External key = internal key when both get the same sound: Decompressor, Gate, Compressor, De-Expander | -212 dB or better | -212 dB or better | -212 dB or better | -212 dB or better |
| Opened and rendered at once, and from the render queue: defaults, Zero Latency on, Look-Ahead 10 ms | in time, 6 of 6 | in time, 6 of 6 | in time, 6 of 6 | in time, 6 of 6 |
| Four sessions of 1.1.1 with settings at random: values that come back | all | all | all | all |
| The same sessions, opened and rendered: how far off in time, 1.1.1 -> 1.1.2 | up to 1710 samples -> 0 | up to 1162 samples -> 0 | up to 1162 samples -> 0 | 0 -> 0 |
| The same sessions, Auto Gain off and the start past: difference from 1.1.1 | -214, -216, -129, -221 dB | -201, -216, -129, -221 dB (external keys set to Internal) | -179, -216, -129, -221 dB | -167, -216, -129, -221 dB |
| Zero Latency and Look-Ahead moved by automation: loudest moment beside a render without it | +0.0 dB | +0.0 dB | +0.0 dB | +0.0 dB |
| The editor's first pictures (from 0.1 to 1.9 s after it opens) beside a later one: pixels in another colour, 1.1.1 -> 1.1.2 | 93 % -> 0 % | 93 % -> 0 % | 93 % -> 0 % | 93 %, and it stays -> 0 % |
| Noise plays while the editor is open: how much of its picture moves, 1.1.1 -> 1.1.2 | 24 % -> 23 % | 24 % -> 23 % | 24 % -> 23 % | 0 % -> 23 % |
| While it plays: the window closed and opened five times, the plug-in switched offline and back, and removed, with its window open | PASS | PASS | PASS | PASS |
| Every control moved: heard, and, if it is on the window's first page, shown; saved and reopened; the window opened and reopened (9 checks) | PASS (own name) | PASS | PASS | PASS |
| The same in OpenGrid9, which has no window there (6 checks) | PASS (own name) | not a CLAP host | PASS (own name) | PASS (own name) |

"Own name": a build of the same commit with a name and ids of its own, so that it loads beside the installed 1.1.1.
Not heard in the sweeps, for a reason: the four Key Source controls, because nothing is connected to the sidechain there (the
external key has rows of its own), and Auto Target and Auto Ceiling, which only APPLY uses.

The third session is nearly silent (-111 dBFS), so its -129 dB says little.

## Different from 1.1.1, on purpose

- **The start of a render.** 1.1.1 began every render on its default settings, and early or late when the delay was not the
  default one; the AU could jump into place in the middle. Auto Gain learned from that start, so a render differs at
  first: in the four sessions above at worst 21 dB below the sound in the first half second, 49 dB in the second, 61 dB in
  the fifth (1.1.1 moved into place; the half seconds in which it jumped are left out). 40 more sessions with settings at random have the level of 1.1.1 within 0.2 dB from the second second on.
- **External key with nothing connected.** In REAPER, such a section of the 1.1.1 CLAP used its own input. It hears silence
  now, as in the VST3 of both versions. Set to Internal, such keys sound as in 1.1.1 (each section alone and all four
  together, -211 dB or better).
- **Auto Gain.** It compares both sides at the same moment and holds while either is silent. A render starts up to 3 dB lower
  (beside 5856da4), and the sound after a long pause or a closed Gate is not too loud any more. With short hits over gated
  noise the gain settles up to 0.15 dB lower.
- **Zero Latency switched while sound plays** keeps the level. Switching it off leaves about 10 ms of silence at the defaults.
- **Key Boost that moves, or comes back from 0 dB.** The sections no longer react to a level that is not there.
- **VST3: Zero Latency and Delta sent at the first sample** count from that sample.

## Known

- With no audio device open, REAPER passes a changed Zero Latency or Look-Ahead to the VST3, the CLAP and the AU only in the
  next render. That render is shifted by the difference, the one after it is in time; the LV2 is in time in both. With an
  audio device open, the delay shown changes at once and every render is in time (VST3, CLAP, AU).

## Not run here

- The signed bundles and the installers, which do not exist yet.
- Pro Tools (1.1.0 was checked there), Logic Pro (not installed), any host on Windows and Linux, a Mac with an Intel processor.
