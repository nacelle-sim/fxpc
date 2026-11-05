# Review 018c: Vihaan's port, cockpit screens in X-Plane

Reviewer: Claude, 2026-11-04. Run: agy 1.4.12, gemini-3.8-flash-high, conversation
`a66b436e-3f0c-48fc-8d7a-ad2c05488e78`, 681 s, 324,541 tokens, `denied_actions` empty, stderr clean. Safety
check: nothing changed in `fbw-aircraft/`, `helpful-repos/` or `Other-A380-Conversion/`.

**Verdict: accepted in part, as a reading guide.** The facts and values checked are right. The line numbers are
often wrong, by 2 to 60 lines, and a few table cells state power supplies that the cited lines do not hold.
Before any value from this report is used in FXPC, re-read the cited file around the claim (`rg` for the name).
No closed path was opened, and no code was pasted.

| # | Claim | Citation | Result |
|---|---|---|---|
| 1 | PFD L device `SCREEN_DU_PFDL` 768 x 1024, dimming pot 88 on DC ESS | `src/display/screens.rs:59` | Value right; it is at `:71` (line 59 is a bus constant) |
| 2 | ND terrain probe budget 256 per frame | `src/terrain_probe.rs:17` | Value right; `PROBE_BUDGET` is imported at `:12` from `crates/terrain_map/src/host.rs` and used at `:287` |
| 3 | X-Plane's default avionics popout is a 198 x 1080 sliver; they resize it | `docs/superpowers/plans/2026-10-22-popouts-vr.md:25-28` | Right; it is at `:37` |
| 4 | Device brightness callback returns 1 and ignores X-Plane's rheostat, ambient and bus values; an unwritten pot reads 0 | `docs/screens.md:41-52` | ✓ |
| 5 | Chromium, 12 Oct ground: frame 28 ms, GPU 21 ms, plugin 5.4 ms, 8.6 MB/frame | `docs/superpowers/plans/2026-11-01-chromium-displays.md:66` | Values right; the row is `:68` (66 is the header) |
| 6 | ND terrain colours: red [255,0,0,255] and amber [255,255,50,255] with dither pattern 5 | `src/mapdata/terrain/navigation_display.rs:374-419` | ✓ |
| 7 | RMP font `A1000` is MSFS's and missing | `docs/screens.md:84-86` | Right; it is at `:147` |
| 8 | Clock "constant power (hot battery bus / internal clock circuit)" | `docs/screens.md:21,80` | **Not supported**: `:25` says only that Clock, RTPI, BAT and ISIS dim in their own drawing. The power cells of table 4 for Clock, RTPI, BAT and ISIS are [inferred], not sourced |

Useful for FXPC (`docs/70` §5):
- Screen ids and sizes for every device, with FBW `panel.cfg` lines.
- The 8-DU reconfiguration and the per-side dimming pots.
- The ND terrain colours and dither patterns (from FBW's terronnd, row 8).
- Popout and VR behaviour of X-Plane's avionics devices.
- X-Plane's weather API limits for a WXR picture.
- TCAS datarefs.
- The in-sim cost of Chromium displays, which supports native Panel Graphics.

The fonts table repeats their own licence labels (e.g. FBW's RMP fonts as "GPLv3"); FXPC's audit rows 18–19 stand.
