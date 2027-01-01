# Changelog

## 1.1.2 (unreleased)

- CLAP: the sidechain input for the external key is there from the start, also in REAPER, which had none. Until now a
  session with a key set to External used the section's own input there; it listens to the sidechain now, and hears
  silence while nothing is connected, as the VST3 does. Set such a key to Internal to keep the old sound.
- External key: the Gate, the Compressor and the De-Expander react in step with the key. They reacted early, by the delay
  of the sections before them (4 to 8 ms at the defaults, nothing with Zero Latency on). The internal key is unchanged.
- Zero Latency: switching it while sound plays keeps the level. Every section started again from no gain, so the sound
  came back with a click and too loud, by as much as the sections had turned it down, until they caught up. Switching it
  off leaves a gap of about 10 ms at the defaults, while the delays fill.
- Delta: switching Zero Latency no longer lets the input through for a moment (25 ms at the defaults).
- Key Boost: moving or automating Boost Freq no longer makes a section react to a level that is not there. A jump from
  10 kHz to 100 Hz at +6 dB made the Compressor press 18 dB too much and opened the Gate by 30 dB, and fast jumps could
  leave a section broken until playback started again. Settings that stand still sound as before.
- Key Boost: turned up again from 0 dB, it no longer starts with the level of the moment it was turned down.
- Auto Gain compares the input and the output of the same moment, and waits while the output is silent. The sound was too
  loud for a moment: up to 3 dB at the start of a render, 1.5 dB after a long pause, 12 dB after a Gate had been closed
  over quiet sound for 20 seconds.
- VST3, CLAP and Audio Unit: a render that starts the moment a session opens (a render queue, the command line) is in time
  with any setting of Zero Latency and Look-Ahead. It was shifted by the difference from the defaults (10 ms with Zero
  Latency on, in the VST3 more), and in the Audio Unit it could jump into place in the middle.
- Audio Unit, AAX and LV2: the first moment of playback or a render runs on the session's settings, where it could run on
  the defaults.
- Audio Unit: a change made before the host starts the audio is kept in the saved session.
- AAX: the external key stays in step in host blocks over 2048 samples.
- VST3: a value sent at the first sample of playback or a render is in place from that sample, Zero Latency and Delta
  included, where the first moments could run on the previous value.
- ARA: a clip whose file has another sample rate than the session plays, where it was silent.
- An offline render no longer lets a block through unprocessed when the host saves in a loop on a busy machine.
- macOS: the editor opens in its own colours. It opened too dark and jumped to them within a second; the LV2 stayed dark
  until something in it was drawn again.
- A switch that has no effect at the moment shows its value in grey. The Decompressor's Ceiling Type and the Limiter's
  Auto Release looked off then, also when they were on.
- Windows: the editor keeps its size when it moves to a display with another scale, and a tooltip hides when the wheel or
  a key changes the value.
- Linux: the editor opens at the right size on high-resolution screens, following the host's scale.
- LV2: the editor shows its meters in REAPER, which gives the engine handle only to an editor that requires it.
- Builds against OpenPluginSDK 6322633. Parameters and saved state are unchanged.
- With Auto Gain on, every export starts the same. A second CLAP export began with the gain learned in the first or in
  playback. Playback keeps what Auto Gain has learned.
- VST3: an offline render starts on the session's settings, and no unprocessed input gets into it.
- CLAP: automating Zero Latency or Look-Ahead no longer lets unprocessed input into a render. In an offline render the
  host learns of the new latency only after the render, so the sound after the change stays shifted by the difference
  (10 ms for Zero Latency at the defaults, up to 10 ms for Look-Ahead) until its end.
- VST3 on Linux: closing the editor while the parameter menu is open no longer crashes REAPER, and Escape no longer opens
  a second menu.
- Windows and Linux: a control's hover highlight clears when the pointer leaves the editor.
- Manual: what Auto Attack and Auto Release do in every section. For the Gate / Expander and the De-Expander it said the
  opposite.
