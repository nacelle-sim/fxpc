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
