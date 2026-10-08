# 20 — MSFS vs X-Plane 12: how each simulates the A380X

Status: **draft 1, 2026-10-07.** One section per subsystem: how MSFS does it (as FBW's A380X uses it),
how X-Plane 12 does it, what that means for the conversion, and how hard it is. Sources: accepted
briefs 001–008 (`orchestration/reports/`), `docs/10`, `docs/30`, `docs/40`, `docs/archive/01` and `04`.

Tags: **[measured]**, **[sourced]**, **[inferred]**, **[unverified]**. Difficulty is a judgment
[inferred]: **Low**, **Medium**, **High**, **Very high**.

## Summary

| Subsystem | MSFS (FBW A380X) | X-Plane 12 | Strategy | Difficulty |
|---|---|---|---|---|
| Flight model | Coefficient tables in `flight_model.cfg` | Blade-element physics from geometry (Plane Maker `.acf`) | Rebuild the `.acf` from geometry; tune against FBW's tables | High |
| Variables and events | L:vars, A:vars, O:vars; K-events from TS | Datarefs and commands | Mapping spec: L:var → our datarefs, A:var → sim datarefs, interactions → commands | Medium |
| Systems hosting | WASM (Rust, C++), Coherent JS hosts | Native plugins (C/C++/Rust), XLua 2.0 | Rust core native + XPLM bridge; C++ laws + XPLM interface | Medium |
| Cockpit displays | HTML/JS in Coherent GT, msfs-sdk FSComponent + React | Avionics devices + Panel Graphics (beta); CEF windows (beta) | Clean-room rebuild on Panel Graphics; EFB in CEF | Very high |
| Model format | glTF + ASOBO extensions, off-spec packing | OBJ8 text | Factory conversion | Medium |
| Animation and behaviour | XML templates with RPN expressions, keyframes in glTF | Dataref-driven `ANIM_*`, no expressions, no scale | Per-template rules; derived datarefs from the plugin | Medium–High |
| Interaction | Template mouse rects and events | Manipulators in one interior cockpit object, bound to commands | Generate invisible click zones + commands | Medium |
| Lighting, materials, LODs | Emissive templates, MSFS PBR, LOD files | `ATTR_light_level`, LIT textures, X-Plane 12 PBR, `ATTR_LOD` | Derived lamp datarefs; channel repack; LOD per object | Medium |
| Sound | Wwise banks + `sound.xml` (incl. Asobo's bank) | FMOD bank + `.snd` | New FMOD project from the event list | High (content) |
| Failures | FBW's own failure system + MSFS sim failures | 813 `sim/operation/failures/` datarefs + plugin logic | Port FBW's failure definitions with the systems | Medium |
| Flight planning and nav data | FBW FMS (A32NX tree) on MSFS facilities | X-Plane nav data (CIFP, `earth_*.dat`), XPLMNavigation | Port the msfs-sdk-free FMS; new nav-data backend | High |
| Performance limits | 2.87M-triangle cockpit; 5 GB KTX2 | One texture set per OBJ; sim-wide budget | Reduce, split by texture, transcode | High |

## 1. Flight model

- **MSFS:** `common/config/flight_model.cfg` (91 KB, 14 sections) describes the aircraft with weights
  and balance, 23 contact points (`:66`), geometry, and **aerodynamic coefficient tables** such as
  `lift_coef_aoa_table` (`:655`) and moment tables, plus flap and stall sections [measured, report
  007]. FBW's fly-by-wire control laws then command the surfaces (`docs/30`).
- **X-Plane:** the author supplies physical geometry. X-Plane breaks the wing "into pieces" and sums
  the forces on them (`Instructions/Plane Maker Manual.html:1355`), using airfoil files; the A330 uses
  `Airbus Root/Mid/Tip (high subsonic).afl` [measured, report 008]. The `.acf` is text: 41,402
  `P <key> <value>` lines in the A330, 27,046 of them wing geometry (`_wing`).
- **Implication:** the MSFS tables cannot be imported; the `.acf` is built from real A380 geometry in
  Plane Maker. FBW's tables, weights, speeds and contact points become **reference values** to tune
  against. The C++ fly-by-wire laws (portable) drive X-Plane's surfaces through overrides
  (`sim/operation/override/`, 68 datarefs).
- **Difficulty: High.** Flight-model tuning of a 4-engine double-decker is skilled manual work.

## 2. Variables and events

- **MSFS:** the cockpit XML reads and writes **484 distinct L:vars** (1,381 uses), 111 A:vars (205
  uses), 32 component-local O:vars and 2 E:vars; it uses **no** K:/H: events. 14 A380X TypeScript
  files reference K-events [measured, `rg` over `fbw-a380x/src/base` and `large-files/fbw-a380x`,
  2026-10-07]. Most L:vars are `A32NX_`-prefixed even in the A380X (`docs/archive/01`).
- **X-Plane:** typed **datarefs** (5,688 built in) and **commands** (3,165 built in). Plugins create
  their own of both (`XPLMRegisterDataAccessor`, `XPLMRegisterCommandHandler`) [measured, `docs/40`].
  Cockpit clicks are bound to commands: 604 of the 834 manipulators across the A330's cockpit objects are
  `ATTR_manip_command` (`docs/archive/04-xplane-target.md:79-82`).
- **Implication:** a single **mapping spec** (the old `lvar_map` idea, now internal): L:var → an FXPC
  dataref; A:var → an X-Plane dataref where one exists, otherwise plugin-computed; every click → a
  command. Many nodes can share one variable (`docs/archive/01`).
- **Difficulty: Medium.** Mechanical but large; the mapping is a factory artifact.

## 3. Systems code hosting

- **MSFS:** WASM modules loaded from `panel.cfg` (`systems.wasm`, `fbw.wasm`, `fadec-a380x.wasm`,
  `extra-backend-a380x.wasm`, `terronnd.wasm`) plus HTML/JS hosts (`SystemsHost`, `ExtrasHost`)
  [measured, report 007]. Rust targets `wasm32-wasip1` through msfs-rs; C++ uses SimConnect and MSFS
  headers.
- **X-Plane:** native plugins (`.xpl`; on Linux, SDK symbols resolve at run time,
  `xplane-sdk/README.txt:24-27`), or XLua 2.0 (beta). The A330 runs its systems as XLua scripts
  (`A333.electrical`, `A333.hydraulics`, …) [measured, report 008].
- **Implication:** the Rust core (`systems`, `a380_systems`, ~124k lines) has **no** MSFS code (report
  002), so it compiles natively behind a new XPLM bridge. The C++ control laws (101 generated files, no
  MSFS includes) keep their logic; only `FlyByWireInterface` and friends are rewritten. The TypeScript
  systems split per file (`docs/10` row 15).
- **Difficulty: Medium** (Rust/C++), **High** (TypeScript).

## 4. Cockpit displays

- **MSFS:** 24 `[VCockpitNN]` entries in `panel.cfg` render HTML gauges to named textures
  (`SCREEN_DU_PFDL`, `SCREEN_DU_NDL`, `SCREEN_ISIS_1`, …) [measured, report 007]. 10 instruments use
  msfs-sdk's FSComponent framework and 6 use React (`fbw-a380x/mach.config.js:30-48`).
- **X-Plane:** custom avionics devices (`XPLMCreateAvionicsEx`, SDK 4.1) drawn with the **Panel
  Graphics API** (12.4.4 beta) on the same rendering path as X-Plane's own glass; OBJ8 places screens
  with `ATTR_cockpit_device`. **CEF** (beta) renders HTML/CSS/JS, shown in windows only [measured,
  report 006; sourced, release notes].
- **Implication:** the msfs-sdk instruments are rebuilt clean-room (`docs/10` row 13) on Panel
  Graphics. The React EFB is a candidate for CEF. The ISIS has already been ported by the outside
  systems developer (`docs/00`).
- **Difficulty: Very high.** The largest single job, plus a beta API.

## 5. Model format

- **MSFS:** glTF 2.0 with a required `MSFT_texture_dds` extension and ~15 `ASOBO_*` extensions;
  off-spec vertex packing; a split buffer; LODs as separate files (`docs/archive/01`).
- **X-Plane:** OBJ8 text with `VT` vertices (one UV set, no vertex colour), one texture set per file,
  sticky `ATTR_*` state, `ATTR_LOD` (`docs/archive/04`).
- **Implication:** a factory conversion step (direct Python, or through Blender + XPlane2Blender;
  `docs/50` §5).
- **Difficulty: Medium.**

## 6. Animation and behaviour logic

- **MSFS:** 67 behaviour XML files; ~1,064 `UseTemplate` calls over 49 distinct ASOBO and 148 distinct FBW templates
  (report 002 Q7); conditions as RPN expressions; keyframes in the glTF (1,040 cockpit animations).
- **X-Plane:** `ANIM_trans`/`ANIM_rotate`/`ANIM_show`/`ANIM_hide` keyed to **one dataref each**; no
  expressions; **no scale animation** (`docs/archive/04`).
- **Implication:** one translation rule per FBW template; expressions (for example the lamp formula)
  become **derived datarefs** computed by the plugin; scale animations become show/hide or stay
  unconvertible.
- **Difficulty: Medium–High.**

## 7. Interaction

- **MSFS:** template-driven mouse rects (`ASOBO_GT_Interaction_*`, `FBW_Anim_Interactions`, …) that
  write L:vars directly.
- **X-Plane:** manipulators only in the single interior cockpit object; invisible
  (`ATTR_draw_disable`) click zones are standard; commands preferred (`docs/archive/04`).
- **Implication:** generate one interactive object with invisible zones and command bindings; the
  visible geometry lives in other objects.
- **Difficulty: Medium.** One open test: clicks on `ATTR_draw_disable` geometry (phase 2).

## 8. Lighting, materials and LODs

- **MSFS:** emissive textures and emissive templates; MSFS PBR channel packing; 72 base-colour
  textures for the cockpit in KTX2.
- **X-Plane:** `TEXTURE_LIT` + `ATTR_light_level` (dataref-scaled); X-Plane 12 PBR
  (`NORMAL_METALNESS`, `material_gloss`); `ATTR_LOD`.
- **Implication:** derived lamp datarefs drive `ATTR_light_level`; textures are transcoded and repacked
  (no KTX2 tool installed yet; `docs/50` §4).
- **Difficulty: Medium.**

## 9. Sound

- **MSFS:** two `sound.xml` files with 416 `WwiseEvent` entries triggered by SimVars and L:vars; Wwise
  packages `FBW_A320_NEO_1/2/3` **and Asobo's `Asobo_A320_NEO`** [measured, report 007].
- **X-Plane:** an FMOD Studio bank (`Master Bank.bank`, 16.6 MB in the A330) plus a `.snd` file that
  starts and stops events on dataref conditions (`EVENT_START_COND …`) [measured, report 008];
  the manual recommends FMOD (`Plane Maker Manual.html:2844`).
- **Implication:** all sound is new work (`docs/10` row 17). The 416 event names and their trigger
  variables become the specification for an FMOD project.
- **Difficulty: High** (content creation, not code).

## 10. Failures

- **MSFS:** FBW's own failure system (`fbw-a380x/src/systems/failures/`, 3 files; Rust `FailureType`
  in `systems`, report 002 Q5) on top of MSFS's built-in failures [inferred for the split].
- **X-Plane:** 813 `sim/operation/failures/` datarefs [measured]; the manual covers how aircraft
  respond to failures, not the list (report 008).
- **Implication:** FBW's failures travel with the ported systems; X-Plane's own failure datarefs are
  mapped where they correspond.
- **Difficulty: Medium.**

## 11. Flight planning and navigation data

- **MSFS:** FBW's FMS lives in the A32NX tree (`@fmgc/*`, 231 files, imported by 46 A380X files) and
  reads MSFS facilities through an MSFS navdata backend (Microsoft and Working Title files, `docs/10`
  rows 10–11).
- **X-Plane:** nav data in `Resources/default data/` (`CIFP/`, 15,911 files; `earth_nav.dat`,
  `earth_awy.dat`, `earth_fix.dat`) overridden by `Custom Data/` (`CIFP/`, 14,965 files) [measured,
  report 008]; XPLMNavigation FMS and flight-plan APIs since SDK 4.1 (`docs/40`).
- **Implication:** port the msfs-sdk-free FMS code; write a new nav-data backend reading X-Plane's data.
- **Difficulty: High.**

## 12. Performance limits

- **MSFS:** cockpit LOD00 alone has 2,872,887 triangles, with 2.4 GB of KTX2 for its textures
  (`docs/archive/04`).
- **X-Plane:** the A330's cockpit is ~630k vertices across ~20 objects; one texture set per OBJ
  (`docs/archive/04`).
- **Implication:** triangle reduction and LOD choice, splitting by texture, and texture-size budgets
  are factory stages, not afterthoughts.
- **Difficulty: High.**
