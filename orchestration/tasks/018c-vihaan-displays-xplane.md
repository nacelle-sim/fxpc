# 018c — Vihaan's port (reference): cockpit screens in X-Plane (ND, F/O side, 7-segment devices)

| Field | Value |
|---|---|
| Revision | 1 (2026-11-04) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/018c-vihaan-displays-xplane.md` (the only file you write) |

## Goal

`Other-A380-Conversion/` is another FBW A380X → X-Plane 12 conversion ("A380 for X-Plane 12" by
Vihaan2012-cmyk, GPLv3). FXPC uses it as a **reference only** (PROTOCOL rule 16). FXPC draws its displays
natively from the FCOM (`docs/10` row 13); next are the **ND**, the **first officer's side** and the
**7-segment devices** (FCU, clock, RTPI, BAT, ISIS, RMPs). Their displays are FBW's own code in Chromium, so
**their instrument code is not part of this brief**. What Claude needs is their **X-Plane-side knowledge**:
screen devices and sizes, how screens map to the cockpit model, ND terrain and weather radar data, dimming,
clicks on screens, performance, and the problems they hit. Facts with path:line; no code pasted or
paraphrased line by line.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Their HEAD: `98d4279f32894408f5917ca7157d05c42c35f8d3`
(2026-11-02). Use `rg --no-ignore` or explicit paths (rule 10). Line counts measured by Claude.

- Docs under `Other-A380-Conversion/docs/`: `screens.md`, `display-stream.md`, `browser-screens.md`,
  `map-data.md`, `wxr.md`, `msfs-port.md` (62 KB: use `rg` for screens, ND, terrain, FCU, RMP, ISIS, BAT,
  clock, RTPI, dimming, click), `deep/debug_screen_clicks.md`, `deep/debug_start_fps.md`,
  `superpowers/plans/2026-10-22-nd-terrain.md`, `…/2026-10-22-wxr-additions.md`,
  `…/2026-10-22-native-rmp.md`, `…/2026-10-22-popouts-vr.md`, `…/2026-10-23-laminar-style-displays.md`,
  `…/2026-10-15-native-glass.md` (measurements only), `…/2026-11-01-chromium-displays.md` (113 KB:
  measurements and X-Plane findings only, via `rg`).
- Code (X-Plane side only): `Other-A380-Conversion/src/display/` (9,419 lines; `screens.rs` holds their
  screen list), `src/mapdata/` (4,977), `src/wxr/` (1,278), `crates/terrain_map/` (1,692), `crates/rmp/`
  (2,297), `msfs2xp-aircraft/src/screens.rs` (137), `src/cds_reconf.rs`, `src/baro_link.rs`,
  `src/afs_events.rs`, `src/terrain_probe.rs`, `src/light_spills.rs` (only where it dims screens).
- FXPC's own screen list, for comparison: `bridge/src/cds/` and `overlays/` (the `[[screen]]` bindings).

## Exclusions

- PROTOCOL rule 16: closed paths never opened (`src/js/` in particular); `fbw/`, `html_ui/`, `xp-ui/` not
  used. `src/browser_screens/` is their Chromium host: read it only for the device facts in question 1.
- No web fetches.

## Questions

1. **Screen devices.** One row per cockpit screen (PFD L/R, ND L/R, EWD, SD, MFD L/R, ISIS, RMP 1–3, FCU,
   BAT, clock, RTPI, OIT L/R, EFB): their device id, pixel size, the cockpit texture or mesh it binds to
   (`ATTR_cockpit_device` id), the MSFS `panel.cfg` line it comes from if cited, and FXPC's matching device
   from `bridge/src/cds/` (or "none yet").
2. **ND data.** How they produce the terrain picture (data source in X-Plane, resolution, update rate,
   colours as numbers, threads), the weather radar picture (X-Plane datarefs or APIs used, names exactly as
   written), and any other ND data source (TCAS traffic, navaids, airports), each with citations.
3. **F/O side.** Everything that differs between the captain's and first officer's screens (indices,
   side-specific variables, sources, terrain/WXR per side), cited.
4. **7-segment devices.** For FCU (EFIS CP and AFS CP windows), clock, RTPI, BAT, ISIS and RMPs: what drives
   each (variables or datarefs by name), power and test behaviour, brightness or dimming inputs, and any
   X-Plane problem they hit. Font: only whether a font file is needed and where it comes from.
5. **Dimming, clicks, popouts.** How screen brightness and dimming regions work, how mouse clicks reach a
   screen (device-local coordinates, manipulators, X-Plane calls by name), and popout/VR findings, cited.
6. **Performance.** Every measured cost they report for screens in X-Plane (ms per frame, fps, memory,
   GPU), with the conditions and citation. Separate their Chromium numbers from their native-drawing
   numbers.
7. **Known problems.** X-Plane bugs, workarounds and open issues for these screens, cited.

## Output schema

Markdown: `## 1. Screen devices` (table: screen, their id, size, texture/mesh, panel.cfg source, FXPC
device, citation), `## 2. ND data`, `## 3. F/O side`, `## 4. 7-segment devices` (table per device),
`## 5. Dimming, clicks, popouts`, `## 6. Performance` (table: what, number, conditions, citation),
`## 7. Known problems`, `## Extra findings`, `## Commands used`, `## Could not do / open issues`.
First line: brief 018c, revision 1, the model, the date, their HEAD SHA.

## Acceptance criteria

- Claude opens at least 5 citations, including two rows of table 1 and one performance row.
- Every input doc above is cited at least once, or listed under "Could not do" with a reason.
- No code pasted or paraphrased line by line; no closed path opened (rule 16).

Every factual claim must cite path:line or a URL; mark anything else [inferred].
