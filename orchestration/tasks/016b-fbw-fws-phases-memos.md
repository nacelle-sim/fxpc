# 016b — FBW's FWS: flight phases, memos, limitations and SD page choice, compared with the FCOM

| Field | Value |
|---|---|
| Revision | 1 (2026-10-22) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 20–30 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/016b-fbw-fws-phases-memos.md` (the only file you write) |

## Goal

Claude is building a minimal **ECAM core** in Rust from the FCOM: the 12 flight phases, the T.O and
LDG memos, the other EWD memos and limitations, and the choice of the SD page. FBW's flight warning
system (FWS) is classed per file (`docs/10` row 15): `FwsCore.ts`, `FwsMemos.ts`,
`FwsSystemDisplayLogic.ts` and `FwsLimitations.ts` import msfs-sdk, so they are **REIMPLEMENT**; and
`FwsFlightPhases.ts` depends on `FwsCore.ts`. This brief takes **values** only, from all of them: never
translated, compared with the FCOM (`docs/10` §2, amended 2026-10-20; PROTOCOL rule 8). Your
job is the **values sheet** of FBW's FWS for those items:
- each flight phase's number and name, and the inputs and thresholds of every transition;
- each memo and limitation: its code, its text as written, and the inputs and thresholds that show it;
- the timers (confirm times, pulses, delays) with their durations;
- the SD page choice: page numbers, priorities, timers;
- next to each, what the FCOM says, by page and line, and whether the two agree.

**Values, not code.** Give each value with its path:line. Never paste code, and never describe the
code's structure (classes, subjects, node wiring, call order). A condition is written as inputs and
thresholds only, e.g. "any engine N2 > 50 % and CAS < 80 kt, confirmed 1 s". A timer is its duration
and what starts and stops it.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Upstream HEAD `0a808f087932b8c46a022b9d98d35f04151a12a4`.
Let `FWS` = `fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem` and `MSG` =
`fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages`. Line counts
measured by Claude with `wc -l`:

| File | Lines | Read |
|---|---|---|
| `FWS/FwsFlightPhases.ts` | 532 | all (the phase enum is at line 12) |
| `FWS/FwsMemos.ts` | 684 | all |
| `FWS/FwsSystemDisplayLogic.ts` | 329 | all |
| `FWS/FwsLimitations.ts` | 98 | all |
| `MSG/index.ts` | 839 | lines 1–276 only: `WD_NUM_LINES`, the ID convention (22–32), `EcamMemos` (35–171), `pfdMemoDisplay` (174), `EcamInfos` (184), `EcamLimitations` (239) |
| `FWS/FwsCore.ts` | 6,266 | **only** the definitions that the four files above use (search the names with `rg -n`, then read short `sed -n` ranges); the flight-phase helpers are around lines 1423–1533 |

- The FCOM side, already mapped by accepted brief 012: `fcom/reports/012-fcom-ecam-wd.md` and its
  review `fcom/reviews/012-fcom-ecam-wd.md`. Open the cited `fcom/text/pNNNN.txt` lines to confirm a
  value before you compare it. `fcom/` is gitignored: use `rg --no-ignore` or explicit paths
  (PROTOCOL rule 10). Known FCOM facts (checked by Claude in review 012):
  - phase 7 → 9 when thrust is reduced, 9 → 8 crossing 1 500 ft (`fcom/text/p2597.txt:10-13`);
  - the phase table itself is a **figure** (p2596): the FCOM text has no per-phase bounds. Write
    "figure only (p2596)" in the FCOM column; never assemble bounds from other pages;
  - T.O memo after engine start, items two minutes after the third engine starts, gone at takeoff
    power (`fcom/text/p2635.txt:8-14`); LDG memo below 2 000 ft RA, gone at about 80 kt
    (`fcom/text/p2636.txt:7-12`); memo columns (`fcom/text/p2632.txt:35-37`); the memo item lists are
    figures (p2635, p2636);
  - SD pages per flight phase (`fcom/text/p2675.txt:31-38`, `fcom/text/p2676.txt:8-22`); SD page
    priority manual, alert, advisory, flight phase (`fcom/text/p2643.txt:12-17`).

## Exclusions

- Nothing in `helpful-repos/` (in particular `helpful-repos/msfs-avionics-mirror/`, closed under its
  own licence), `xplane-sdk/`, `bridge/` or `tools/`. No web access.
- `FWS/FwsAbnormalSensed.ts`, `FWS/FwsAbnormalNonSensed.ts`, `FWS/FwsNormalChecklists.ts`,
  `FWS/FwsInopSys.ts`, `FWS/FwsSoundManager.ts`, and `MSG/` beyond line 276: alerts, procedures,
  checklists and sounds are a later brief.
- Do not open `fcom/A380_FCOM.pdf` (binary).

## Questions

1. **Phases.** FBW's phase numbers and names (`FwsFlightPhases.ts:12` onwards). For each phase: the
   transitions into and out of it, as inputs and thresholds (speeds, altitudes, radio height, engine
   states, N1/N2, thrust lever positions, gear, timers), with path:line. Name every input variable
   exactly as written (L:var, SimVar, or the `FwsCore` member and the variable it reads).
2. **Phase timers and special cases.** Every confirm or delay time and pulse in the phase logic (e.g.
   "5 min after the last engine shutdown"), the phase inhibition override, go-around and rejected
   takeoff handling, and the output variable(s) the phase is written to.
3. **T.O memo.** When it shows and hides, each item (code, blue text, green text, as written in
   `MSG/index.ts`), and the input values that turn each item green, including the T.O CONFIG test.
4. **LDG memo.** The same as question 3.
5. **Other memos.** Every memo in `FwsMemos.ts`: its code, its text as written, the input values that
   show it, its colour, and which column or display it goes to (EWD left/right, PFD via
   `pfdMemoDisplay`). If the list is long, give every code and text, and the conditions for at least
   the first 30.
6. **Limitations.** Every limitation in `FwsLimitations.ts` and `EcamLimitations`: code, text, the
   input values that show it, and where it is shown.
7. **SD page choice.** From `FwsSystemDisplayLogic.ts`: the page numbers and names, the page per
   flight phase, the priority order (manual, alert, advisory, flight phase), every timer (e.g. APU
   page until AVAIL for 10 s), the ECP inputs it reads, and the variables it writes (e.g.
   `A32NX_ECAM_SD_CURRENT_PAGE_INDEX`), with values.
8. **Text format.** The ID convention (`MSG/index.ts:22-32`), `WD_NUM_LINES`, `WD_LINE_CHARACTERS`,
   and the format codes that appear inside the texts (e.g. `\x1b<3m`): list each distinct code once.
   Do not work out what each code means; brief 016a covers that.
9. **Outputs.** Every variable the four FWS files write that a display reads (name, values, path:line).
10. **FBW and FCOM differ.** Every value where they disagree, and every phase, memo or page rule one
    has and the other lacks.

## Output schema

```
# 016b — FBW's FWS phases, memos, limitations and SD page choice, compared with the FCOM
(brief 016b rev 1, <model>, <date>)

