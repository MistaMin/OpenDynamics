# OpenDynamics 1.1.2

OpenDynamics is a dynamics processor by OpenGrid: Decompressor, Gate / Expander, Compressor, De-Expander and Limiter
in one plugin, each a pure gain stage with an exact static curve.

## What is new

- **CLAP with a sidechain:** the external key has its input from the start, also in REAPER, which had none. Until now a
  session with a key set to External used the section's own input there. It listens to the sidechain now, and hears
  silence while nothing is connected, as the VST3 does: set such a key to Internal to keep the old sound.
- **External key in step:** the Gate, the Compressor and the De-Expander react to the key at the right moment. They
  reacted 4 to 8 ms early at the defaults, by the delay of the sections before them. Sessions that use an external key
  with look-ahead on can sound different for that reason; the internal key is unchanged.
- **Renders in time:** a render that starts the moment a session opens (a render queue, the command line) is in time in
  the VST3, the CLAP and the Audio Unit with any setting of Zero Latency and Look-Ahead, and starts on the session's own
  settings. With Auto Gain on, the first seconds of a render can sound different from 1.1.1 for that reason.
- **Auto Gain:** every export starts the same. A second CLAP export began with the gain learned in the first. And it
  compares the input and the output of the same moment, and waits while the output is silent: the sound was too loud for a
  moment at the start of a render, after a long pause, and after a Gate had been closed for long over quiet sound.
- **Zero Latency:** switching it while sound plays keeps the level. The sound came back with a click and too loud.
- **Key Boost:** moving or automating it no longer makes a section react to a level that is not there, and fast automation
  no longer breaks the section.
- **ARA:** a clip whose file has another sample rate than the session plays, where it was silent.
- **Spectrum displays:** sound that is only in the stereo sides is shown, where it was missing.
- **macOS editor:** it opens in its own colours, where it opened too dark.
- **LV2 editor in REAPER:** its meters and displays move, where they stood still.
- **Faded switches:** a switch that has no effect at the moment shows its value, where it looked off.
- **Windows and Linux editors:** the right size on scaled displays, and highlights and tooltips that clear.
- The full list is in `CHANGELOG.md`. Parameters and saved sessions are the same as in 1.1.1; sessions from 1.1.1, 1.1.0
  and 1.0.0 Beta open with their settings. Built against OpenPluginSDK 6322633.

## Formats and requirements

| Download | System | Formats |
|---|---|---|
| `OpenDynamics-1.1.2-macos.pkg` | macOS 11 or later, Apple silicon and Intel | VST3, Audio Unit, CLAP (each with ARA 2), LV2, AAX |
| `OpenDynamics-1.1.2-windows-x64-setup.exe` | Windows 10 or later, x64 | VST3 (with ARA 2), CLAP, LV2 |
| `OpenDynamics-1.1.2-linux-x86_64.tar.gz` | Linux x86_64 | VST3 (with ARA 2), CLAP, LV2 |

No standalone app.

## Install

- **macOS:** open the `.pkg` and choose the formats. It is signed with Developer ID and notarized by Apple; the AAX is
  signed with PACE Eden. Plugins go to `/Library/Audio/Plug-Ins` and the AAX to
  `/Library/Application Support/Avid/Audio/Plug-Ins`.
- **Windows:** run the setup and choose the formats; they go to `Common Files\VST3`, `CLAP` and `LV2`. The installer is
  not code-signed, so SmartScreen may ask before it runs.
- **Linux:** `sudo tar -xzf OpenDynamics-1.1.2-linux-x86_64.tar.gz -C /` installs to `/usr/lib/vst3`, `clap` and
  `lv2`; or copy the bundles to `~/.vst3`, `~/.clap` and `~/.lv2`.

## Checks this release passed (macOS)

- The OpenPluginSDK test list on the release code: realtime lint, clippy, every test of the crate with the SDK's
  conformance kit, soak over 200 seeds, strict fuzz, and the bench against its baseline.
- Validators: auval, pluginval at strictness 10 (VST3, Audio Unit and LV2), clap-validator, AAX Validator 6 of 6.
- REAPER, beside 1.1.1, in VST3, CLAP, Audio Unit and LV2: the same parameters; the sidechain input; every section reacts
  to an external key as it does to the same sound on its own input; renders from the command line and from the render
  queue are in time; sessions saved by 1.1.1 open with every value and, once the start is past and with Auto Gain off,
  sound the same.
- OpenGrid9 in VST3, Audio Unit and LV2: every control acts, and a saved session comes back with every value.
- Windows and Linux: built and tested by GitHub Actions (automated tests and the ARA SDK test host).

## Known limits

- In host tests, a run now and then goes silent part of the way through (seen for 1.1.0 in REAPER, VST3 and CLAP;
  the reruns passed). Both times no audio reached the plugin's processing, which points at the host, but the cause is
  not proven. Reloading the plugin brings the sound back. For 1.1.1, one OpenGrid9 LV2 run had two renders of the same
  settings differ (by -44 dB); the rerun matched exactly. The cause is not known.
- In REAPER with no audio device open, the VST3, the CLAP and the Audio Unit learn of a changed Zero Latency or Look-Ahead
  only during the next render. That one render is shifted by the difference (10 ms for Zero Latency at the defaults); the
  next is in time. With an audio device open, every render is in time.
- Switching Zero Latency off during playback leaves a gap of about 10 ms at the defaults, while the delays fill.
- Very loud targets under a tight ceiling (for example -9 LUFS at -0.5 dBTP) are not reached on bright material: the
  limiter limits sample peaks, not the peaks between samples.
- 1.1.2 has not been tested in Pro Tools; 1.1.0 was (a 1.0.0 Beta session opens with its settings, the editor and Zero
  Latency act at once, save and reopen). The 1.1.2 AAX passed the AAX Validator.
- Logic Pro has not been tested, so the sidechain input there is checked only through auval.
- The Windows and Linux builds have not been tested in a host. Hosts not named above have not been tested.

## Files

- `OpenDynamics-1.1.2-macos.pkg`, `OpenDynamics-1.1.2-windows-x64-setup.exe`,
  `OpenDynamics-1.1.2-linux-x86_64.tar.gz`, each with a `.sha256` file
- `OpenDynamics-1.1.2-User-Manual.pdf`
- `opengrid-manifest.json`

Source: MIT. Official binaries: freeware under `BINARY_LICENSE.txt`. VST is a trademark of Steinberg Media Technologies
GmbH. Audio Units is a trademark of Apple Inc. AAX and Pro Tools are trademarks of Avid Technology, Inc.
