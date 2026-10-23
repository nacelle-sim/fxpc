# Review 017a — FBW's SD frame and ENG page: the values each element uses, compared with the FCOM

## Revision 1 (run 2026-10-22, gemini-3.8-flash-high, agy 1.4.5)

**Verdict: accepted in part.** Conversation `fbc6c262-518a-4577-8252-731a4700829d`, 895 s, 502k tokens,
no denials (stderr empty). Safety check clean (`fbw-aircraft/` untouched; the only other changes were
Claude's own).

- Every FBW value checked matches, at the cited lines; every in-scope file is cited.
- Values are written as expressions over FBW's names and its style classes (`F25 EndAlign Cyan`), as
  016a's were; no code structure is described.
- Section 1 goes beyond the brief: `SDSimvarPublisher.tsx` rows for COND, PRESS and F/CTL variables
  (lines 50-90) and `SimVarTypes.ts` (lines 92-94). Not checked; the later page briefs re-read them.
- Angle convention, as 016a: FBW's gauges run clockwise from 12 o'clock; the SD's dials are FBW's
  −90° → +90°, our maths 180° → 0°.

| Claim | Check by Claude | Result |
|---|---|---|
| Columns at x 67, 230, 543, 701, first row y 68; labels N2 68, N3 108, FF 148, OIL 240, VIB 452 | `EngPage.tsx:26-104` | ✓ |
| N2 start box: N2 < 58.5 with ignition and start valve open; FADEC powered by ignition, a running engine or the FADEC pb, not after the fire pb | `EngineColumn.tsx:27-31` | ✓ |
| FF rounded up to 10; oil temperature amber above 177 °C, negatives shown as 0; VIB N2 and N3 copy N1 | `EngineColumn.tsx:35-37, 62, 74-75` | ✓ |
| Oil quantity dial: radius 53, 0 to 18.3 qt, white marks at 0, 3.7, 9.15, 18.3 | `OilQuantityGauge.tsx:13-17, 51`, `:60-90` | ✓ |
| Oil pressure dial: radius 45, 0 to 500 PSI, red arc the first 22°, needle 2.25 x p to 100 then 225 + 0.5625 x p; red below 25 | `OilPressureGauge.tsx:14-21, 45-49, 96, 106` | ✓ |
| Igniter "A" while N2 9-25 with the valve open; starter pressure amber below 15 or above 60 PSI | `StartValve.tsx:11-22` | ✓ |
| Attention box: N1 < floor(idle N1) − 1 in engine state 2, with ignition; brackets 120 px wide | `IgnitionBorder.tsx:9-19` | ✓ |
| Nacelle dial: radius 45, 0 to 500 °C, white mark at 300; fixed value 240 | `NacelleTemperatureGauge.tsx:13-17, 63`; `EngineColumn.tsx:94` | ✓ |
| Status area lines at y 667 and 765, columns x 257 and 512; ISA = SAT + min(36 089, zp)/500 − 15, shown only with FCU EFIS word 2 bit 11 | `StatusArea.tsx:57-76, 188-191` | ✓ (bit 11 is STD: FBW's PFD, `PFD/shared/ArincValueProvider.ts:155-156`) |
| G LOAD shown at once outside 0.7-1.4 g; clock always "GPS" | `StatusArea.tsx:80-84, 247-255` | ✓ |
| FCOM: oil quantity advisory 1.2 qt, needle and value pulse | `fcom/text/p4129.txt:35-38` | ✓ |
| FCOM: oil temperature pulses above 163 °C, amber above 177 °C, can be negative | `fcom/text/p4130.txt:13-21` | ✓ |
| FCOM: oil pressure halves 0-100 and 100-440 PSI; red at or below 25 PSI | `fcom/text/p4130.txt:30-38` | ✓ |
| FCOM: vibration pulses above 5 units; starter pressure amber above 60 PSI for 15 s or below 15 PSI | `fcom/text/p4131.txt:10-12`, `p4134.txt:12-15` | ✓ |
| FCOM: nacelle advisory 300 °C, needle pulses; N2 red limit 118.7 %, red cross | `fcom/text/p4134.txt:27-29`, `p4128.txt:19-21` | ✓ |

## Rejected or corrected rows

1. **Nacelle scale "reaches 520 °C"** (section 4 row 143, section 7) cites `p4134:22 [figure]`, but agy
   opens no figures. QTR's GP7200 figure (p4128) is scaled **0 to 500**; BRIEF slide 294's **Trent**
   page is scaled **0 to 520** (review `fcom/reviews/013` note 2). The row is right for the Trent by
   chance and wrong for its citation.
2. **Unassigned page** (section 7, last row): the FCOM column cites FBW's `Inop.tsx [inferred]`; it is
   not an FCOM value. Rejected.
3. **Time when all sources are invalid** (section 3): "blank" is a guess; the p2657 figure shows amber XX
   (review 013 note 1).
4. **ISA "Agree? Yes"** (section 3): FBW shows the ISA line only with STD selected on either EFIS and a
   valid SAT and pressure altitude; the FCOM text states no condition (`p2656:19-21`). Not a
   disagreement, a value the FCOM leaves open (below).

## What the SD takes from this (the Airbus documents win on every conflict)

1. **Frame:** the geometry stays measured on the p2592 figure (`sd/perm.rs`); FBW's lines (667, 765;
   257, 512) agree within 3 px.
2. **ISA:** shown while STD is selected on either side (FBW), amber XX when STD is selected and the
   SAT or the pressure altitude is not valid (the FCOM's XX rule, p2670). FBW's 2 °C per 1 000 ft lapse
   (`StatusArea.tsx:58`) replaces our 1.98: the CDS's own formula, and the FCOM gives none.
3. **G LOAD:** the FCOM's 2 s and 5 s and its XX stand; FBW lacks them.
4. **ENG page, Trent 900 (engine values from FBW):** rows from BRIEF p294 (N2 %, N3 %, FF, OIL QT,
   °C, PSI, VIB N1/N2/N3, NAC °C 0-520); layout from QTR p4128, the same page with the GP7200's
   rows. FBW's Trent values where the documents give none: oil quantity scale and marks (18.3 qt,
   3.7 qt), the 58.5 % N2 start box, FF rounded up to 10, starter pressure 15/60 PSI, the igniter rule.
   The FCOM's behaviour stands where FBW lacks it: pulses (oil quantity, oil temperature 163 °C,
   vibration 5 units, nacelle 300 °C), the 15 s on high starter pressure, the oil pressure scale's
   0-100 / 100-max halves (FBW's own formula breaks them), negative oil temperatures, A/B/AB.
5. **N2 vs N3:** on the Trent, N3 is the high-pressure spool, the one the start values refer to (FBW's
   own TODO, `EngineColumn.tsx:27`: "Should be N3"). Whether the GP7200's N2 limits map to the Trent's
   N2 or N3 is not in any source read: no red limits on N2/N3 until one is found [open].
