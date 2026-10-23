# 60 — Factory plan: a repeatable FBW A380X → X-Plane 12 conversion

Status: **accepted by nacelle-sim 2026-10-08** (draft 1 of 2026-10-07); implementation in `tools/fxpc/`. The plan for phases 2–4 (`docs/00`). Built on `docs/10` (what may be
converted), `docs/20` (how the sims differ), `docs/30` (what the A380X contains), `docs/40` (the
X-Plane SDK) and `docs/50` (tools). Everything here is a plan [inferred] unless it cites a measurement.

## 1. Principles

1. **Re-runnable.** One command turns a pinned upstream commit into an X-Plane aircraft. Fixes go
   into rules and mapping files, never into generated output.
2. **License-aware by construction.** Every input file carries its `docs/10` class. EXCLUDED files
   never enter the pipeline; REIMPLEMENT components are written by hand from our own sources (FBW's
   values may be used since 2026-10-20, `docs/10` §2).
3. **Skip and report, don't fail.** About 40% of behaviour-XML `NODE_ID`s name no node
   (`docs/archive/01`); the factory records them and carries on.
4. **Measured coverage.** Every node, animation, template use, variable and file ends in the coverage
   report as converted / skipped / excluded / unsupported, with a reason. This is the progress metric.
5. **Verify against X-Plane itself.** Output is checked against the specs and Laminar's own aircraft,
   and finally in the running sim.
6. **Zero-touch target (nacelle-sim, 2026-10-07).** The end state is: point the factory at an FBW checkout,
   including `main`, and it converts with no manual steps:
   `fxpc build --upstream /path/to/flybywiresim/aircraft` → `out/FXPC_A380X/`.
   What makes that possible:
   - **Hand-made parts become versioned FXPC inputs ("overlays")**, not manual steps: the mapping
     spec, the per-template rules, the XPLM bridges, the clean-room displays, the base `.acf`, the
     FMOD project. The factory applies them automatically on every build.
   - **Graceful degradation on upstream drift:** anything new or changed that no rule covers (a new
     template, node, L:var or file) is reported and skipped, never fatal; the build still completes.
   - **Every build pins what it used:** the resolved upstream and large-files SHAs go in the build
     manifest, so a build from `main` is reproducible.
   - **A drift report** compares each build with the last one (coverage, classification, new
     msfs-sdk imports), so you see exactly which overlays need updating.
   Parts that will always need a human when upstream changes them: licensing re-classification of new
   files, the clean-room displays, and flight-model tuning. The factory flags them; it does not guess.

## 2. Pipeline

```
 pinned FBW commit ─► 1 INGEST ─► 2 CLASSIFY ─► 3 NORMALISE ─► 4 CONVERT (per subsystem) ─► 5 ASSEMBLE ─► 6 VALIDATE
                      (read-only)  (docs/10)     (scene model,   models · behaviour · systems   (.acf, objects,   (static checks,
                                                  mapping spec)  · displays · sound · textures  plugin, sounds)   sim + Web API)
```

| Stage | Does | Inputs | Outputs | Automatable? |
|---|---|---|---|---|
| **1. Ingest** | Record the upstream and large-files SHAs; join the split cockpit `.bin` into a work copy **outside** the clone; list every file with size and hash | `fbw-aircraft/` at a pinned tag/SHA | `work/manifest.json` | Fully |
| **2. Classify** | Tag every file with its `docs/10` class from rules (path globs, header patterns such as `Copyright (c) Microsoft Corporation`, the msfs-sdk import list) | manifest; `docs/10` as rules | `work/classes.json`; a report of unclassified files | Fully, with **human review of anything new** |
| **3. Normalise** | Decode glTF into a neutral scene model (MSFS vertex packing, hierarchy, keyframes); parse behaviour XML into one config record per `UseTemplate` (never expanding ASOBO templates); build the **mapping spec** (L:var / A:var / O:var → datarefs, clicks → commands) | glTF, XML, `sound.xml`, `panel.cfg` | scene model, template records, `map/mapping.yaml` | Fully for the decoding; the **mapping spec is curated** (names chosen once) |
| **4a. Models** | Scene model → OBJ8: axis/UV flip, bake static transforms, split by texture set, LODs, triangle budget | scene model | `out/objects/*.obj` | Fully, after the route decision (§4) |
| **4b. Behaviour** | One translation rule per FBW template (148 templates; the most used first) → `ANIM_*`, manipulators on invisible click zones, `ATTR_light_level` | template records, mapping spec | animation and manipulator sections; derived-dataref list | Rules written by hand once, then applied automatically |
| **4c. Systems** | Rust core compiled natively behind a new XPLM bridge; C++ control laws behind a new `FlyByWireInterface` on XPLM; PORTABLE TypeScript ported; derived datarefs (lamp formulas etc.) computed in the plugin | `systems`, `a380_systems`, `fbw_a380/src/model`, mapping spec | `out/plugins/fxpc/*.xpl` | Build automated; the bridges and ports are **human-written code** |
| **4d. Displays** | PFD, ND, EWD, SD, MFD, FCU, … rebuilt from the FCOM on avionics devices + Panel Graphics; EFB in CEF | real-aircraft references; FBW's display code for values only, never translated | display code inside the plugin or XLua 2 | **Human work**; the factory only packages it |
| **4e. Textures** | KTX2 → PNG/DDS; MSFS channels → X-Plane 12 PBR (albedo, normal, `material_gloss`); size budget | KTX2 + JSON sidecars | `out/textures/` | Fully, once a transcoder and the channel layout are verified |
| **4f. Sound** | The 416 `WwiseEvent` names and triggers become the FMOD event list; new sounds | `sound.xml` | event list → FMOD project | List automated; **sounds are new content** |
| **5. Assemble** | `.acf` (from a hand-built Plane Maker base, with object attachments generated), folder layout, `NOTICE.md`, `CREDITS.md` | everything above | `out/FXPC_A380X/` | Attachments and layout automated; the **flight model is hand-tuned** |
| **6. Validate** | Static: OBJ8 lint, golden files, coverage report. Live: load in X-Plane 12, set datarefs and fire commands through the Web API (datarefs and commands since 12.1.1; flight setup `/api/v3/flight` since 12.4.0, `docs/40`), check results | built aircraft | validation report | Mostly automated, plus flying by hand |

## 3. The translation table (behaviour)

The core idea from the old design (`docs/archive/02-conversion-design.md`) survives. Each FBW
template is a **configuration record**, and each gets one rule:

| FBW template (uses) | X-Plane output |
|---|---|
| `FBW_Push_Toggle` (91) | translate animation on the button node keyed to its state dataref; `ATTR_manip_command` on an invisible zone; two derived lamp datarefs → `ATTR_light_level` on the `_SEQ1`/`_SEQ2` meshes |
| `FBW_Covered_Push_Toggle` (48) | the same plus the guard's rotate animation and its own command |
| `FBW_Push_Held` (27) | momentary command (begin/end) |
| `FBW_Stepless_Potentiometer` (23) | rotate animation + axis or knob manipulator |
| `FBW_Anim_Interactions` (42) | dispatch on `ANIM_TYPE` (knob, korry button, …) |
| `ASOBO_LIGHTING_*_Emissive_Template` (65 + 19 + …) | `ATTR_light_level` from the panel-lighting datarefs |
| …down the histogram (148 FBW + 49 ASOBO templates, report 002 Q7) | |

