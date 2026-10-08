# 007 — MSFS side: what FBW's A380X configuration files define

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 3–8 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/007-msfs-side-config.md` |

## Goal

For `docs/20` (MSFS vs X-Plane), document **how the A380X is described to MSFS** in its configuration
files: flight model, engines, systems, sound events, panels and instruments, and aircraft variations.
These are FBW's own files (GPLv3, `docs/10` row 21), so short quotes of config keys and values are
fine (rule 7: ≤3 lines each). Report structure and meaning, not opinions.

## Inputs

All under `fbw-aircraft/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/`:
- `common/config/` (8 `.cfg` files)
- `presets/flybywire/FlyByWire_A380_842/config/` and `…_NoCabin/config/` (11 each), plus their `panel/`
- `common/sound/sound.xml`
- `attachments/flybywire/Part_Interior_Cockpit/panel/`, `…/sound/`
- `liveries/flybywire/*/` (config files only)
- any `*.flt` (8 files)

## Exclusions

Models, textures, binaries; everything outside the folder above.

## Questions

1. **File map:** every `.cfg`/`.flt`/`.xml` under the inputs: path, size, and its `[SECTION]` names
   with a key count per section.
2. **Flight model** (`flight_model.cfg` or wherever it is): which sections exist (e.g. lift, drag,
   pitch/roll/yaw moments, flaps, contact points, reference speeds, weights and balance); whether the
   aerodynamics are given as **coefficient tables** (name some table keys); number of contact points.
   Quote ≤3 lines as examples.
3. **Engines:** engine type, count, and the main tables/keys (`engines.cfg` or equivalent). Is a
   FADEC/WASM module referenced?
4. **Systems:** what `systems.cfg` (or equivalent) defines natively: electrical, hydraulics, lights,
   pitot, etc. Count entries per kind. Which systems are clearly left to FBW's own code (WASM/JS)?
   Cite comments or empty sections.
5. **Panels and instruments:** each `panel.cfg`: `[VCockpitNN]` entries (`htmlgauge` paths, sizes,
   `texture` names), and which WASM modules are loaded (`*.wasm`). Map each html gauge to an
   instrument name (PFD, ND, …).
6. **Sound:** `sound.xml` structure: how many sound events, how they are triggered (SimVar or L:var
   conditions, `WwiseEvent` names), and which Wwise packages (`.PCK`) they reference. Give counts and
   ≤5 example event names.
7. **Variations:** what `aircraft.cfg` declares (`[FLTSIM.N]` entries, liveries, presets).

## Method notes

PROTOCOL rules 2 and 15: `rg --files --no-ignore <dir>`, `rg -n '^\[' <file>` for sections,
`rg -c` for counts, `sed -n 'A,Bp'` for excerpts. Create the report first and update it after each
question (rule 14).

## Output schema

~~~markdown
# 007 — MSFS side: A380X configuration

Brief: 007 rev 1 · Model: … · Date: … · Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4

## 1. File map
| File | Size | Sections (key count) |
|---|---|---|

## 2. Flight model
## 3. Engines
## 4. Systems
## 5. Panels and instruments
| panel.cfg | VCockpit | htmlgauge / wasm | texture | instrument |
|---|---|---|---|---|
## 6. Sound
## 7. Variations
## Commands used
## Could not do / open issues
~~~

## Acceptance criteria

Every count is reproducible from "Commands used"; every claim has path:line.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
