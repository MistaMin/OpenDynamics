# OpenDynamics User Manual

OpenDynamics is a dynamics processor by OpenGrid: five sections in one plugin, each a pure gain stage with a real static
curve. A steady tone passes through it without added harmonics; only its level changes.

![The Compressor page](images/comp-light.png)

## Signal flow

The sections run in this order. Each has its own tab and its own On switch; a section that is off passes the signal
untouched.

| Order | Section | What it does |
|---|---|---|
| 1 | Decompressor | Upward expansion above the threshold: brings back transients that earlier compression flattened. Optional sample- or true-peak ceiling and crest matching |
| 2 | Gate / Expander | A gate with range, hysteresis and hold, or a downward expander with ratio and knee |
| 3 | Compressor | Feed-forward compression, soft knee centred on the threshold, exact ratio, make-up and mix |
| 4 | De-Expander | Upward compression of quiet passages below the threshold, above a floor |
| 5 | Limiter | A peak limiter. Clean mode holds the reduction over bass cycles and sets the release from the programme's crest factor |

New instances start with the Compressor and the Limiter on.

## The window

- **Tabs** along the top select a section. The dot on a tab is lit when that section is on.
- **Input and output** strips on the left and right: level meters and the Input Gain and Output Gain knobs (-24 to 24 dB).
- **Section bar:** the section's ON switch, LOUDNESS (Auto Loudness, below) and the global DELTA, AUTO GAIN and ZERO
  LATENCY switches.
- **Panels:** SHAPE, TIMING, SIDECHAIN (and CEILING on the Decompressor) open sliders for the less frequent controls. Click
  the panel's button again, or elsewhere, to close it.
- **Readouts:** the current gain reduction (GR) and, while Auto Gain is on, the gain it applies.
- **Display:** the static curve (input level against output level, with a dot at the present level) inside a four-second
  history of the input, the output and the gain reduction. Below it, **Energy change by frequency** shows, band by band,
  how much energy the section removed (red) or added.
- **3D VIEW** turns the display into a 3D spectrum of the full band (20 Hz to 20 kHz) over the last seconds, newest at
  the front. Colour shows energy, from quiet to loud; gain reduction is drawn in one fixed red. The history moves to the
  lane below.
- **Main knobs** along the bottom: the section's most used controls.
- **THEME** switches between seven colour themes: Light, Dark, Graphite, Paper, Slate, Neon and Rosé.

![The 3D view](images/comp-3d-dark.png)

Values show in whole dB and whole ratios. Times below 1 ms show in microseconds, frequencies from 1000 Hz in kHz. You
can type a value into a host's parameter field in the same form (`-18 dB`, `4:1`, `500 µs` or `500 us`, `2.5 kHz`).

## Global controls

| Control | What it does |
|---|---|
| Input Gain, Output Gain | Level into and out of the chain, -24 to 24 dB |
| Zero Latency | Drops every section's look-ahead, so the plugin reports no latency. Sections then react from the first sample of a peak instead of landing on it |
| Auto Gain | Matches the output loudness to the input (BS.1770 weighting, three-second average, up to ±24 dB), so you hear the processing, not the level change. A listening aid: switch it off before you print |
| Delta | Plays only what the sections changed: the output minus the latency-aligned input. Switch it off before you print |

## Controls common to every section

| Control | What it does |
|---|---|
| Threshold | The level where the section starts to act |
| Ratio | The slope of the curve beyond the threshold |
| Knee | The width in dB of the soft knee, centred on the threshold |
| Attack, Release | How fast the gain moves towards more and less reduction |
| Auto Attack, Auto Release | Adapt attack and release to the programme: in the Compressor, the Decompressor and the Limiter they are faster on short peaks and slower on sustained material. The Gate / Expander and the De-Expander work on the quiet passages, so there it is the other way round: slower for a short peak in a quiet passage, faster after a long loud one |
| Look-Ahead | Delays the audio so the gain is in place on a transient's first sample. Adds latency; ignored under Zero Latency |
| Stereo Link | 100% acts on both channels together, 0% on each channel by itself |
| Detector | Peak or RMS (and Transient on the Decompressor) |
| RMS Window | The averaging time of the RMS detector |
| Key | Internal (the section's own input) or External (the plugin's sidechain input) |
| Key HP, Key LP | High-pass and low-pass filters on the key signal |
| Key Boost, Boost Freq, Boost Q | A bell on the key signal, to make the section listen more (or less) to one frequency range. HP, LP and the bell work at the same time |
| Mix | Blends the processed signal with the dry signal (where the section has it) |

The external key is available where the host offers a sidechain input to the plugin. Send a signal there first: with
nothing connected, a section with an external key can hear silence, so the Gate closes and the Compressor does nothing.

## Decompressor

![Decompressor with the CEILING panel](images/decomp-ceiling-light.png)

Raises the level above the threshold by the ratio 1:x (1:2 doubles the distance above the threshold in dB), up to
**Range**. With the **Transient** detector the threshold rides **Crest** dB above the programme's body (its slow RMS
level), so the section lifts the attacks that stand out from the body and leaves sustained notes. **Output Trim** lowers the result.