Counts are from report 002 Q7 [measured]. Buttons that feed instruments (MCDU, KCCU, keyboards, RMP:
about 270 uses, `docs/archive/01`) wait for the display work.

## 4. Decisions still open, and the phase-2 test that settles each

| Decision | Options | Test (phase 2) | Owner |
|---|---|---|---|
| glTF → OBJ8 route | A: direct Python writer; B: Blender + XPlane2Blender via `bpy` | Import the cockpit LOD00 (joined `.bin`) with Blender's stock importer and with Asobo's add-on; hand-build one button and diff its OBJ8 against a direct writer's (`docs/50` §5) | nacelle-sim + Claude |
| Click zones | invisible zones in one interior object, or clicks on visible geometry | Does a manipulator on `ATTR_draw_disable` geometry register clicks? | nacelle-sim (in the sim) |
| Display tech | Panel Graphics (C/C++ or XLua 2) vs other | One avionics device drawing a test pattern with Panel Graphics, in 12.4.4-b4 | Claude writes it, nacelle-sim runs it. **Built 2026-10-11:** `./fxpc variant display` (XLua 2.0.0-b3; `displays/proving/fxpc_display_test`) draws a test pattern on the captain PFD (`fxpc_test_pfd_capt`); gate `display-test` passes. **Run 5:** both devices created, PFD drawn 4,675 frames, EFB page loaded, but neither screen showed it (chrome glass; `I/ACF: Found a device directive … not any of X-Plane's glass cockpit devices`) [measured]. Chrome = `GLOBAL_specular 1` on the screens object (removed); binding cause open, so run 6 logs `XPLMIsAvionicsBound` and the bus ratio X-Plane passes in (−1 = not bound, XLua 2 `XPLMDisplay.lua:267`). **Run 6:** `PFD bound=true`, `EFB bound=true`, ratio 1, PFD drawn 1,998 frames, screens still black [measured]: X-Plane binds plugin devices (the `I/ACF … not any of X-Plane's glass cockpit devices` line is informational) but the image does not reach our geometry. Run 7 splits it: the PFD as a 2D popup, and a third device on a free-floating quad made like Laminar's `FMS.obj` (`A380_DEVTEST.obj`, flags 5). **Run 9-10: test pattern seen on the real captain PFD** (§10.1). **Decided 2026-10-12 (nacelle-sim): every cockpit display is rebuilt natively on Panel Graphics** (they are REIMPLEMENT, so the drawing route is free). The API is declared only in XLua 2.0.0-b3 (`include/XPLMPanelGraphics.lua`), not in SDK 4.3.0's C headers, but X-Plane's `XPLM_64.so` exports it (`XPLMLinesWithWidth`, `XPLMFontDrawString`, `XPLMBeginRetainedDrawing`, … [measured: `nm -D`]); language: see the last row |
| EFB host | CEF window, or CEF on a cockpit screen if possible | One CEF window loading FBW's built flyPad shell with a stub bridge | Claude + nacelle-sim. **CEF on a cockpit screen is an API feature:** `contentType = xplm_WindowContentTypeBrowser` for devices a plugin creates (XLua 2.0.0-b3 `include/XPLMDisplay.lua:301`) [sourced]. The display variant shows a local page on the captain EFB (`fxpc_test_efb_capt`); the flyPad shell comes after. **2026-10-12 (nacelle-sim): AviTab (+ avitab-browser) as the tablet, with our own A380 apps (weight and balance, fuel, ground services, performance) reached from AviTab's home screen**, the way avitab-browser joins it (`docs/sources.md`: its own icon over the home screen, then `avitab/panel_enabled` 0 and its own drawing in the `AviTab.json` panel rectangle). Needs a proving test: a 2D panel texture region on the EFB screen (the shell ships empty panels, run 2), and whether our app draws there with Panel Graphics or on a stacked avionics-device quad [open]. Alternative, decision deferred (nacelle-sim, 2026-10-12): our own skinned fork of AviTab + avitab-browser with the A380 apps built in (AGPL-3.0; Navigraph and ChartFox keys are build-time secrets, `AVITAB_APIKEY_*` in AviTab's `CMakeLists.txt:80-87`, so a fork needs its own). Measured: the shared flyPad (`fbw-common/…/EFB`, 225 files) has 13 files importing msfs-sdk, among them its root `Efb.tsx` (`EventBus`), and the A380X `EFB/index.tsx` imports it too, so `docs/10` row 14's count ("1 file") covers only the A380X folder. AviTab 1.1.0 (AGPL-3.0, TeamAvitab) draws into the aircraft's 2D panel texture through an `AviTab.json` next to the `.acf`; v1.1.0's "Aircraft Managed" mode takes input as `avitab/panel_x_click`/`_y_click` + `AviTab/click_left`; it has no API for third-party apps (wiki "X‐Plane Aircraft Integration"; apps compiled into `src/core/apps/`) [sourced] |
| Systems bridge | Rust `cdylib` plugin over the XPLM C API | Load `systems` natively, step it, publish 10 datarefs | Claude + nacelle-sim. **Static part done 2026-10-11 (§9.2):** FBW's `systems` + `a380_systems` compile natively unchanged; the plugin publishes 1,889 L:vars; ground power → EXT PWR 1 → DC buses powered, natively and through the real `.xpl` in a stand-in XPLM host. In-sim load pending |
| Texture tools | **Done:** KTX-Software 4.4.2 + texture2ddecoder; BC3/BC7/BC5-signed decode verified (`docs/50` §6). Still open: X-Plane's DDS support for BC5/BC7 | Load one rewrapped DDS in X-Plane | nacelle-sim (in the sim). **Built 2026-10-11:** FBW's albedos are BC3/BC1 (129 of 130), normals BC5_SNORM (115), COMP BC7 (120) [measured]. `./fxpc variant dds` rewraps the FUSE1 and FUSE2 albedos (BC3, no FXPC processing) into DXT5 DDS without re-encoding: FUSE1 in KTX2 row order, FUSE2 flipped block by block (lossless; checked: the flipped decode equals the decode flipped at all 13 mips). The section that looks right gives X-Plane's DDS orientation. BC5/BC7 stay open: our normal and MAT maps are processed, so they need an encoder. **Run 5: inconclusive**: loaded fifth in one session, X-Plane entered "heavy memory pressure" and never finished loading [measured]. **Run 6: settled.** Loaded first, no memory pressure; FUSE1 (KTX2 row order) looks right, FUSE2 (flipped) shows upside-down text on the left and scrambled UV islands on the right (`xplane-log-runs/pics/leftdds.png`, `rightdds.png`) [measured]. So X-Plane reads DDS in KTX2's row order and loads BC3/DXT5: FBW's BC3 albedos rewrap into DDS losslessly, with no flip. Still open: BC5/BC7 for our processed normal and MAT maps |
| Plugin language for glue | C/C++/Rust vs XLua 2.0 | Decided after the two tests above | Claude. **Displays decided 2026-10-12 (nacelle-sim): Rust, inside the systems plugin** (`bridge/`), so they read FBW's state directly; Panel Graphics declared by hand from XLua 2.0.0-b3's `include/XPLMPanelGraphics.lua`, as `xplm.rs` declares XPLM from the headers. **First display: the captain PFD.** Clean-room source: the A380 FCOM in `fcom/` (`docs/sources.md`). The cockpit glue stays XLua 1.5 for now |

## 5. Milestones

| # | Milestone | Done when |
|---|---|---|
| M0 | Phase 1 complete | `docs/00` definition of done met, nacelle-sim signs off |
| M1 | Proving tests | Every row of §4 has a recorded result |
| M2 | One button end to end | `PUSH_OVHD_ELEC_COMMERCIAL2` moves, lights and clicks in X-Plane, from the factory (`docs/archive/01` has its full description) |
| M3 | One panel | The ELEC overhead panel converts with no per-node special cases; coverage report clean. **Static part met 2026-10-11:** 36 of 36 uses converted, 32 of 32 controls move in the glue (`panel-ELEC`), and the panel drives FBW's electrical model (`m3_elec_panel` scenario). In-sim check pending |
| M4 | Systems alive | The Rust core runs in X-Plane and drives the panel's lamps |
| M5 | Cockpit | All cockpit objects, textures and interactions; first displays |
| M6 | Flyable | `.acf` tuned; fly-by-wire laws driving surfaces; exterior and cabin |
| M7 | Release candidate | Sounds, EFB, FMS; licensing review; NOTICE and CREDITS final; re-run rehearsal on a newer upstream (§6) |

## 6. Re-ingesting upstream releases

- For releases, pin a **tag or SHA** for both repos (`docs/sources.md`). Building from `main` is
  supported (principle 6), but the build manifest records the resolved SHAs. A scheduled build against
  `main` gives an early drift report.
- To update: fetch the new pin into a fresh clone; run stages 1–2 and **diff the classification**
  (new files, changed headers, new msfs-sdk imports). A human reviews any change before conversion.
- Rerun the factory; compare coverage reports old vs new. Hand-written parts (bridges, displays,
  `.acf` tuning) are reviewed against the upstream diff of the code they mirror.
- The A380X depends on the A32NX tree (`@fmgc/*`), so A32NX changes count as A380X changes
  (`docs/30` §3).
- **Re-run rehearsal (nacelle-sim, 2026-10-14): at M7, once the build is ready for packaging**, build a
  newer FBW `main` with no changes to the factory or overlays, as a dry run for the next version. It
  measures what the factory's re-runnability is worth: how much still converts, and what the drift
  report flags for hand work. Until then every build uses `0a808f0`/`5f07408`. The drift report
  (§1 principle 6) is not built yet [measured: no "drift" in `tools/fxpc/*.py`, 2026-10-14]; the
  rehearsal needs it. The fresh upstream fetch is several GB (`large-files` alone is 5.3 GB), so it
  waits for nacelle-sim's go-ahead then.

## 7. Risks

| Risk | Effect | Mitigation |
|---|---|---|
| Displays are the largest job, on a **beta** API with no public headers | schedule; API churn | Prove Panel Graphics early (M1); keep the display code behind our own thin layer |
| Licensing ambiguity (msfs-sdk MIT vs MIT+clause; Working Title files) | rework if a class changes | Conservative defaults; classification is data, so a change is a re-run (§2 stage 2) |
| Flight model quality | the aircraft flies wrong | Real-aircraft data; FBW's tables as reference; dedicated tuning milestone (M6) |
| Triangle and texture budget (2.87M triangles, 5 GB textures) | frame rate, VRAM | Budgets in stage 4a/4e; LOD strategy decided in M3 |
| Silent OBJ8 errors (sticky attributes) | renders subtly wrong | Golden files; diff against Laminar objects; conservative output |
| Upstream churn | merge pain | Pinned SHAs; classification diff; coverage diff (§6) |
| agy reliability (permission denials) | slower research | Auto-resume (`orchestration/run.sh`); Claude verifies every citation |

## 8. Hand-off

The outside systems developer has ported the ISIS (`docs/00`). When FXPC's results are complete, the
hand-off package is the factory itself, its mapping spec (datarefs and commands), and the coverage
reports, so their systems work and ours meet at the same dataref and command names.

## 9. Implementation status (2026-10-08)

`./fxpc build` runs stages 1–6 (code in `tools/fxpc/`, rules in `overlays/`). Measured on
`0a808f0`/`5f07408`:

| Stage | State |
|---|---|
| 1 Ingest | Done: 3,336 files from `git ls-tree` (no hashing); SHAs pinned in `out/work/manifest.json` and `out/FXPC_A380X/fxpc_build.json`. Split buffers are joined in memory. |
| 2 Classify | Done: `docs/10` as rules; PORTABLE 2,500 · REIMPLEMENT 607 · EXCLUDED 36 · NOT_NEEDED 51 · UNCLASSIFIED 142. Conversion reads only PORTABLE files. |
| 3 Normalise | glTF: MSFS packing, hierarchy, skinning, animations, part discovery. Behaviour XML: FBW template expansion (defaults, overrides, inherited scope, `#PARAM#`, simple conditions) to 1,805 leaf uses in the cockpit. Mapping spec: naming in `tools/fxpc/glue.py`, exceptions in `overlays/mapping.toml`. |
| 4a Models | Exterior (7 parts) and cockpit, all LODs as OBJ8 `ATTR_LOD` (distances from MSFS `minSize`, §9.1); one OBJ per texture set; `baseColorFactor` baked into the albedo (glass alpha). |
| 4b Behaviour | Cockpit: **1,814 of 2,101 template uses converted, 167 n/a** (2026-10-11; was 202 of 1,906), 777 click zones, 1,310 commands; gear and flap levers fire X-Plane commands, the exterior light switches set X-Plane's light switches; per frame the glue reads each dataref once (481) and writes derived values only when they change. FBW rules: `FBW_Push_Toggle`, guards (`ASOBO_GT_Switch_Dummy`). Generic rules for Asobo's cockpit templates, read from the parameters FBW passes ([inferred] per rule in `templates.py`): pushbuttons, emissives (lit node = the enclosing `<Component Node>`), `ANIM_CODE` animations, rotary knobs (`ATTR_manip_command_knob`), multi-position switches (`_switch_up_down`/`_left_right`), click-code zones. Expander: `<Switch>`/`<Case>`, `NotEmpty`, `Match`, `<Test>`, scoped parameter blocks, document order. RPN: registers, string literals, `(>H:…)` and `(>F:KeyEvent)` as counter datarefs (`fxpc/hevent/*`, `fxpc/keyevent/*`). Mapping data: `[kevents]`, `[avar_lvars]`, `[avar_state]` (lighting rheostats from the flight files). Unresolved `#PARAM#` code is dropped (FBW's own code is broken there); other gaps keep the click and mark the use `partial`. Reports: `out/reports/models.md`, `behaviour.json`, `panels.md`. |
| 4c Glue | Generated XLua script (Laminar XLua, MIT/X11): 1,652 L:var datarefs (241 found, owned by the systems plugin), 1,841 derived values, 1,334 commands (build of 2026-10-11, after run 5); RPN translated to Lua (`tools/fxpc/rpn.py`). Initial values from FBW's flight files. |
| 4c Systems | `bridge/` (Rust, GPLv3) + `tools/fxpc/systems.py`: FBW's A380 Rust systems as the XPLM plugin `fxpc_systems` (§9.2). |
| 4b Exterior | 67 exterior animations (2026-10-11): gear doors, cargo doors, passenger doors, flaps and spoilers (FBW's systems; the flap lever comes from X-Plane's flap handle), ailerons, elevators, rudder and trim tab (**stand-ins**: X-Plane's deflections, signs unverified, until FBW's fly-by-wire laws run), outflow valves, RAT, reversers. Left out until their FBW driver is ported: wheel steering and tire angles, fan N1, structural flex and wobble (`overlays/models.toml [behaviour.exterior]`). Gate `exterior-rest`. |
| 4d Screens | FBW's 15 display screens (`SCREEN_DU_*`, OIT, EFB; UV 0-1 [measured]) go to `A380_COCKPIT_SCREENS.obj`; `overlays/models.toml [[screen]]` binds a screen to a cockpit device (`ATTR_cockpit_device`), else it draws switched off. **Captain PFD bound (2026-10-13):** `SCREEN_DU_PFDL` → `fxpc_pfd_capt`, a 768 x 1024 Panel Graphics device the systems plugin creates (`bridge/src/pfd.rs`, `pg.rs`, `draw.rs`). It draws, clean-room from the FCOM, the attitude section (DSC-31-20-20-30, p2287-2290), the airspeed scale (-40 general indications, p2291-2294), the heading scale (-90, p2323-2326) the vertical speed scale (-80, p2319-2322; amber alerts from the median of FBW's 3 radio altimeters, ADR backup box) and the altitude scale (-50, p2305-2311: window with the 20 ft drum, NEG, ALT, CHECK ALT, QNH/STD reference, ground ribbon): geometry and colours measured on the FCOM's PFD figure (p2281 at 400 dpi) and the section figures; data from FBW's IR 1 and ADR 1 ARINC 429 words (IR 2 for CHECK ATT and CHECK HDG) and FBW's RA 1-3, flags flash 9 s. The speed trend comes from the PRIMs on the aircraft and FBW's A380 PRIMs are not in the Rust systems, so `displays.rs` derives it from the ADR airspeed [inferred stand-in]. Below 30 kt FBW's ADR sends no computed data and the scale holds at 30 kt [inferred]. **Altitude needs a baro source:** FBW's ADR computes the baro-corrected altitude only from `A32NX_FCU_LEFT_EIS_BARO_HPA` (adirs.rs), which FBW's FCU (not ported) writes. **Decided 2026-10-13 (nacelle-sim):** until the FCU/EFIS panel is ported, the bridge feeds that word from X-Plane's `sim/cockpit2/gauges/actuators/barometer_setting_in_hg_pilot` (and `_copilot` for `FCU_RIGHT_EIS_BARO_HPA`; `overlays/systems.toml [arinc_from_sim]`), and the PFD takes STD from `barometer_setting_is_std_pilot` (`display_refs`, read through `Core::sim`); elements without a ported data source (targets, FMA, V speeds, protections) are drawn now, driven by bench inputs, and stay hidden in the sim until their data exists; the speed trend stand-in stays until PRIM data exists; the captain PFD is finished before another display starts (the F/O copy now comes after the ND, 2026-10-20). The gate's host draws the device each frame. **Display bench (2026-10-13, nacelle-sim's request):** `./fxpc bench` serves a local page that draws each native display with the plugin's own code (SVG backend), from manual inputs or from FBW's systems running natively on stand-in datarefs (decoded by `displays.rs`, as in the plugin), overlays the FCOM figures (aligned per figure in `bridge/bench/bench.toml`), and saves click notes (`out/bench/notes/`); `./fxpc bench render` writes one frame. Text size matches the sim (XPLMFontDrawString's size is the SVG em size: a pitch label 26 x 18 px in both [measured: sim shot 2026-10-13]); line and font rasterisation and cockpit brightness remain sim checks. **Displays are tested by Claude and agy on the bench only; nacelle-sim does all in-game display testing** (nacelle-sim, 2026-10-13). Not drawn yet for want of data: protection marks (FCDC), tail strike limit and beta target (PRIMs). **2026-10-14: every section of FCOM DSC-31-20-20 has drawing code** (`bridge/src/pfd/mod.rs` lists them): added on ground indications (sidestick order from X-Plane's yoke ratios once an engine runs), altitude alert (an FWS stand-in), approach guidance and LS course pointer, V/DEV, MDA, landing elevation, metres, transition flashing, backup scales (GPS altitude from X-Plane's elevation; the BUSS's AoA bands have no source and are not in the FCOM) [measured: bench renders and overlays on the section figures]. Elements fed by unported systems (MMR, FMS, AFS CP, FWS, PRIMs) are bench inputs and stay hidden in the sim. **Display order (nacelle-sim, 2026-10-20; replaces "F/O PFD next"):** EWD → SD → ND → F/O translation → 7-segment displays (FCU, clock, RTPI, BAT, ISIS, RMPs) → OIS → EFB; MFDs with the FMS (M7). All on the pinned upstream; newer streams are tested at M7 (§6). ECAM scope: displays plus a minimal ECAM core (flight phases, SD page selection, T.O/LDG memos); sensed alerts are a later FWS stream. Engine indications follow the FCOM's GP7270 (*superseded 2026-10-22: the engine is FBW's Trent 900, its values from FBW since no Trent FCOM is available; sources are now three Airbus documents, `CLAUDE.md`*). Finalization fixes come from nacelle-sim's in-sim flying. **Shared display infrastructure (2026-10-20, before the EWD):** a device table (`cds::Unit`, `cds::units`; one device per unit, refcon = index), the CDS palette and `Flag` in `bridge/src/cds/`, `Shapes` (circles, arcs, ring sectors, dashes) in `draw.rs`, `displays/` split per display, the bench's presets per display (`[display.<id>]`), per-device gate counts and `[devices.<id>]` minimums, Rust unit tests in `./fxpc systems`, and `./fxpc bench golden` (31 PFD frames; byte-identical before and after this refactor). The gate's earlier "15864 polygons" came from a stale installed plugin: HEAD's plugin and the refactored one both give 36 264 in `pfd_attitude` [measured]. |
| 4e Textures | ALB/NRM/MAT/LIT PNGs from KTX2; LIT = emissive × emissiveFactor. **Budget (2026-10-11, run 5):** at most 2048 per edge (`overlays/models.toml [textures]`, per kind if needed), flat textures 8 × 8, gate `texture-budget` (Laminar's A330: ~1.5 G texels); normal maps keep FBW's green channel. |
| 4g Lights | 21 exterior lights (`A380_LIGHTS.obj`) from FBW's 99 exterior lightdef layers. 51 interior lights not yet. |
| 5 Assemble | **Test shell only**: Laminar's A330 `.acf` with our objects, A380 eye point, objects aligned to the A330 gear (local, never shared). The real base is a Plane Maker job. |
| 6 Validate | `fxpc check` (§10) and `fxpc preview` (renders of the written OBJ8, incl. the captain's view). |

### 9.1 Decisions made while building (2026-10-08)

- **Clicks:** all manipulators on hidden geometry in one cockpit object, as in Laminar's A330
  (`A330_cockpit.obj`: all 800 manipulators on `ATTR_draw_disable` geometry) [measured]. Settles the
  §4 "click zones" question in favour of invisible zones.
- **Glue:** XLua for now (bundled from the local X-Plane install). The Rust/C++ bridge question stays open.
- **LOD distances:** faithful to MSFS `minSize` with a 60° vertical FOV [assumption]. FBW's 1 km bounds
  helpers inflate every exterior sphere to 707 m, which keeps LOD0 to 13–40 km. Per-part overrides
  can go in `overlays/models.toml` once the sim shows the cost.
- **Glass:** FBW glass transparency lives in `baseColorFactor` alpha (windshield 0.10, display glass
  0.01) [measured]; MSFS rain/wiper overlay materials are skipped.

### 9.2 The systems bridge (2026-10-11)

What it is: `bridge/` holds our code only (GPLv3): the core (`core.rs`: variable registry + FBW's
`Simulation<A380>`), the plugin (`plugin.rs`, `xplm.rs`: XPLM declared from the SDK 4.3.0 headers) and
a probe binary (`bin/probe.rs`) that runs the same core without X-Plane. `./fxpc systems` checks that
every file of FBW's two crates is PORTABLE (154 files), generates a Cargo manifest pointing at the
pinned upstream (FBW's `Cargo.lock` seeds ours), builds the plugin and the probe, and dumps every
variable the systems register to `out/work/systems_vars.json`. `./fxpc assemble` installs
`plugins/fxpc_systems/` with `systems.toml`, FBW's GPLv3 text and `THIRD_PARTY.md` (crates compiled in,
from `cargo metadata`).

How it maps [measured unless tagged]:
- FBW's MSFS bridge (`a380_systems_wasm/src/lib.rs:429-564`) is the contract: 81 A:vars, each with its MSFS
  unit. `overlays/systems.toml` maps 60 of them to X-Plane datarefs (unit and sign conversions; signs from
  FBW's own comments, `update_context.rs:1242`, `shared/mod.rs:776-783`); 21 are reported stand-ins
  (body accelerations, fuel tanks and payload stations the A330 shell lacks, doors, fires).
- Every other name is an L:var `A32NX_<name>` (prefix `lib.rs:57`): 1,889 registered, 1,256 written by
  the systems in 2 s at rest. The plugin publishes each as a writable `fxpc/lvar/<name>` and owns it; the
  glue finds those (137 of its 264) and creates the rest, so each L:var has one owner.
- Initial values: FBW's pushbuttons read their L:var every tick (`overhead/mod.rs:67-76`), so their state
  must come from outside, as in MSFS from the flight file. FBW's `common/flt/*.flt` (PORTABLE) carry
  `[LocalVars.0]` per start state (181-247 values); the factory writes them into the shipped config,
  plus `GeneratorSwitch=True` → `OVHD_ELEC_ENG_GEN_n_PB_IS_ON` (FBW's bridge copies those, `lib.rs:579-599`).
  The plugin picks the start state like MSFS hands FBW one: on ground + engines off → Apron, engines on
  → Taxi, airborne → Cruise. The glue applies the same files to its own L:vars once the plugin reports it.
- Sim-driven L:vars, applied when the dataref changes: X-Plane's ground power unit → `EXT_PWR_AVAIL:1-4`
  [inferred: one GPU feeds all four], gear handle → `GEAR_LEVER_POSITION_REQUEST` (MSFS: `gear.rs:12-49`).
- The plugin waits for an atmosphere (`barometer_current_pas` > 0): FBW's air conditioning panics in
  flight at 0 Pa (NaN clamp in `PidController`) [measured with the probe]. Panics are caught, logged
  with FBW stack frames, and stop the systems without taking X-Plane down. NaN outputs (FBW writes NaN
  TR currents with no voltage) read as 0 through the datarefs.

The APU GEN pushbuttons start ON in every state (`[flt_defaults]`, 2026-10-14): no FBW file gives MSFS's
`APU GENERATOR SWITCH`, and the FCOM's unlit pb-sw is "available to supply the electrical network", OFF
being the crew's selection (DSC-24-20-10, p1770) [sourced].

Open: MSFS K: events (generator, battery and gear switches) are not mapped yet; FBW's aspects that push
values back into MSFS (gear positions, flight controls, fuel, electrical buses) have no X-Plane side yet
(M6); the dataref names with `:` (`A32NX_EXT_PWR_AVAIL:1`) are untested in X-Plane.

## 10. Static readiness gate (sim testing starts when it is green)

nacelle-sim tests in X-Plane only after `./fxpc check` passes every line (decided 2026-10-08):

| Check | What it proves |
|---|---|
| systems | The FBW systems plugin is installed and well-formed (5 entry points; imports only XPLM, libc, unwinder); every dataref its mapping reads exists; every scenario in `tools/fxpc/scenarios/` passes with FBW's Rust systems run natively (M4: cold and dark → ground power → EXT PWR 1 → DC 1 and 2 powered) |
| exterior-rest | At X-Plane rest values (doors closed, surfaces neutral) no animated exterior object other than the gear moves more than 0.5 m from its glTF pose |
| plugin-host | The real `fxpc_systems.xpl` in a stand-in XPLM host (`tools/fxpc/xplm_host.c`): start, enable, each scenario replayed through its datarefs, a late-weather start (airborne, 0 Pa, then pressure), disable, stop; no panic, no unresolved dataref, everything unregistered; the Log.txt trace reports every L:var the scenario writes; every plugin device the screens object binds (`fxpc_pfd_capt`) is created, drawn each frame with balanced Panel Graphics state and the 440 struct size, destroyed at disable; every `fxpc_` device the plugin creates is bound; the host counts each device's own calls (up to 32 devices), and a scenario's `[devices.<id>]` table sets minimums, e.g. the attitude sphere (a mask) once IR 1 is aligned (`pfd_attitude`) |
| obj8-lint | Every object is well-formed: header, counts, index and TRIS ranges, balanced ANIM, LOD rules, ascending key tables, rotation keys at most 180° apart (glTF's short path; run 5 knobs), known directives, LIGHT_PARAM arity, textures present |
| names | Every dataref, command and light name an object uses exists (X-Plane's DataRefs.txt, Commands.txt, lights.txt, or created by our XLua script); no created name contains spaces or parentheses (run 5: RPN leaked into 10 names) |
| winding | Every drawn batch has X-Plane's front faces (winding normal against the vertex normals, as on 100% of Laminar's triangles); runs 3-8 had every triangle reversed (run 9) |
| clicks | Every control that travels (ANIM_trans) has a click zone over its whole visible face: rays along its travel that hit its node or `_SEQn` lamp legends also hit its click zone; every click batch states its own `ATTR_manip` (Laminar's form). Run 10: the zones lacked the legends, so pushbutton clicks landed only on the rim |
| overrides | No material override turns a translucent glTF material opaque ("SCREEN_*" once made the screens' backlight an opaque sheet, run 9) |
| texture-budget | The textures the objects reference total at most `[textures] texel_budget` texels (1.55 G: Laminar's A330; run 5 thrashed X-Plane's texture pager at 3.09 G) |
| glue-lua | The generated XLua script runs under LuaJIT with an XLua API stub: load, aircraft_load, after_physics and both phases of every command, with finite values throughout. Datarefs the systems own hold the systems' state at the end of the M4 scenario. The script never uses `_G` (XLua's namespace, run 6); its self-report says the flight-file values were applied, no Lua error was caught, and lamps are lit in the M4 state |
| panel-ELEC | Every template use on the ELEC panel's nodes (`overlays/models.toml [panels]`) is converted, and pressing each of its click commands in the glue moves the control (a dataref animating its click zone changes) |
| display-test | The display proving script uses only XPLM names XLua 2.0.0-b3 declares and runs under a LuaJIT stub (two devices, three PFD frames, page callbacks) |
| scenario-M2 | Pressing `fxpc/cockpit/PUSH_OVHD_ELEC_COMMERCIAL2` flips the L:var and turns the OFF lamp from 1 to 0, with DC bus 2 powered by FBW's electrical model (no stand-in) |
| assembly | An `.acf` attaches every object; every airfoil it names resolves; every object with translucent geometry is attached as glass (Plane Maker Manual.html:3330; run 9) |
| coverage | The models report exists and no part loses triangles unexpectedly |

What the gate cannot prove, and the sim test must: that X-Plane loads the systems plugin and XLua
re-links the datarefs it finds (`xlua_relink_all_drefs` exists in XLua 1.5 [measured: strings]); that
X-Plane loads every object without errors in `Log.txt`; that the cockpit/click object flags (copied from the A330) make clicks work; normal-map
direction and MAT gloss; that `ATTR_poly_os` decals don't flicker; LOD switching; light placement.

### 10.1 Sim test log

Log naming (nacelle-sim, 2026-10-08): `xplane-log-runs/<time>@<date>(c|b|g).txt` = crash / bad (something went wrong, e.g. systems) / good.

| Run | Result | Fix |
|---|---|---|
| 1 (nacelle-sim, 2026-10-08 01:26, X-Plane 12.4.4-b4; `xplane-log-runs/128@oct08.txt`) | Test shell and XLua 1.5.0r1 loaded, `fxpc.lua` ran with no Lua errors, no OBJ8 errors. Load stopped: "missing a pilot MCDU that is needed to run the Airbus FMGS" (`init_pln.cpp:1515`) — the A330's `acf/_autopilot_logic 12` needs the MCDU devices of its `FMS.obj`. Also 3 warnings: flat-colour atlases not power-of-two. | Shell sets `_autopilot_logic 0`; atlases padded to powers of two; the gate now fails on both conditions (re-run on the old output reproduced both). |
| 2 (nacelle-sim, 2026-10-08 01:30; `xplane-log-runs/132@oct08.txt`) | Atlas warnings gone. Same MCDU stop with `_autopilot_logic 0`, so that setting was not the trigger (my inference in run 1 was wrong). | The A330's embedded 2D/3D panel (after `PROPERTIES_END`) holds Airbus instruments such as `rad_DCDU`; the shell now ships empty panel sections, the form of Laminar's `A330_AI.acf`. Also `_airbus_FBW 0` (A330-only setting). The gate fails on Airbus panel instruments or FMGS logic without an MCDU device; it flags the run-2 shell. |
| 3 (nacelle-sim, 2026-10-08; `xplane-log-runs/140@oct08(g).txt`) | **Loaded.** Aircraft loaded twice (0:19, 2:26), XLua 1.5.0r1 ran `fxpc.lua` both times, clean shutdown at 3:38. No FXPC object, texture, Lua or dataref errors; only "no VR config" warnings. Confirms the run-2 fix (empty panels and/or `_airbus_FBW 0`; which one is not isolated). | — (visual and cockpit checks pending from nacelle-sim) |
| 3, visual (nacelle-sim, 2026-10-08; `xplane-log-runs/xplane-sim-test-pics/`) | Aircraft floats, gear retracted; "very low poly"; white slab through the cockpit; fragments; chrome-like warped reflections; buttons clickable but click spots offset; frame rate smooth. | **Gear:** glTF rest pose is retracted [measured: lowest point -1.94 m vs -4.76 m extended] → `ASOBO_GT_Anim` rule drives the 5 gear-extension animations from `deploy_ratio` (value/100 of the timeline, consistent with 3 gear measurements). **Placement:** from the base .acf gear contact (`_gear_y - _leg_len - _tire_radius` + half max strut deflection [assumption]) and the extended gear, baked into all geometry; objects attach at 0 (also the likely click-offset fix). **LODs:** aircraft objects get LOD0 only (Laminar: 476/486 objects without ATTR_LOD, no cockpit LODs) — FBW's LOD03 cockpit shell explains the white slab. **Shared buffers:** MSFS `extras.ASOBO_primitive` (StartIndex/PrimitiveCount/BaseVertexIndex) now honoured; ignoring it drew whole shared buffers (the `DYN_SCREEN` streak). **Normal maps:** green flipped (decoded maps are per-island tangent corrections; wrong Y sign gives the warped reflections) [inferred]. Gate: new `scenario-gear` (OBJ8 animation evaluated with the glue's values lands the wheels on the ground, 0.000 m) and `lod-policy`. |
| 4 (nacelle-sim, 2026-10-08 02:00; `xplane-log-runs/207@oct08.txt`, `pics/`) | Clean log. **Gear down, wheels on the ground, cockpit slab and fragments gone** (run-3 fixes confirmed). Still wrong: engine cowls look see-through; overhead pushbutton caps look missing or black; black panels beside the cockpit windows; display screens show the outside; mirror-like reflections in the cockpit; a translucent orange strip under the fuselage. | Found statically: the cockpit model holds an **MSFS environment occluder** (`ASOBO_material_environment_occluder`, a 7 x 55 m box through the cabin) that we drew; skipped. Display render targets (`SCREEN_*`, RTPI, CLOCK, BAT, FCU) now draw as unpowered black screens; the `COLLISION` proxy is skipped. Normals with x²+y² > 1 (0–11% of pixels per map) are clamped. The orange strip matches no material in our exterior [measured], so it is probably another add-on. Gate: new `extensions` check (every glTF extension handled or acknowledged with what is lost). Cowl see-through and cockpit reflections: not explained yet (winding consistent everywhere, MAT values match Laminar's, no alpha in those albedos). |
| 5 (nacelle-sim, 2026-10-11 14:36-14:48; `xplane-log-runs/run5-252@oct11.txt`, notes `issuesfromrun5`) | Five aircraft in one session: main, NOMAT, NRMKEEP, DISPLAY, DDS. **The systems plugin loads every time**: "built in 5-8 ms: 1890 L:vars", "start state Apron; stepping (after 2 frames)", no PANIC, no Lua errors [measured]. Main: BAT 1/2/ESS/APU caps move when clicked (so click → command → FBW's L:var works, nacelle-sim), but no lamp lights; only X-Plane's default click sounds (sound is M7). NOMAT and NRMKEEP look right, main mangled (nacelle-sim) → the run-3 green flip was wrong; NOMAT laggy with chrome wings. DISPLAY: devices created, PFD drawn 4,675 frames, EFB page loaded, both screens chrome; knobs all over the cockpit "90° off upright, like they fell off" (nacelle-sim). DDS, fifth load: `W/MEM: Entered heavy memory pressure state`, never finished. Every aircraft: `Target scale moved to 2/4 … Texture usage 1.63 gb out of 1.62 gb available` every ~10 s [measured]. | **Knobs:** the rotation axis came from the matrix's antisymmetric part, which is noise at 180°; `KNOB_EFIS_SD`'s 180° key gave an axis at right angles to its shaft and, as the largest key, set the axis for the whole knob [measured]. Now from quaternions, and keys are unwrapped along glTF's short path (Appendix C.4 [sourced]): 158 of 2,171 rotation tables had jumps over 180° [measured]. **Normals:** `normal_green = "keep"`; nrmkeep variant retired. **Chrome:** `GLOBAL_specular 1` only with a normal map, as in Laminar's A330 (41 of 52 objects) [measured]. **Displays:** rheostat −1 → 0 (zero-based, OBJ8 spec); bus 0 kept (= no bus, always powered); the test logs binding. **Lamps:** the log cannot say whether FBW's DC ESS got power or the lamps failed to show, so the plugin now writes a trace (`[trace]` in `overlays/systems.toml`: BAT and bus L:vars, the glue's BAT lamp values, writes from other plugins); `plugin-host` requires it. **Textures:** 3.09 G loaded texels against ~2 GB available; max 2048 per edge (1.23 G), flat textures 8 × 8, new gate `texture-budget`. **RPN:** the recursive-ID helper dropped `PARAMk_SUFFIX` (10 malformed RMP lamp datarefs); `names` fails on such names. DDS: re-run first in a fresh session. |
| 6 (nacelle-sim, 2026-10-11 16:38-16:47; `xplane-log-runs/run6-449@oct11.txt`, notes `issuesfromrun6.txt`, `pics/`) | DDS first, then main, then DISPLAY; no memory pressure (`Target scale 1 … headroom 3.41 gb` at load) [measured]. **DDS settled** (§4): FUSE1 right, FUSE2 scrambled. Knobs upright and turning correctly, no stutter (nacelle-sim). **Trace:** clicks reach FBW (`another plugin wrote A32NX_OVHD_ELEC_BAT_1_PB_IS_AUTO 0 -> 1`), DC ESS and AC ESS power up on BAT 1 + BAT ESS [measured]. The BAT lamp values stay 0, which is FBW's formula on batteries alone (OFF = !AUTO and DC ESS; a BAT off drops DC ESS) [measured: trace + glue code]. But no lamp lit anywhere (nacelle-sim), where the glue lights ~180-380 lamps in that state when run statically with FBW's systems (probe at BAT 1/2/ESS/APU) [measured]. ANN LT read 0 all session though FBW's flight file says 1 [measured]. DISPLAY: devices bound, screens black or chrome (nacelle-sim). Exterior: engines and wing undersides very shiny (pics). Texture pager later climbed to scale 16 as texture use rose to 2.1 GB in every aircraft [measured; cause outside our objects: inferred]. | **Flight-file values:** the glue wrote them with `_G[k] = v`, but XLua runs a script in a namespace whose parent is the master `_G` (`init.lua` `create_namespace`) [measured], so none reached the datarefs; now plain assignments in functions of the chunk; `glue-lua` fails on `_G`. **Lamps:** cause not in the log (no Lua error was logged, XLua 1.5 may not log callback errors [unverified]); the glue now reports itself (`fxpc/glue/frames`, `lamps_lit`, `flt_init`, `error` from a `pcall`) and the trace watches it plus four lamps that should light. **Chrome glass:** MAT ignored glTF's `metallicFactor`/`roughnessFactor` (display and windshield glass, sunshades: metallicFactor 0 over a metal texture) [measured]; now baked in (glTF spec). **Displays:** see §4 (run 7 experiment). |
| 7 (nacelle-sim, 2026-10-11 17:10-17:18; `xplane-log-runs/run7-519@oct11.txt`, `pics/cockpitmain.png`) | Main, then DISPLAY. **Flight-file values now apply** (`fxpc/glue/flt_init 0 -> 2`, ANN LT `0 -> 1`) and no Lua error is caught (`fxpc/glue/error = ""`) [measured]. **Lamp values reach 1 in the sim:** `PUSH_OVHD_ELEC_GEN1/seq1 0 -> 1` and `PUSH_FCU_AP1_SEQ1/emissive 0 -> 1` at t=31.6 s with DC ESS powered, back to 0 at 117.5 s [measured]; no lamp glowed (nacelle-sim). `fxpc/glue/lamps_lit` stayed 0 (census bug, below). DISPLAY: devices bound, **the 2D popup shows the test pattern** (nacelle-sim), no 3D display, no EFB. Screenshot (main, batteries on): the captain and F/O PFD/ND show the ground through the panel; EWD/SD/MFD black. | **Screens:** rays from the eye hit glass, coating ("rainbow") and backlight layers 1-2 mm in front of every screen, all in objects listed before `A380_COCKPIT_SCREENS.obj`; behind EWD/SD an opaque sunblocker, behind PFD/ND nothing until the rudder cables [measured]. So the screen quads were not drawn, consistent with glass writing depth when drawn first [inferred]; assemble now lists objects with glTF BLEND geometry last (24 objects; gate `assembly`). The EFB screen sits behind glass too (`DISPLAY_GLASS_SET3_EFB_LH`) and is visible by default (`A380X_CPT_EFB_HIDDEN` = 0) [measured]. **Lamps:** the lamp quads are the front-most surface (rays), their LIT texels hold the legends at the OBJ8 UVs, the light level reads 1 at 4000 nits [measured]; the only header difference from Laminar's lit cockpit objects is `GLOBAL_cockpit_lit`, which Laminar has on every lit object [measured], now added. **Census:** XLua makes a global table a namespace proxy that `ipairs` cannot walk (`init.lua` `namespace_write`); `LAMPS` is local now, `glue-lua` fails on such walks. **Coverage:** 560 of the glue's 1,543 lamp values drive no geometry (FCU AP1 among them; the lamp node is not in the OBJ) [measured]: open. |
| 8 (nacelle-sim, 2026-10-11 17:32-17:40; `xplane-log-runs/run8-540@oct11.txt`, `pics/poweron_cockpit_main.png`) | No visible change (nacelle-sim): PFD/ND still show the ground, no lamp glows, no floating test rectangle, EFB blank. Trace: DC ESS on, lamp values 1, `lamps_lit` 45 [measured]. The fourth run in a row whose fix rested on an inference that did not hold. | Claude now runs X-Plane itself (run 9). |
| 9 (Claude, 2026-10-11 17:56-22:06; `./fxpc shot`, `out/simshots/`) | **Claude's own sim runs** (nacelle-sim: "run it yourself"): X-Plane windowed, flight from `--new_flight_json` (UT43 grass strip, per nacelle-sim), plugin `tools/fxpc/shot/fxpc_shot.c` owns the camera (`XPLMControlCamera`; HeadShake overrides `pilots_head_*`), sets datarefs, takes screenshots; ~1.5 min per test. The first shot reproduced run 8 exactly; then bisected with offset copies, swapped device bindings and depth probes [measured: screenshots]. **Root causes:** (1) **every triangle was reversed** since run 3: FBW's MSFS glTF already has X-Plane's front faces (winding normal against the vertex normal: 479,657 of 479,814 cockpit triangles; Laminar's objects 100%) [measured], and the factory reversed them for the glTF spec's CCW rule, so every one-sided surface was culled from the front: screen quads (the "holes"), pushbutton faces (which carry the lamp legends), panel decals, the floating test quad. Two-sided materials (MIP, pedestal) hid it. (2) the `SCREEN_*` override also matched `SCREEN_DISPLAY_BACKLIGHT` (FBW: black, alpha 0.02), making it an opaque black sheet 0.9 mm in front of every screen that hid the device image on the real PFD. (3) translucent geometry lived in non-glass objects ("only objects tagged as glass will be drawn as properly translucent", Plane Maker Manual.html:3330). **Seen working in the sim:** screens drawn, panel labels and overhead synoptic lines, lamps glow (202 lit with GPU + EXT PWR 1: amber FAULT, white OFF, blue ON, green AVAIL; visible in daylight, bright at night), the Panel Graphics test pattern on the real captain PFD, the CEF page on the captain EFB. Neither run 7's draw-order explanation nor run 8's `GLOBAL_cockpit_lit` was the cause. | **Winding:** reverse only mirrored nodes (`models.py`); gate `winding` (no batch mostly reversed). **Glass:** translucent batches go to `_GLASS` (BLEND_GLASS, flags 8195/8194) and `_DECAL` (3/2) objects, as Laminar; gate `assembly` requires the glass flag. **Overrides** named per screen family; gate `overrides` (no BLEND material forced opaque). Stale objects removed on rebuild. DISPLAY variant: floating test quad and 2D popup removed (X-Plane restores popups from `Output/preferences/Miscellaneous.prf`, so the script closes it). Open: FCU/glareshield lamps have no geometry (run 7 coverage note); ANN LT TEST changes no lamp count; the run-5 normal-map decision was judged on inside-out geometry. |
| 10 (nacelle-sim, 2026-10-11 23:07-23:29; `xplane-log-runs/run9-1130@oct11.txt`, nacelle-sim's ninth log) | Main, then DISPLAY. **Run-9 fixes confirmed by nacelle-sim:** EFB and PFD on and working. One issue: "the clickspot for the pushbuttons are not exactly over the pushbutton, user has to click slightly to the left" (also seen in run 3). No FXPC error in the log; 67 trace lines show clicks reaching FBW (e.g. `another plugin wrote A32NX_OVHD_ELEC_APU_GEN_1_PB_IS_ON 0 -> 1`) [measured]. | **Clicks:** the click zone of BAT 1 had exactly the visible cap's geometry and animation, and X-Plane drew it on the cap (`show_panel_click_spots`, Claude's shot `tools/fxpc/shot/scripts/click_spots.txt`) [measured], but only on the rim: FBW's pushbutton node is the frame and rim (its only panel-facing triangles stand 0.3 mm or more above the face, 35 mm²), the face is the lamp legends `_SEQ1`/`_SEQ2` (~175 mm²), and the zone copied the node's own mesh. So the face was a hole and only the rim and side walls took clicks; from the captain's seat the visible wall is the left one [measured: geometry; the 'left' reading inferred]. Laminar's Battery 1 zone is a 10-triangle box 0.3 mm proud of its cap [measured]. Now a control's zone is every mesh under its node plus its `<NODE_ID>_SEQn` legends (73 of 768 are root nodes, e.g. the RMP knobs' lamp insets; all within 1 mm of their control) [measured], and every click batch states its own `ATTR_manip`, as each block of Laminar's `A330_cockpit.obj` does. Face coverage: 166 of 649 travelling controls had holes, now 0 (gate `clicks`); the click-spot shot shows whole faces. Open: 20 fuel pushbuttons have no click zone (`FBW_Push_Toggle` skipped: "assignment in a read-only expression"). |
| PFD (Claude, 2026-10-13; `./fxpc shot tools/fxpc/shot/scripts/pfd.txt`, `out/simshots/20261013-011110/`) | **First native display in the sim.** `fxpc_pfd_capt` created and bound (`PFD (fxpc_pfd_capt): frame 1, bound=1`); cold: red ATT flag; after ground power, IR 1-3 to NAV and FBW's 28 s attitude initialisation: the attitude section on the captain PFD screen, placed as on the FCOM figure; plane-path override phi +20 / theta 5 reads as a right bank nose up, theta 28 / phi -30 as a left bank with the red recovery chevrons [measured: screenshots]. Colours render brighter than the FCOM figure under daylight (display brightness and colour handling: polish). | PLANE BANK sign confirmed (`overlays/systems.toml`). Releasing the override after a tilt makes X-Plane report a crash: the script quits with the override on. |
| PFD scales (Claude, 2026-10-13 21:14; same script, `out/simshots/20261013-211414/`) | Airspeed and heading scales on the captain PFD with the attitude sphere: the speed scale held at 30 kt on the ground (FBW's ADR NCD), the heading scale at the runway heading (~141°) with its ends clipped; the per-scale stencil masks, recorded one after another in a frame, clip correctly in X-Plane [measured: screenshots]. Built and reviewed on the display bench first. | none |

Run 11 plan (nacelle-sim; rebuilt 2026-10-11 with the run-10 click fix, gate READY; the aircraft folders are symlinks to `out/`, so nothing to reinstall):
1. **FXPC_A380X:** click the middle of the overhead pushbuttons (BAT 1/2/ESS/APU, EXT PWR, GEN) and the glareshield MASTER WARN/CAUT: each acts where it is drawn, not to its left; the RMP volume knobs act on their lit top too.
2. **FXPC_A380X_DISPLAY:** unchanged from run 10 (PFD and EFB test pages).
