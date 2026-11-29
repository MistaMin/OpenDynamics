# Release build QA, 2026-11-29: OpenDynamics 1.1.1

Source: 78e9622 (version 1.1.1, OpenPluginSDK 247999b), built on the owner's Mac (Apple silicon, macOS 15): universal
x86_64 + arm64, minimum 11.0, all five formats. Windows x64 and Linux x86_64: GitHub Actions run 46202583627 at 78e9622
(branch `release-1.1.1`). No source change since 1.1.0 (`git diff v1.1.0 78e9622 -- src crates tests installer docs
tools Licenses` is empty); what changed is the SDK: the Audio Unit starts with its sidechain input element, and the
macOS editor clears hover when the pointer leaves. Code QA of the port: `qa/2026-11-28-sdk-247999b`.

| Check | Result |
|---|---|
| Test list on 78e9622 (lint, clippy, tests, soak, strict fuzz, bench), `commit-test.out` | PASS |
| Soak over 200 seeds on 78e9622 (338 s), `soak200.out` | PASS |
| Identity against 1.1.0: no source change, so ids, parameters and state are as in 1.1.0; 108 plugin parameters in OpenGrid9 AU, 112 in REAPER VST3 (+4 REAPER) | PASS |
| Version: AU 65793 (1.1.1), bundles 1.1.1 | PASS |
| Build: five formats, both slices, minos 11.0; SDK HEAD = 247999b | PASS |
| AAX: PACE signed (Signing Only, 3C6EF8C0-...), wraptool verify; AAX Validator 6/6 on the signed bundle (log local only; a first run lost 2 tests to another session's validator on the same port, rerun alone) | PASS |
| Installer: Developer ID signed, notarized ("Accepted"), stapled, `spctl` "Notarized Developer ID" | PASS |
| auval: 2 known warnings (Tail Time; Make-Up -0.000000), default input bus count 2 ("Sidechain") | PASS |
| pluginval strictness 10, VST3 and AU; clap-validator 34 passed, 0 failed, 10 skipped | PASS |
| REAPER VST3 and CLAP on the signed bundles: every check (editor, GUI sweep included), 17 CONDITIONAL each | PASS |
| OpenGrid9 AU (19 CONDITIONAL) and LV2 on the signed bundles: every check | PASS |
| Unconnected AU sidechain: the shell plans the layout without it unless element 1 `IsActive()`, and passes no sidechain then (`native/au/OpenPluginAU.cpp` at 247999b), so Key Source External falls back to the section's own input as in 1.1.0 | read |
| Manual PDF: 13 pages; text the same as 1.1.0's but for the version in the page header (docs unchanged) | PASS |
| CI Windows x64 and Linux x86_64: 24 test suites each, 0 failed; ARA SDK TestHost exit 0, 12 test cases, 0 violations; Inno Setup installer; archive | PASS |
| Checksums of the CI files match their `.sha256`; Linux archive has only `usr/lib/{vst3,clap,lv2}` and `usr/share/doc`, no `._`, `.DS_Store` or `Thumbs.db` | PASS |
| Pro Tools on the 1.1.1 AAX | not run (1.1.0 was checked in Pro Tools; the AAX shell change in this SDK range applies parameter events in the host's value space, no change for OpenDynamics) |
| Logic Pro (the sidechain menu) | not run: Logic is not installed |
| Windows and Linux in a host | not tested |

## The first host runs used the wrong exceptions file

The first REAPER VST3, OpenGrid9 AU and LV2 runs (`wrong-exceptions/`, local only) used
`qa/2026-11-24-qa/reaper/exceptions.txt`, which the project profile named. 1.1.0 was tested with
`qa/2026-11-25-auto-loudness-ara/exceptions.txt`, which adds a Gate threshold that OpenGrid9's signal crosses, a Limiter
threshold for Release and Auto Release, and excuses Auto Target and Auto Ceiling. OpenGrid9 AU then reported 14
parameters DEAD: exactly the ones whose context differs between the two files. With the right file every check passed.
The profile now names the right file.

In that first set, OpenGrid9 LV2 also had two renders of the same settings differ by -44 dB (deterministic render,
which the exceptions file does not touch); the rerun matched to -240 dB. The cause is not known.

Release files (`dist/release-1.1.1/`):

| File | Size | SHA-256 |
|---|---|---|
| OpenDynamics-1.1.1-macos.pkg | 9622741 | 4cb7c5d975bb9af0f10ae5d42cf46388214b0ffa5e4cd4ad48717fde17072687 |
| OpenDynamics-1.1.1-windows-x64-setup.exe | 2888420 | see `.sha256` (e7734f1ef78c...) |
| OpenDynamics-1.1.1-linux-x86_64.tar.gz | 5688328 | see `.sha256` (6c31be2c7208...) |
