# Review 016a — FBW's EWD: the values each element uses, compared with the FCOM

## Revision 1 (run 2026-10-22, gemini-3.8-flash-high, agy 1.4.3)

**Verdict: accepted.** Conversation `cb842bd4-156e-4b33-a832-00c657ca9b40`, 663 s, 583k tokens, no
denials. Safety check clean (`fbw-aircraft/` untouched; the only changes were Claude's own).

- Every FBW value checked matches, at the cited lines. Every in-scope file is cited.
- Formulas are written as expressions over FBW's names (e.g. the reverse needle `3 - thr * 0.03`).
  That is the "constants and the quantities it combines" the brief asked for, not code structure.
- **Angle convention** [inferred, checked]: FBW's gauge angles run clockwise from 12 o'clock. Ours
  (`bridge/src/ewd/`) are maths angles, so ours = 90° − FBW's. FBW's forward THR scale 230° → 90°
  is our 220° → 0°, which matches the 221° → 0° measured on the FCOM's p2599 figure.
- Section 8's colour codes (`FormattedFwcText.tsx:106-133`) confirm the colours 016b section 8
  attached to the same codes.

| Claim | Check by Claude | Result |
|---|---|---|
| Forward THR scale: radius 64, 230° → 90°, 0–10; reverse: radius 58, 130° → 230°, 0–3 | `ThrustGauge.tsx:207-216` | ✓ |
| Reverse gray sector 0.04 to 2.6; visible when deploying, deployed or engine state 1 | `ThrustGauge.tsx:441-453` | ✓ |
| Reverse needle at `revMax - thr * 0.03`; reverse % = (N1 − idle) / (−rev limit − idle), clamped | `ThrustGauge.tsx:150-156, 504` | ✓ |
| AVAIL: N1 above floor(idle) while the engine state is 2 (starting) | `ThrustGauge.tsx:161-166` | ✓ |
| Degraded N1 dial: radius 64, 230° → 90°, 2 to 11.1; red arc the last 24° | `N1.tsx:58-62, 145-150` | ✓ |
| EGT: radius 68, 270° → 90°, 0–1 000 °C; red ≥ 900, amber > 850 below detent 3 | `EGT.tsx:35-51` | ✓ |
| IDLE: ≥ 3 engines within idle + 2 % N1, phases 6–9, A/THR not off | `Idle.tsx:26-31` | ✓ |
| Pulse: 1 s period, dimmed to half lightness for half of it, 10 cycles | `style.scss:8-22` | ✓ |
| Text codes `<1m`…`<7m`: yellow, red, green, amber, cyan, magenta, white | `FormattedFwcText.tsx:106-133` | ✓ |
| FCOM: reverse gray sector on ground, at or above reverse idle for more than 1 s | `fcom/text/p4122.txt:21-27` | ✓ |
| FCOM: in-flight REV unlocked pulses for 9 s, then steady | `fcom/text/p4123.txt:16-18` | ✓ |
| FCOM: N1 MAX at TOGA or MAX REV detent (degraded) | `fcom/text/p4127.txt:9-11` | ✓ |
| FCOM: DEGRADED when P0, PT or TAT is totally lost; rating modes lost | `fcom/text/p4069.txt:17-26` | ✓ |

## What the EWD takes from this (the FCOM wins on every conflict)

1. **Reverse (FCOM p4121-4123):** REV n text and colours, the reverse scale on the lower arc
   (FBW 130° → 230°, our 320° → 220°, radius 58/64 of the forward scale; the p4122 figure measures
   222° → 318° at 0.89), the gray sector bounds 0.04 / 2.6 of 3, MAX at the lower right. The FCOM's
   on-ground and 1 s conditions and the 9 s in-flight pulse are kept; FBW lacks them.
2. **Degraded mode:** FBW's arrangement, which the p4125 figure also shows: amber THR XX and an amber
   arc where the THR gauge was, the N1 dial below. Its red line is the FCOM's 111 %. The FCOM's N1 MAX
   tick and exceedance mark are added; FBW lacks them.
3. **EGT:** FBW's 0–1 000 °C scale and its 850 / 900 °C thresholds are Trent values; the GP7270
   values of the FCOM stand (`egt.rs`, unchanged).
4. **IDLE:** FBW's idle + 2 % N1 margin and phase range 6–9 fill in the FCOM's "at idle, in flight".
5. **Pulsing:** FBW's dimming pulse at 1 Hz replaces our blanking blink.
6. **Text codes** for the warning display: the `<1m`…`<7m` colours, `4m` underline, `)m` flashing,
   `'m` framed, 30 px line pitch, 16 px letter pitch (`FormattedFwcText.tsx:25-26`).
