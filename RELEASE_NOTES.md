# OpenDynamics 1.1.1

OpenDynamics is a dynamics processor by OpenGrid: Decompressor, Gate / Expander, Compressor, De-Expander and Limiter
in one plugin, each a pure gain stage with an exact static curve.

## What is new

- Audio Unit: the sidechain input is there from the start, so a host that only reads the number of inputs (Logic)
  offers it for the external key.
- macOS editor: a control's highlight clears when the pointer leaves the window.
- Built against OpenPluginSDK 247999b. The sound, the parameters and saved sessions are the same as in 1.1.0; sessions
  from 1.1.0 and 1.0.0 Beta open with their settings.
- For what 1.1.0 added (Auto Loudness, ARA 2, clip drag and drop), see the
  [1.1.0 release](https://github.com/MistaMin/OpenDynamics/releases/tag/v1.1.0) and `CHANGELOG.md`.

## Formats and requirements

| Download | System | Formats |
|---|---|---|
| `OpenDynamics-1.1.1-macos.pkg` | macOS 11 or later, Apple silicon and Intel | VST3, Audio Unit, CLAP (each with ARA 2), LV2, AAX |
| `OpenDynamics-1.1.1-windows-x64-setup.exe` | Windows 10 or later, x64 | VST3 (with ARA 2), CLAP, LV2 |
| `OpenDynamics-1.1.1-linux-x86_64.tar.gz` | Linux x86_64 | VST3 (with ARA 2), CLAP, LV2 |

No standalone app.

## Install

- **macOS:** open the `.pkg` and choose the formats. It is signed with Developer ID and notarized by Apple; the AAX is
  signed with PACE Eden. Plugins go to `/Library/Audio/Plug-Ins` and the AAX to
  `/Library/Application Support/Avid/Audio/Plug-Ins`.
- **Windows:** run the setup and choose the formats; they go to `Common Files\VST3`, `CLAP` and `LV2`. The installer is
  not code-signed, so SmartScreen may ask before it runs.
- **Linux:** `sudo tar -xzf OpenDynamics-1.1.1-linux-x86_64.tar.gz -C /` installs to `/usr/lib/vst3`, `clap` and
  `lv2`; or copy the bundles to `~/.vst3`, `~/.clap` and `~/.lv2`.

## Checks this release passed (macOS)

- The OpenPluginSDK test list on the release commit: realtime lint, clippy, every test of the crate with the SDK's
  conformance kit, soak over 200 seeds, strict fuzz, and the bench against its baseline.
- Validators: auval, pluginval at strictness 10 (VST3 and Audio Unit), clap-validator, AAX Validator 6 of 6.
- Host tests in REAPER (VST3, CLAP) and OpenGrid9 (Audio Unit, LV2): load, sound, every parameter changes the sound,
  save and reopen, editor open and close; in REAPER also every parameter is shown in the editor.
- The Audio Unit reports two inputs to auval, the second named "Sidechain" (1.1.0: one).
- Windows and Linux: built and tested by GitHub Actions (automated tests and the ARA SDK test host).

## Known limits

- In host tests, a run now and then goes silent part of the way through (seen for 1.1.0 in REAPER, VST3 and CLAP;
  the reruns passed). Both times no audio reached the plugin's processing, which points at the host, but the cause is
  not proven. Reloading the plugin brings the sound back. For 1.1.1, one OpenGrid9 LV2 run had two renders of the same
  settings differ (by -44 dB); the rerun matched exactly. The cause is not known.
- In REAPER, a VST3 instance reports a Zero Latency change one render late; CLAP reports it at once.
- Switching Zero Latency during playback restarts the sections, so the level rises for a moment until they catch up.
- Very loud targets under a tight ceiling (for example -9 LUFS at -0.5 dBTP) are not reached on bright material: the
  limiter limits sample peaks, not the peaks between samples.
- 1.1.1 has not been tested in Pro Tools; 1.1.0 was (a 1.0.0 Beta session opens with its settings, the editor and Zero
  Latency act at once, save and reopen). The 1.1.1 AAX passed the AAX Validator.
- Logic Pro has not been tested, so the sidechain input there is checked only through auval.
- The Windows and Linux builds have not been tested in a host. Hosts not named above have not been tested.

## Files

- `OpenDynamics-1.1.1-macos.pkg`, `OpenDynamics-1.1.1-windows-x64-setup.exe`,
  `OpenDynamics-1.1.1-linux-x86_64.tar.gz`, each with a `.sha256` file
- `OpenDynamics-1.1.1-User-Manual.pdf`
- `opengrid-manifest.json`

Source: MIT. Official binaries: freeware under `BINARY_LICENSE.txt`. VST is a trademark of Steinberg Media Technologies
GmbH. Audio Units is a trademark of Apple Inc. AAX and Pro Tools are trademarks of Avid Technology, Inc.
