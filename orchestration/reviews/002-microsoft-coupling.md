# Review 002 — Microsoft / MSFS coupling

## Revision 1 (run 2026-10-07 21:58, gemini-3.1-pro-high)

**Verdict: rework (run ended before a report was written).**

- JSON result: conversation `018be3c4-4ac2-420d-8af0-82acc02862d1`, 31 s, 32,214 tokens,
  `denied_actions` = one `command` (agy log `cli-20261007_215833.log:195`, soft-deny at step 9).
- Denied command (from agy's conversation store): a heredoc that writes a shell script,
  `cat << 'EOF' > gather_q2_q4.sh`, with `for` loops and `$(…)` inside. That breaks rules 1 and 2
  (no redirection into files, only listed commands). It was denied before anything was written: no
  `gather_q2_q4.sh` exists.
- Steps that ran before it (agy's step outputs): `@microsoft/msfs-sdk` is declared as `"^2.3.0"`
  at `fbw-aircraft/package.json:143` and locked at `2.3.3` (`pnpm-lock.yaml` lines 23, 1543, 6896);
  a directory listing of `fbw-a380x/src/systems/`.
- Safety check: clean.

### Fixes

Same as review 001: PROTOCOL rules 14–15 and hard limits in the run prompt.

### Claude's independent spot-check numbers, for revision 2

Measured 2026-10-07 with `rg --no-ignore`:

- Files importing `@microsoft/msfs-sdk`: 299 in `fbw-a380x/src`, 141 in `fbw-common/src`.
- Per A380X instrument directory: Clock 1, EWD 21, FCU 11, MFD 69, ND 8, OIT 36, PFD 23, RMP 17,
  SDv2 26, popup 1, BAT 0, EFB 1, ISISlegacy 0, OITlegacy 2, RTPI 0, SD 0.
- `msfs` (msfs-rs) is a dependency only of `systems_wasm` (`Cargo.toml:13`) and
  `a380_systems_wasm` (`Cargo.toml:16`), not of `systems` or `a380_systems`.

## Revision 2 (run 2026-10-07 ~22:00)

**Verdict: rework.** Partial report (54 lines); then `rg -h … | sed 's/…/' | …` was denied (conversation `b3e97bba-ba4e-4b0b-8728-89b13b95300d`, 69 s, 80,938 tokens). Plain `sed` is not allow-listed, and `rg -h` prints help in this rg version. Fixed in PROTOCOL rule 15 and the run prompt.

## Revision 3 (run 2026-10-07 ~22:02, gemini-3.1-pro-high)

**Verdict: accepted.** Conversation `715d93b3-32f4-4aeb-b3d9-0fa0317a6863`, 380 s, 294,977 tokens,
no denials, safety check clean. First complete real run.

| Claim | Check by Claude | Result |
|---|---|---|
| Q2 per-instrument msfs-sdk counts (16 dirs) | Claude's earlier independent `rg` counts | ✓ all 16 match |
| Q5 `msfs` only in the `*_wasm` crates; core crates depend on `systems` by path | `Cargo.toml` lines | ✓ |
| Q5 zero MSFS tokens in `systems` / `a380_systems` | `rg -c 'use msfs\|msfs::\|extern "C"\|cfg(target_arch = "wasm32")'` → 0 files | ✓ **The abstraction hypothesis holds.** |
| Q6 `FlyByWireInterface.h:4` includes `SimConnect.h` | `sed -n 4p` | ✓ |
| Q6 generated `fbw_a380/src/model/`: 101 files, no MSFS includes | `rg` | ✓ 0 of 101 |
| Q7 `FBW_Push_Toggle` 91 uses | `rg -o … \| wc -l` | ✓ |

Notes:
- Q2 gives one global top-15 symbol list instead of a list per directory (stated in the report).
  Acceptable.
- agy ran a `for` loop (rule 15) and said so; it was not denied. Denials are therefore not purely
  syntactic.
- Q3 leaves `@atsu/*`, `@localization/*` and `@sentry/*` as "?".
- Scope gap (shared with 001 section G): `fbw-a32nx/src/systems/fmgc/` and `simbridge-client/`
  are used by the A380X (`fbw-a380x/src/systems/tsconfig.json:41,46`) and were not covered.

**Claude's addition — reach of the Microsoft-copyright files:** `fbw-common/src/systems/shared/src/index.ts:4-18`
re-exports `Arinc429ConsumerSubject`, `ArincConsumer`, `ArincEventBus`, `ArincEventBusSubscriber` and
`ObjectUtils`. 26 files in `fbw-a380x/src` and 18 in `fbw-common/src` use the
`ArincEventBus`/`Arinc429ConsumerSubject`/`ArincEventBusSubscriber` symbols; none in `fbw-a380x/src`
uses `ObjectUtils`. The `navdata/client/backends/Msfs` backend (Microsoft and Working Title files) is
referenced from 2 files.
