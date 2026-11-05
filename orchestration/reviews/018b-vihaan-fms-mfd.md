# Review 018b: Vihaan's port, the native FMS and MFD

Reviewer: Claude, 2026-11-04. Run: agy 1.4.12, gemini-3.8-flash-high, 1,512 s, 1,044,066 tokens, `denied_actions`
empty, stderr clean. Safety check: nothing changed in `fbw-aircraft/`, `helpful-repos/` or
`Other-A380-Conversion/`.

**Verdict: accepted.** Six of six checks are right. No closed path was opened.

| # | Claim | Citation | Result |
|---|---|---|---|
| 1 | The FMS reads nav data through a `NavDatabase` trait (airport, runways, departures, …) | `crates/fms/src/navdb.rs:161-173` | ✓ |
| 2 | Nav data comes from X-Plane's own files: `earth_nav`, `earth_fix`, `earth_awy`, `earth_hold`, `earth_aptmeta`, `user_nav`/`user_fix`, per-airport CIFP, with `Custom Data/` over `Resources/default data/` | `src/navdata/db.rs:190-198` | ✓ |
| 3 | VMCL 120 kt, VMCL2 145 kt "FCOM LIM-13", against FBW's 123 / 147 | `crates/fms_perf/src/constants.rs:10` | ✓ (`:10-12`) |
| 4 | `same.py` checks that two oracle runs are byte-identical | `tools/fms_oracle/same.py:5-10` | ✓ |
| 5 | `fms_vnav/src/flight_model.rs` is "Translated from FlyByWire's fmgc guidance/vnav/FlightModel.ts" | `crates/fms_vnav/src/flight_model.rs:1` | ✓ |
| 6 | `crates/fms` has 44 tests | `rg -c '#\[test\]'` | ✓ (44) |

**Provenance (Claude, from table 2).** A script mapped the 147 FBW files their FMS/MFD crates and plans cite to
FXPC's classify manifest (`out/work/classes.json`):

| Class | Files |
|---|---|
| PORTABLE (A32NX fmgc, row 16) | 54 |
| PORTABLE (row 15) | 3 |
| REIMPLEMENT (row 13: the A380X FMC and MFD on msfs-sdk) | 81 |
| EXCLUDED (row 11, Working Title) | 1 |
| Not in our upstream | 8 |

Their crates translate both kinds. FXPC's FMS ports the 57 PORTABLE files itself, from our upstream, crediting
FBW and Synaptic. It rebuilds the A380X FMC and MFD from the FCOM, with FBW's values only (`docs/10` §2).

Their MFD page crates rebuild FBW's MFD DOM from Chromium captures taken in MSFS. That is row-13 material, so it
is a reference for layout facts only.
