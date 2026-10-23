# 017a — FBW's SD frame and ENG page: the values each element uses, compared with the FCOM

| Field | Value |
|---|---|
| Revision | 1 (2026-10-22) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/017a-fbw-sd-frame-eng.md` (the only file you write) |

## Goal

Claude is building the A380 system display (SD, lower ECAM) in Rust from the Airbus documents, with
FBW's values where they give none (`docs/10` §2, PROTOCOL rule 8). The aircraft has FBW's **Trent 900**
engines; the FCOMs describe the GP7200, so **engine-specific values come from FBW** (nacelle-sim,
2026-10-22). Your job is the **values sheet** of FBW's SD frame (what every page shares: page title,
the status area with TAT/SAT/GW/time etc.) and of its **ENG page**:
- what each element reads (variable names, units, encodings) and which part of FBW writes it;
- every number it uses (scale ranges, angles, ticks, red/amber/advisory points, limits, decimals,
  rounding, timings, pulse rates, positions and sizes in the SVG);
- every text it shows, with its colour and the input values that make it appear;
- next to each, what the FCOM says, by page and line, and whether the two agree.

**Values, not code.** Give each value with its path:line. Never paste code, and never describe the
code's structure (components, hooks, classes, subscriptions, call order). A condition is written as
inputs and thresholds only, e.g. "`A32NX_ENGINE_N2:1` > 58 and `XMLVAR_ENG_MODE_SEL` = 2". A gauge is
written as its numbers, e.g. "0 to 32 qt over 180 deg, start angle −90".

## Inputs

All paths are relative to `/mnt/data/fxpc`. Upstream HEAD `0a808f087932b8c46a022b9d98d35f04151a12a4`.
Use `rg --no-ignore` or explicit paths (PROTOCOL rule 10).

- FBW's React SD (classed PORTABLE, `docs/10` row 14) and msfs-sdk SDv2 (REIMPLEMENT, row 13); for this
  brief both are read for values only. Under `fbw-aircraft/fbw-a380x/src/systems/instruments/src/`
  (2,242 lines in all, measured by Claude with `wc -l`):

  | File | Lines | Part |
  |---|---|---|
  | `SD/SystemDisplay.tsx` | 52 | which page shows |
  | `SD/Pages/Generic/PageTitle.tsx`, `SD/Pages/Generic/Inop.tsx` | 22, 14 | page title |
  | `SD/Pages/Engine/EngPage.tsx` | 107 | ENG page |
  | `SD/Pages/Engine/elements/EngineColumn.tsx` | 100 | ENG page |
  | `SD/Pages/Engine/elements/OilQuantityGauge.tsx` | 108 | ENG page |
  | `SD/Pages/Engine/elements/OilPressureGauge.tsx` | 114 | ENG page |
  | `SD/Pages/Engine/elements/NacelleTemperatureGauge.tsx` | 117 | ENG page |
  | `SD/Pages/Engine/elements/StartValve.tsx`, `IgnitionBorder.tsx`, `DecimalValues.tsx` | 42, 25, 39 | ENG page |
  | `Common/gauges.tsx`, `Common/gauges.scss` | — | gauge angle conventions only (what 0 deg means, direction) |
  | `SDv2/SD.tsx`, `SDv2/instrument.tsx` | 115, 124 | frame: page area, which page shows |
  | `SDv2/StatusArea.tsx` | 299 | the status area (permanent data) |
  | `SDv2/SDSimvarPublisher.tsx` | 243 | variable names behind the status area |
  | `SDv2/Pages/Generic/PageTitle.tsx` | 45 | page title |
  | `SDv2/style.scss`, `index.scss` (root of `src/`, 443 lines; SD classes only) | 158, — | colours, fonts |

- The FCOM side: the ENG SD page is mapped in accepted brief 011 (`fcom/reports/011-fcom-ewd-engines.md`,
  sections 3 and 4, QTR p4127–p4134); the SD's permanent data is QTR p2655–p2660
  (`fcom/text/p2655.txt` … `p2660.txt`), the XX rule `fcom/text/p2670.txt:22-27`. Open the cited lines
  to confirm a value before comparing. The FCOM engine is the GP7200 (N1, N2): note where FBW's value is
  Trent-specific (N3, VIB N3, scales) and say so in the "Agree?" column ("Trent").
- Writers: for each variable an element reads, find what writes it with
  `rg --no-ignore -l "<NAME>" fbw-aircraft/fbw-a380x/src/wasm fbw-aircraft/fbw-a380x/src/systems fbw-aircraft/fbw-common/src/wasm`
  and give one writer as a path (no line needed) and one of: **Rust systems** (`src/wasm/systems/`,
  `fbw-common/src/wasm/systems/`), **FADEC/C++** (`src/wasm/fbw_a380/`, `src/wasm/fadec_a380x/` or other
  C++), **TS** (`src/systems/`), **MSFS SimVar** (an `A:` var, not written by FBW), or **not found**.

## Exclusions

- Nothing in `helpful-repos/` (in particular `helpful-repos/msfs-avionics-mirror/`, closed under its own
  licence), `xplane-sdk/`, `bridge/` or `tools/`. No web access.
- Other SD pages (APU, BLEED, …, FUEL, STATUS, F/CTL, CRUISE, VIDEO) are later briefs: skip them.
- Do not open `fcom/*.pdf` or any image.

## Questions

1. **Inputs.** For each in-scope file: every variable it reads (L:var, SimVar, event or ARINC word),
   exactly as written, its unit or encoding, path:line, and its writer (Inputs, last bullet).
2. **Frame geometry.** The SD's canvas size (viewBox or width/height), the page area and the status
   area's position and size, the page title's position, font size and colour, and every line or box the
   frame draws (coordinates).
3. **Status area.** Every item (TAT, SAT, ISA, GW, GWCG, FOB, UTC/time, load factor, …): label text and
   colour, value format (decimals, units, sign, leading zeros), position, the condition for each colour
   (green/amber/red), and what shows on invalid data (XX, dashes, colour). FCOM value next to each.
4. **ENG page numbers.** Every number on the page: column x positions, row y positions, N2 and N3
   (decimals, red limits, red cross, start colours), fuel flow (units, rounding), oil quantity gauge
   (range, angles, advisory point and pulse), oil temperature (advisory and amber points), oil pressure
   gauge (range, non-linear scale points, red point, angles), vibrations (N1, N2, N3: decimals, advisory
   point), nacelle temperature gauge (range 0–520?, angles, advisory point), start parameters (start
   valve, ignition A/B/AB, starter pressure), the attention getting box. One row each, with the FCOM's
   value next to it.
5. **Texts and colours.** Every text the frame and the ENG page can show (labels such as "N2 %", "N3 %",
   "FF", "KG/H", "OIL", "QT", "°C", "PSI", "VIB", "NAC", "IGN", units, XX, …): text as written, colour
   (class → value from the stylesheets), and when it appears.
6. **Which page shows.** From `SD/SystemDisplay.tsx` and `SDv2/SD.tsx`: the page index variable, its
   codes, and what shows for a code with no page (INOP, blank). Brief 016b covered FBW's page logic
   (`FwsSystemDisplayLogic.ts`); do not repeat it.
7. **FBW and FCOM differ.** Every value where they disagree, and every element one has and the other
   lacks (beyond Trent vs GP7200, which you mark "Trent" in question 4).

## Output schema

```
# 017a — FBW's SD frame and ENG page values, compared with the FCOM
(brief 017a rev 1, <model>, <date>, upstream 0a808f0)

## 1. Inputs
| Element (file) | Variable, as written | Kind | Unit / encoding | Citation | Writer (kind, path) |
## 2. Frame geometry
| Item | Value | Citation |
## 3. Status area
| Item | Label / format | Colour rule | Invalid data | FBW citation | FCOM value | FCOM citation | Agree? |
## 4. ENG page numbers
| Element | Quantity | FBW value (unit) | FBW citation | FCOM value | FCOM citation | Agree? |
## 5. Texts and colours
| Element | Text, as written | Colour (class → value) | Shown when | FBW citation |
## 6. Which page shows
| Item | Value | Citation |
## 7. FBW and FCOM differ
| Item | FBW (citation) | FCOM (citation) | Note |
## Extra findings
## Commands used
## Could not do / open issues
```

FBW citations are repo paths with lines, e.g.
`fbw-aircraft/fbw-a380x/src/systems/instruments/src/SD/Pages/Engine/elements/OilPressureGauge.tsx:40`.
FCOM citations are page files with lines, e.g. `fcom/text/p4130.txt:26`. This report is committed to git,
so the FCOM side is a value or a phrase of at most six words with its citation, never a sentence.

## Acceptance criteria

- Claude opens at least 5 FBW citations and 3 FCOM citations and checks each row.
- Every in-scope file above is cited at least once, or listed under "Could not do" with a reason.
- No code is pasted and no code structure is described (rules 7 and 8); no FCOM sentence is quoted.

Every factual claim must cite path:line or a URL; mark anything else [inferred].
