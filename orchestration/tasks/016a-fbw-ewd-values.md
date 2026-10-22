# 016a — FBW's EWD: the values each element uses, compared with the FCOM

| Field | Value |
|---|---|
| Revision | 1 (2026-10-22) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/016a-fbw-ewd-values.md` (the only file you write) |

## Goal

Claude is building the A380 upper ECAM display (EWD) in Rust from the FCOM (`bridge/src/ewd/`).
FBW's own EWD is class **REIMPLEMENT** (`docs/10` row 13): its code is never translated, but since
2026-10-20 its **values** may be used, compared with the FCOM (`docs/10` §2, PROTOCOL rule 8). Your
job is the **values sheet** of FBW's EWD:
- what each element reads (variable names, units, encodings);
- every number it uses (scale ranges, angles, thresholds, limits, colour-change points, offsets,
  timings, pulse rates);
- every text it shows, with its colour and the input values that make it appear;
- next to each, what the FCOM says, by page and line, and whether the two agree.

**Values, not code.** Give each value with its path:line. Never paste code, and never describe the
code's structure (components, classes, subscriptions, call order). A condition is written as inputs
and thresholds only, e.g. "`A32NX_ENGINE_STATE:n` = 1 and N1 < 25.0". A formula is written as its
constants and the quantities it combines, e.g. "linear in N1 from idle to max N1, offset 0.042".

## Inputs

All paths are relative to `/mnt/data/fxpc`. Upstream HEAD `0a808f087932b8c46a022b9d98d35f04151a12a4`.

- FBW's EWD, `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/` (4,415 lines, measured by
  Claude with `wc -l`):

  | File | Lines |
  |---|---|
  | `EWD.tsx` | 594 |
  | `elements/ThrustGauge.tsx` | 559 |
  | `elements/N1.tsx` | 256 |
  | `elements/EGT.tsx` | 179 |
  | `elements/ThrustRatingMode.tsx` | 121 |
  | `elements/BleedSupply.tsx` | 110 |
  | `elements/EngineGauge.tsx` | 63 |
  | `elements/Idle.tsx` | 48 |
  | `elements/AttentionGetter.tsx` | 46 |
  | `shared/EwdSimvarPublisher.tsx` | 128 |
  | `shared/ArincValueProvider.ts` | 84 |
  | `elements/FormattedFwcText.tsx` | 200 |
  | `elements/WdMemos.tsx` | 92 |
  | `elements/WdLimitations.tsx` | 89 |
  | `elements/WdAbstractChecklistComponent.tsx` | 310 |
  | `style.scss` | 627 (colours only) |

  The other `Wd*` files (checklists, procedures) are out of scope.
- The FCOM side, already mapped by accepted brief 011: `fcom/reports/011-fcom-ewd-engines.md`
  (sections 2, 4 and 5 list the elements, numbers and conditions with page:line). Open the cited
  `fcom/text/pNNNN.txt` lines to confirm a value before you compare it. `fcom/` is gitignored: use
  `rg --no-ignore` or explicit paths (PROTOCOL rule 10).
- Facts from Claude, to save you time:
  - the FCOM engine is the Engine Alliance GP7270 (N1, N2; `fcom/text/p4051.txt:11`); FBW models a
    Trent with N1, N2, N3. Note where FBW's values are Trent-specific (e.g. N3);
  - Claude already took two FBW values: THR linear in N1 from idle to the TOGA limit (+0.6 % N1 with
    packs), offset 0.042 for a running engine (`ThrustGauge.tsx:90-97,135-147`). Confirm or correct
    these line numbers; you need not repeat the rest of that formula;
  - Claude's open questions, which matter most: (a) what the thrust lever position (blue circle)
    reads and how it maps to the THR scale; (b) the IDLE and AVAIL durations and the pulse rate;
    (c) the EGT scale range, its angles and the amber/red points; (d) the reverse thrust indications;
    (e) the degraded (N1) mode; (f) the attention-getting box conditions; (g) what an invalid value
    shows (XX, colour).

## Exclusions

- Nothing in `helpful-repos/` (in particular `helpful-repos/msfs-avionics-mirror/`, closed under its
  own licence), `xplane-sdk/`, `bridge/` or `tools/`. No web access.
- Outside `EWD/`, read only what a question names. `node_modules/` if present.
- Do not open `fcom/A380_FCOM.pdf` (binary).

## Questions

1. **Inputs.** For each element file: every variable it reads (L:var, SimVar, event or ARINC word),
   exactly as written, with its unit or encoding and path:line. Include the publisher files
   (`EwdSimvarPublisher.tsx`, `ArincValueProvider.ts`), which map names to the elements' inputs.
2. **Engine state and other enumerations.** Every coded value an element compares against (e.g. engine
   state 0/1/2/3/4, thrust-limit type codes, FADEC modes): code → meaning, with where the meaning is
   stated (an enum, a comment) or "[inferred from use]".
3. **Numbers.** Every number in the engine area: scale minimum and maximum, start and end angles,
   tick positions, red and amber points, limits, offsets, clamps, rounding and decimals, timings and
   pulse rates. One row each, with the FCOM's value next to it where the FCOM gives one.
4. **Thrust lever position and THR command (question a).** What the blue circle and the THR command
   read, the constants of their mapping onto the THR scale, and when each is shown.
5. **Texts and colours.** Every text the engine area can show (rating modes, FLX temperature, A.FLOOR,
   TOGA LK, IDLE, AVAIL, REV, PACKS/NAI/WAI, labels, XX, …): text as written, colour, and the input
   values that make it appear. Give the colour names or values from `style.scss` (class → colour).
6. **Reverse thrust (question d).** Which engines show it, the texts, colours, scale and conditions.
7. **Degraded mode (question e).** What triggers it and what replaces THR, with values.
8. **Warning display rendering.** From `EWD.tsx`, `FormattedFwcText.tsx`, `WdMemos.tsx`,
   `WdLimitations.tsx` and `WdAbstractChecklistComponent.tsx`: the number of lines, line height, the
   columns (left T.O/LDG memo, right other memos; FCOM `p2632.txt:35-37`), widths, font sizes, and the
   text format codes (each escape or tag code → colour, underline, box, …) with path:line. Values
   only: the code table and the sizes, not how the parser works.
9. **FBW and FCOM differ.** Every value where they disagree, and every element one has and the other
   lacks (beyond the Trent/GP7270 difference).

## Output schema

```
# 016a — FBW's EWD values, compared with the FCOM
(brief 016a rev 1, <model>, <date>)

