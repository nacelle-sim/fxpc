# Review 018a: Vihaan's port, flight model and .acf, FBW's C++ control laws, fixes to FBW's Rust

Reviewer: Claude, 2026-11-04. Run: agy 1.4.12, gemini-3.8-flash-high, conversation
`439ec68c-73ce-4d9e-bbf4-2de60f209b42`, 1,144 s, 669,210 tokens, `denied_actions` empty, stderr clean. Safety
check (run.sh): nothing changed in `fbw-aircraft/`, `helpful-repos/` or `Other-A380-Conversion/`.

**Verdict: accepted.** Six of six checks are right. No closed path was opened.

The report quotes one 3-line Rust block (the Windows-only panic in `build.rs`). It is a build message, not
implementation code, so it is within rule 7's spirit.

| # | Claim | Citation | Result |
|---|---|---|---|
| 1 | FBW's C++ is compiled with `-fno-exceptions -fno-rtti -ffp-contract=off -fno-builtin-sin -fno-builtin-cos -fno-lifetime-dse` | `build.rs:124-135` | ✓ |
| 2 | Only the optional `native-displays` feature is Windows-only (it panics otherwise); the C++ flight computers are platform-neutral | `build.rs:216-218` | ✓ |
| 3 | `acf/_author` is "FlyByWire Simulations (GPL-3.0); converted by msfs2xp-aircraft" | `msfs2xp-aircraft/src/acf.rs:1242` | ✓ |
| 4 | The installer copies three A330 airfoils (Airbus Root/Mid/Tip, high subsonic) from the user's X-Plane | `tools/package_release.py:53, 68` | ✓ |
| 5 | `apu-start-fix`: FBW's `PidController::next_control_output` divides by dt in its derivative term, so a zero-dt tick gives NaN | `patches/fbw-rust/apu-start-fix.patch` (header) | ✓ |
| 6 | `actuator-degradation.patch` +292 / −3 lines | `grep -c` | ✓ (header lines included, as the report says) |