## 1. Phases
| Phase (number, FBW name) | Enters when (inputs, thresholds) | Leaves when | FBW citation | FCOM citation |
## 2. Phase timers and special cases
| Item | Value | Starts / stops on | FBW citation | FCOM citation |
## 3. T.O memo
| Item | Code | Blue text | Green text | Green when | FBW citation | FCOM citation |
## 4. LDG memo
| Item | Code | Blue text | Green text | Green when | FBW citation | FCOM citation |
## 5. Other memos
| Code | Text, as written | Shown when | Colour | Column / display | FBW citation | FCOM citation |
## 6. Limitations
| Code | Text | Shown when | Where shown | FBW citation | FCOM citation |
## 7. SD page choice
| Item | Value | FBW citation | FCOM citation |
## 8. Text format
## 9. Outputs
| Variable | Values | Written in | Citation |
## 10. FBW and FCOM differ
| Item | FBW (citation) | FCOM (citation) | Note |
## Extra findings
## Commands used
## Could not do / open issues
```

FBW citations are repo paths with lines, e.g.
`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:120`. FCOM
citations are page files with lines, e.g. `fcom/text/p2635.txt:8`. This report is committed to git,
so the FCOM side is a value or a phrase of at most six words with its citation, never a sentence.
Memo and limitation texts from `MSG/index.ts` are FBW values: give them as written.

## Acceptance criteria

- Claude opens at least 5 FBW citations and 3 FCOM citations and checks each row.
- Every file in the input table is cited at least once, or listed under "Could not do" with a reason.
- No code is pasted and no code structure is described (rules 7 and 8); no FCOM sentence is quoted;
  no phase bounds are assembled from FCOM text.

Every factual claim must cite path:line or a URL; mark anything else [inferred].
