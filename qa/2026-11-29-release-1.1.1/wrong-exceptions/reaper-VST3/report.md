# Plugin QA: VST3: OpenDynamics (OpenGrid)

| Check | Status | Detail |
|---|---|---|
| loads | PASS | VST3: OpenDynamics (OpenGrid), 112 parameters |
| finite output | PASS | peak -7.7 dBFS |
| not silent | PASS | rms -22.1 dBFS |
| deterministic render | PASS | repeat differs by -240.0 dB |
| editor opens | PASS | 1040x773, 2.9% animates by itself |
| every parameter changes the sound | PASS |  |
| every parameter is shown in the GUI | PASS |  |
| state survives save and reopen | PASS |  |
| editor reopens | PASS | 5 close/open cycles |

| # | Parameter | Context | Audio | Visual |
|---|---|---|---|---|
| 0 | Input Gain |  | ok (-3.5 dB) | ok (6.251%) |
| 1 | Output Gain |  | ok (-0.6 dB) | ok (7.075%) |
| 2 | Zero Latency |  | ok (-9.3 dB) | ok (7.049%) |
| 3 | Auto Gain |  | ok (-11.5 dB) | ok (7.342%) |
| 4 | Delta |  | ok (-3.5 dB) | ok (7.211%) |
| 5 | Gate / Expander On |  | ok (-7.5 dB) | ok (6.388%) |
| 6 | Gate / Expander Mode | Gate / Expander On=1random state 1 | CONDITIONAL (2.5 dB) | ok (7.832%) |
| 7 | Gate / Expander Threshold | Gate / Expander On=1 | ok (-9.1 dB) | ok (7.120%) |
| 8 | Gate / Expander Ratio | Gate / Expander On=1, Gate / Expander Mode=1 | ok (-11.6 dB) | ok (9.216%) |
| 9 | Gate / Expander Range | Gate / Expander On=1 | ok (-11.6 dB) | ok (9.886%) |
| 10 | Gate / Expander Knee | Gate / Expander On=1, Gate / Expander Mode=1 | ok (-86.4 dB) | ok (6.760%) |
| 11 | Gate / Expander Hysteresis | Gate / Expander On=1random state 1 | CONDITIONAL (2.2 dB) | ok (9.651%) |
| 12 | Gate / Expander Attack | Gate / Expander On=1 | ok (-9.1 dB) | ok (9.008%) |
| 13 | Gate / Expander Hold | Gate / Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (7.535%) |
| 14 | Gate / Expander Release | Gate / Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (8.269%) |
| 15 | Gate / Expander Detector | Gate / Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (8.162%) |
| 16 | Gate / Expander RMS Window | Gate / Expander On=1, Gate / Expander Detector=1 | ok (-44.0 dB) | ok (8.270%) |
| 17 | Gate / Expander Look-Ahead | Gate / Expander On=1 | ok (-6.2 dB) | ok (9.735%) |
| 18 | Gate / Expander Stereo Link | Gate / Expander On=1 | ok (-10.4 dB) | ok (8.787%) |
| 19 | Gate / Expander Key Source |  | excused (-20.1 dB) | ok (6.588%) |
| 20 | Gate / Expander Key High-Pass | Gate / Expander On=1 | ok (-17.7 dB) | ok (8.077%) |
| 21 | Gate / Expander Key Low-Pass | Gate / Expander On=1 | ok (-17.8 dB) | ok (9.220%) |
| 22 | Gate / Expander Auto Attack | Gate / Expander On=1 | ok (-24.9 dB) | ok (8.149%) |
| 23 | Gate / Expander Auto Release | Gate / Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (8.728%) |
| 24 | Gate / Expander Key Boost Freq | Gate / Expander On=1, Gate / Expander Key Boost=1random state 1 | CONDITIONAL (2.1 dB) | ok (10.223%) |
| 25 | Gate / Expander Key Boost | Gate / Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (8.381%) |
| 26 | Gate / Expander Key Boost Q | Gate / Expander On=1, Gate / Expander Key Boost=1random state 1 | CONDITIONAL (2.1 dB) | ok (8.507%) |
| 27 | Compressor On |  | ok (-10.6 dB) | ok (4.611%) |
| 28 | Compressor Threshold |  | ok (-10.1 dB) | ok (10.658%) |
| 29 | Compressor Ratio |  | ok (-10.6 dB) | ok (8.100%) |
| 30 | Compressor Knee |  | ok (-35.1 dB) | ok (6.504%) |
| 31 | Compressor Attack |  | ok (-11.8 dB) | ok (6.153%) |
| 32 | Compressor Release |  | ok (-18.5 dB) | ok (6.210%) |
| 33 | Compressor Detector |  | ok (-15.4 dB) | ok (5.751%) |
| 34 | Compressor RMS Window | Compressor Detector=1 | ok (-16.1 dB) | ok (6.374%) |
| 35 | Compressor Look-Ahead |  | ok (-4.7 dB) | ok (5.517%) |
| 36 | Compressor Stereo Link |  | ok (-8.4 dB) | ok (6.537%) |
| 37 | Compressor Key Source |  | excused (-10.6 dB) | ok (3.960%) |
| 38 | Compressor Key High-Pass |  | ok (-12.3 dB) | ok (6.304%) |
| 39 | Compressor Key Low-Pass |  | ok (-12.6 dB) | ok (5.754%) |
| 40 | Compressor Make-Up |  | ok (-2.5 dB) | ok (6.749%) |
| 41 | Compressor Mix |  | ok (-3.6 dB) | ok (6.262%) |
| 42 | Compressor Auto Attack |  | ok (-19.4 dB) | ok (7.736%) |
| 43 | Compressor Auto Release |  | ok (-32.0 dB) | ok (6.125%) |
| 44 | Compressor Key Boost Freq | Compressor Key Boost=1 | ok (-14.1 dB) | ok (7.533%) |
| 45 | Compressor Key Boost |  | ok (-13.8 dB) | ok (5.887%) |
| 46 | Compressor Key Boost Q | Compressor Key Boost=1 | ok (-17.4 dB) | ok (8.644%) |
| 47 | De-Expander On | random state 1 | CONDITIONAL (2.5 dB) | ok (6.877%) |
| 48 | De-Expander Threshold | De-Expander On=1 | ok (-4.7 dB) | ok (10.071%) |
| 49 | De-Expander Ratio | De-Expander On=1random state 1 | CONDITIONAL (2.6 dB) | ok (8.038%) |
| 50 | De-Expander Range | De-Expander On=1random state 1 | CONDITIONAL (2.6 dB) | ok (8.985%) |
| 51 | De-Expander Knee | De-Expander On=1random state 1 | CONDITIONAL (2.2 dB) | ok (8.004%) |
| 52 | De-Expander Floor | De-Expander On=1random state 1 | CONDITIONAL (2.1 dB) | ok (7.537%) |
| 53 | De-Expander Attack | De-Expander On=1 | ok (-5.9 dB) | ok (7.813%) |
| 54 | De-Expander Hold | De-Expander On=1random state 1 | CONDITIONAL (2.5 dB) | ok (7.650%) |
| 55 | De-Expander Release | De-Expander On=1random state 1 | CONDITIONAL (2.3 dB) | ok (8.796%) |
| 56 | De-Expander Detector | De-Expander On=1random state 1 | CONDITIONAL (2.2 dB) | ok (9.237%) |
| 57 | De-Expander RMS Window | De-Expander On=1, De-Expander Detector=1 | ok (-25.7 dB) | ok (7.144%) |
| 58 | De-Expander Look-Ahead | De-Expander On=1 | ok (-5.6 dB) | ok (3.733%) |
| 59 | De-Expander Stereo Link | De-Expander On=1 | ok (-8.4 dB) | ok (7.723%) |
| 60 | De-Expander Key Source |  | excused (-240.0 dB) | ok (5.036%) |
| 61 | De-Expander Key High-Pass | De-Expander On=1 | ok (-9.9 dB) | ok (10.445%) |
| 62 | De-Expander Key Low-Pass | De-Expander On=1 | ok (-16.3 dB) | ok (9.333%) |
| 63 | De-Expander Mix | De-Expander On=1random state 1 | CONDITIONAL (2.6 dB) | ok (7.954%) |
| 64 | De-Expander Auto Attack | De-Expander On=1random state 1 | CONDITIONAL (2.2 dB) | ok (7.196%) |
| 65 | De-Expander Auto Release | De-Expander On=1random state 1 | CONDITIONAL (2.2 dB) | ok (7.095%) |
| 66 | De-Expander Key Boost Freq | De-Expander On=1, De-Expander Key Boost=1random state 1 | CONDITIONAL (2.2 dB) | ok (8.132%) |
| 67 | De-Expander Key Boost | De-Expander On=1 | ok (-44.1 dB) | ok (7.291%) |
| 68 | De-Expander Key Boost Q | De-Expander On=1, De-Expander Key Boost=1random state 1 | CONDITIONAL (2.2 dB) | ok (8.502%) |
| 69 | Decompressor On |  | ok (-15.5 dB) | ok (7.214%) |
| 70 | Decompressor Threshold | Decompressor On=1 | ok (-18.5 dB) | ok (6.977%) |
| 71 | Decompressor Ratio | Decompressor On=1 | ok (-8.6 dB) | ok (9.310%) |
| 72 | Decompressor Range | Decompressor On=1, Decompressor Match=0 | ok (-8.4 dB) | ok (7.622%) |
| 73 | Decompressor Knee | Decompressor On=1 | ok (-13.1 dB) | ok (7.936%) |
| 74 | Decompressor Attack | Decompressor On=1 | ok (-8.6 dB) | ok (8.295%) |
| 75 | Decompressor Release | Decompressor On=1 | ok (-58.8 dB) | ok (7.099%) |
| 76 | Decompressor Detector | Decompressor On=1 | ok (-23.0 dB) | ok (7.870%) |
| 77 | Decompressor RMS Window | Decompressor On=1, Decompressor Detector=0.5 | ok (-11.1 dB) | ok (8.393%) |
| 78 | Decompressor Transient Crest | Decompressor On=1, Decompressor Detector=1 | ok (-14.7 dB) | ok (7.853%) |
| 79 | Decompressor Look-Ahead | Decompressor On=1 | ok (0.4 dB) | ok (8.152%) |
| 80 | Decompressor Stereo Link | Decompressor On=1 | ok (-2.8 dB) | ok (7.239%) |
| 81 | Decompressor Key Source |  | excused (-13.2 dB) | ok (6.342%) |
| 82 | Decompressor Key High-Pass | Decompressor On=1 | ok (-13.4 dB) | ok (9.088%) |
| 83 | Decompressor Key Low-Pass | Decompressor On=1 | ok (-8.7 dB) | ok (8.156%) |
| 84 | Decompressor Mix | Decompressor On=1 | ok (-12.2 dB) | ok (7.708%) |
| 85 | Decompressor Ceiling | Decompressor On=1 | ok (-16.6 dB) | ok (8.876%) |
| 86 | Decompressor Ceiling Level | Decompressor On=1, Decompressor Ceiling=1 | ok (-4.6 dB) | ok (8.236%) |
| 87 | Decompressor Ceiling Type | Decompressor On=1, Decompressor Ceiling=1 | ok (-29.7 dB) | ok (8.398%) |
| 88 | Decompressor Output Trim | Decompressor On=1 | ok (-6.6 dB) | ok (7.008%) |
| 89 | Decompressor Match | Decompressor On=1 | ok (-8.6 dB) | ok (8.446%) |
| 90 | Decompressor Match Target Crest | Decompressor On=1, Decompressor Match=1 | ok (-25.0 dB) | ok (9.215%) |
| 91 | Decompressor Auto Attack | Decompressor On=1 | ok (-79.6 dB) | ok (9.504%) |
| 92 | Decompressor Auto Release | Decompressor On=1 | ok (-63.5 dB) | ok (8.482%) |
| 93 | Decompressor Key Boost Freq | Decompressor On=1, Decompressor Key Boost=1 | ok (-59.0 dB) | ok (8.746%) |
| 94 | Decompressor Key Boost | Decompressor On=1 | ok (-14.6 dB) | ok (8.376%) |
| 95 | Decompressor Key Boost Q | Decompressor On=1, Decompressor Key Boost=1 | ok (-64.5 dB) | ok (8.121%) |
| 96 | Limiter On |  | ok (-10.6 dB) | ok (6.203%) |
| 97 | Limiter Threshold |  | ok (-2.5 dB) | ok (5.945%) |
| 98 | Limiter Ceiling |  | ok (-8.6 dB) | ok (5.387%) |
| 99 | Limiter Attack |  | ok (-44.1 dB) | ok (5.719%) |
| 100 | Limiter Release | Limiter Clean=0random state 1 | CONDITIONAL (2.1 dB) | ok (7.031%) |
| 101 | Limiter Stereo Link | random state 1 | CONDITIONAL (2.1 dB) | ok (5.744%) |
| 102 | Limiter Clean | random state 1 | CONDITIONAL (2.8 dB) | ok (5.846%) |
| 103 | Limiter Bass Hold | random state 1 | CONDITIONAL (2.9 dB) | ok (5.963%) |
| 104 | Limiter Auto Attack | random state 1 | CONDITIONAL (2.1 dB) | ok (6.065%) |
| 105 | Limiter Auto Release | Limiter Clean=0random state 1 | CONDITIONAL (2.1 dB) | ok (6.972%) |
| 106 | Auto Target | random state 1 | CONDITIONAL (2.1 dB) | ok (6.340%) |
| 107 | Auto Ceiling | random state 1 | CONDITIONAL (2.1 dB) | ok (6.013%) |
| 108 | Bypass |  | ok (-9.0 dB) | ok (6.750%) |
| 109 | Bypass |  | ok (-9.0 dB) | ok (5.248%) |
| 110 | Wet |  | ok (-9.0 dB) | ok (5.669%) |
| 111 | Delta |  | ok (-3.5 dB) | ok (6.361%) |