## 1. Inputs
| Element (file) | Variable, as written | Kind | Unit / encoding | Citation |
## 2. Enumerations
| Variable | Code → meaning | Where stated | Citation |
## 3. Numbers
| Element | Quantity | FBW value (unit) | FBW citation | FCOM value | FCOM citation | Agree? |
## 4. Thrust lever position and THR command
| Item | FBW value or mapping constants | FBW citation | FCOM citation |
## 5. Texts and colours
| Element | Text, as written | Colour (class → value) | Shown when (inputs, thresholds) | FBW citation | FCOM citation |
## 6. Reverse thrust
## 7. Degraded mode
## 8. Warning display rendering
| Item | Value | Citation |
## 9. FBW and FCOM differ
| Item | FBW (citation) | FCOM (citation) | Note |
## Extra findings
## Commands used
## Could not do / open issues
```

FBW citations are repo paths with lines, e.g.
`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:61`. FCOM citations are
page files with lines, e.g. `fcom/text/p4124.txt:12`. This report is committed to git, so the FCOM
side is a value or a phrase of at most six words with its citation, never a sentence.

## Acceptance criteria

- Claude opens at least 5 FBW citations and 3 FCOM citations and checks each row.
- Every in-scope file above is cited at least once, or listed under "Could not do" with a reason.
- No code is pasted and no code structure is described (rules 7 and 8); no FCOM sentence is quoted.

Every factual claim must cite path:line or a URL; mark anything else [inferred].