- The spectrum displays show the louder of the two channels at each frequency. Sound that is only in the stereo sides was
  missing from them, and sound in one channel read 6 dB low. Mono and centred sound reads as before, wide stereo sound reads
  higher (about 4 dB when the channels have nothing in common). The sound of the plugin is unchanged.

## 1.1.1 (2026-11-29)

- Audio Unit: the sidechain input is there from the start, so a host that only reads the number of inputs (Logic)
  offers it for the external key. With nothing connected the plugin works as before.
- macOS editor: a control's highlight clears when the pointer leaves the window.
- Builds against OpenPluginSDK 247999b. Besides the two changes above, the SDK applies a plain parameter event from the
  VST3, Audio Unit and AAX shells in the host's value space (no change for OpenDynamics, whose parameters are not
  normalized in the shells), and its conformance kit reports an output peak over the bound as a warning instead of a
  failure. No change to the sound, the parameters or saved state.

## 1.1.0 (2026-11-27)

- Auto Loudness: LOUDNESS in the section bar opens a panel that sets all five sections so the output reaches a loudness
  target (-30 to -6 LUFS) under a true-peak ceiling (-3.0 to 0.0 dBTP). LEARN measures while the song plays; APPLY plans
  the sections and writes their controls. Two new parameters, Auto Target and Auto Ceiling, after the existing ones.
- ARA 2 on macOS (VST3, Audio Unit, CLAP) and in the Windows and Linux VST3: the host hands over each clip's audio, the
  panel shows the selected clip, and APPLY fits the whole clip without playing it.
- A clip dropped on the window (from a host that renders it to a file on drop, or a WAV or AIFF file) is fitted like an
  ARA clip.
- Builds against OpenPluginSDK d93d926, which carries GoodLookin DRI in its own tree; the separate GoodLookin DRI
  checkout is no longer needed. The editor draws exactly as before. The macOS VST3, AU and AAX binaries export only
  their entry points and are smaller (AAX 3.5 MB, was 9.5 MB).
- Zero Latency switches as soon as its 5 ms dip ends, also in the middle of a host block. With large blocks the
  output used to stay silent for the rest of the block (up to about 85 ms at 4096 samples, 48 kHz).
- No allocation or file access on the audio thread: the diagnosis lines (non-finite output, silent output with input) are
  kept in a fixed buffer there and written to the log when the plugin is prepared again or closed.
- A denormal input carried through a delay no longer reaches the output (flushed at the end of each block).
- Hosts list the gate's parameters under "Gate & Expander": "Gate / Expander" was read as two levels with stray spaces.
  The parameter names are unchanged.
- Tests: the SDK's conformance kit (tests/conformance.rs), soak and strict fuzz (tests/soak.rs) and the bench
  (examples/bench.rs, bench/baseline.json). Test runs no longer write to the plugin's log (.cargo/config.toml).
- Test: every control, on every tab and panel, writes only the parameter its label names when it is dragged or clicked.
- Clippy clean with the current toolchain.

## 1.0.0 Beta (2026-11-25)

First public release.

- Five sections in signal order: Decompressor, Gate / Expander, Compressor, De-Expander and Limiter, each a pure gain stage
  with an exact static curve.
- Look-ahead on every section that lands the gain on a transient's first sample; Zero Latency drops it.
- Auto attack and auto release on every section.
- Sidechain on every section with a key: internal or external, through a high-pass, a low-pass and a bell at once.
- Limiter Clean mode: holds the reduction over bass cycles and sets the release from the programme's crest factor.
- Decompressor: Transient detector, sample- or true-peak ceiling, crest matching.
- Auto Gain (BS.1770-weighted loudness match) and Delta listening aids.
- Editor: static curve inside a four-second level history, energy change by frequency, 3D spectrum view, slider panels for
  the less used controls, seven themes. Host value text in whole dB and whole ratios, the same as the editor.
- macOS: VST3, Audio Unit, CLAP, LV2 and AAX, universal. Windows and Linux: VST3, CLAP and LV2.
