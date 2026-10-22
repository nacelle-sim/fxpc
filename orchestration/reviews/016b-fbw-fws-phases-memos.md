# Review 016b — FBW's FWS: flight phases, memos, limitations and SD page choice

## Revision 1 (run 2026-10-22, gemini-3.8-flash-high, agy 1.4.3)

**Verdict: accepted in part.** Conversation `77f5e6c2-332b-4222-b08a-eba450333e55`, 480 s, 312k tokens,
no denials. Safety check clean: the only working-tree changes were Claude's own (bench, scenario,
ledger); `fbw-aircraft/` and `helpful-repos/` untouched.

- Sections 1–7 and 9 are accepted **for their values** (every value checked below matches).
- **Line numbers drift.** Citations into the `FwsFlightPhases.ts` constructor (timers, rows of section
  2) are about 10 lines low (e.g. the 30 s engine-running confirm is at `:118`, cited `:110`; the 15 /
  120 / 180 s monostables are at `:138-140`, cited `:126-128`). Elsewhere they are within one line
  (`FwsMemos.ts:613`, cited `:614`; `FwsSystemDisplayLogic.ts:14-15`, cited `:15-16`). The names
  given with each value find the line; anything taken into code is re-cited by Claude.
- **Section 10, row "LDG memo RA fail trigger" is rejected:** `fcom/text/p2636.txt` (and p2635) say
  nothing about gear, flaps or radio altimeter failure (`grep -i "gear\|flap\|radio"`: no match).
- **Section 8, colour names:** the brief asked for the codes only; the colour per code is checked
  against `FormattedFwcText.tsx` in review 016a before use.
- **Rule 7 slip:** section 10 and "Extra findings" quote one line of FBW code (the engine 4 TLA typo).
  One line, no function body; noted, not repeated.

| Claim | Check by Claude | Result |
|---|---|---|
| Engine running: N1 > 15 % confirmed 30 s | `FwsFlightPhases.ts:118` (`NXLogicConfirmNode(30)`) | ✓ (line −8) |
| 80 kt hysteresis: set above 83, reset below 77 kt | `FwsFlightPhases.ts:201` | ✓ |
| Phase monostables 300 / 2 / 15 / 120 / 180 s, T.O memo confirm 120 s | `FwsFlightPhases.ts:129-142` | ✓ (lines −10) |
| TLA thresholds: MCT 33.3–36.7°, full power > 43.3°, ≥ 36.7° above MCT | `FwsFlightPhases.ts:217-220` | ✓ |
| Engine 4 full power tests engine 3's TLA (FBW typo) | `FwsFlightPhases.ts:239` | ✓ |
| T.O memo items after all four engines run for 120 s | `FwsFlightPhases.ts:357-362` | ✓ |
| Phase 9 needs RA ≤ 800 ft (`phase89Cond`) | `FwsFlightPhases.ts:301` | ✓ |
| T.O memo AUTO BRK green when auto brake = 6 (RTO) | `FwsMemos.ts:613` | ✓ (line −1) |
| SD timers: CRZ 60, ENG 10, APU 10, F/CTL 20, STS 3 s; ALL cycle 3 000 ms, light 200 ms | `FwsSystemDisplayLogic.ts:9-15` | ✓ |
| FCOM: phase 7 → 9 on thrust reduction, 9 → 8 at 1 500 ft | `fcom/text/p2597.txt:10-12` | ✓ |
| FCOM: T.O memo items two minutes after the third engine starts | `fcom/text/p2635.txt:9` | ✓ (line −1) |
| FCOM: SD priority manual, alert, advisory, flight phase | `fcom/text/p2643.txt:12-17` | ✓ |
| FCOM: LDG memo with RA failed: gear downlocked or flaps | `fcom/text/p2636.txt:9-10` | ✗ not on the page |

## Notes for the ECAM core

1. FBW and the FCOM differ on when the T.O memo items appear: FBW after **all four** engines run for
   120 s, the FCOM two minutes after the **third** engine starts. The FCOM wins (`docs/10` §2).
2. FBW's phase 7 → 9 transition requires RA ≤ 800 ft; the FCOM's goes to 9 on thrust reduction
   whatever the height. The FCOM wins; FBW's 800 ft is kept only as the 8 → 9 threshold, which the
   FCOM's phase figure (p2596) must confirm.
3. FBW gives a new alert priority over a manually selected SD page; the FCOM puts the manual page
   first (`p2643.txt:13`). The FCOM wins.
4. The phase bounds themselves are a figure (p2596). FBW's thresholds (15 % N1, 80 kt with 83/77
   hysteresis, 400 / 1 500 / 800 ft RA, 2 / 15 / 120 / 180 / 300 s) fill in what the figure does not
   give, each cited when used.