The CEILING panel:

- **Ceiling** on: the output never passes **Ceiling Level**, measured as **Sample peak** or **True peak**.
- **Match** on: the section sets its own amount so the programme's crest factor reaches **Match Crest**.

## Gate / Expander

![Gate / Expander](images/gate-dark.png)

**Mode** Gate closes by up to **Range** when the level falls below the threshold; **Hysteresis** opens it a few dB
higher than it closes, and **Hold** keeps it open for a time after the level falls. **Mode** Expander lowers quiet
passages by the ratio, with a knee, also limited by Range.

## Compressor

![Compressor with the SIDECHAIN panel](images/comp-sidechain-light.png)

Feed-forward compression with an exact ratio above the knee. **Make-Up** raises the output after compression; **Mix**
gives parallel compression.

## De-Expander

![De-Expander with the SHAPE panel](images/deexp-shape-light.png)

Raises quiet passages below the threshold towards it, by the ratio, by up to **Range**. Material at or below **Floor** (noise,
room tone) is not raised.

## Limiter

![Limiter with the TIMING panel](images/limit-timing-dark.png)

A peak limiter that keeps the output under **Ceiling**; **Threshold** sets how hard the signal is pushed into it.
**Clean** (on by default) holds the gain over a whole bass cycle (up to **Bass Hold**) so low notes are not distorted by
the gain moving inside the waveform, and sets the release from the programme's crest factor. With Clean on, the release
is always automatic; Release and Auto Release apply with Clean off.

## Auto Loudness

![The Auto Loudness panel](images/comp-auto-light.png)

**LOUDNESS** in the section bar opens the Auto Loudness panel. It sets all five sections so the output reaches a
loudness target under a true-peak ceiling, and writes the result into the sections' own controls, where you can see
and change every value.

| Control | What it does |
|---|---|
| Target | The integrated loudness to reach, -30 to -6 LUFS (default -14) |
| Ceiling | The highest true peak, -3.0 to 0.0 dBTP in tenths (default -1.0) |
| LEARN | Measures the input and the output while the song plays (BS.1770 loudness, loudness range, true peak, quiet and loud passages). Click again to stop |
| APPLY | Plans the five sections from the measurement and sets them |

What Apply asks of each section: the Decompressor gives back transients a squashed programme lost; the Gate /
Expander pulls a noise floor down; the Compressor narrows a wide loudness range or shares the peaks with the limiter;
the De-Expander lifts quiet passages; the Limiter takes the level to the target and keeps true peaks under the
ceiling. The gain goes through the limiter first, then Input Gain; a programme louder than the target is turned down
with Output Gain.

Without ARA: play the song with LEARN on, then APPLY. LEARN and APPLY again measures the result and corrects it; two
or three rounds land within a dB of the target. With very quiet, bright sound the true peak can end up to 1 dB over the
ceiling after the first APPLY, 0.4 dB after the second and 0.2 dB after the third, so LEARN and APPLY again until it
stays under.

With ARA (macOS: VST3, Audio Unit and CLAP; Windows and Linux: VST3; in a host that supports ARA 2): the host gives OpenDynamics each clip's
whole audio. The panel shows the selected clip's loudness (with no selection, the newest clip), and APPLY renders the
whole clip through the sections in the background, measures it and corrects until it lands on the target, then sets
the controls. No playing is needed. Select another clip in the host to work on it. The plugin processes the track as it
does without ARA, with its own controls and automation.

Without ARA, a clip can also be dropped on the window: drag it from the host (Pro Tools 2024.10 or later renders the
clip, with its clip gain and effects, to a file when it is dropped on a plug-in window) or from the Finder. WAV and AIFF
files are read. The panel shows the dropped clip, and APPLY fits it as it does an ARA clip.

Very loud targets under a tight ceiling (for example -9 LUFS at -0.5 dBTP) are not reached on bright material: the
limiter limits sample peaks, and the peaks between samples need a true-peak limiter.

## Formats and hosts

- macOS 11 or later, Apple silicon and Intel: VST3, Audio Unit and CLAP (each with ARA 2), LV2 and AAX (Pro Tools).
- Windows 10 or later, x64: VST3 (with ARA 2), CLAP and LV2.
- Linux x86_64: VST3 (with ARA 2), CLAP and LV2.

## Licence

Every parameter with its range and default is listed in the parameter reference that follows (`docs/PARAMETERS.md`).

The source code is MIT licensed. The official binaries are freeware under `BINARY_LICENSE.txt`. Third-party components
and their licences are listed in `THIRD_PARTY_LICENSES.md`. Copyright (c) 2026 Marcos Quirino Deida.

VST is a trademark of Steinberg Media Technologies GmbH. Audio Units is a trademark of Apple Inc. AAX and Pro Tools are
trademarks of Avid Technology, Inc. ARA Audio Random Access is a trademark of Celemony Software GmbH.
