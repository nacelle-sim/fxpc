# Converter master plan (FBW A380X → X-Plane 12)

Decided 2026-09-20 by nacelle-sim. Supersedes the Blender-centred parts of `02-conversion-design.md`.
X-Plane facts referenced here are in `04-xplane-target.md`; upstream facts in `01-upstream-findings.md`.

## Decision

**Write a Python converter that reads FBW's glTF + behaviour XML and emits OBJ8 text directly.**
No Blender in the pipeline.

Why, given what Phase 0 measured:

- The formats are structurally close. glTF stores indexed triangles with position, normal and UV; OBJ8
  stores the same as `VT` + `IDX`/`TRIS`. The conversion is an axis flip, a UV flip and baking static
  transforms — not a rebuild.
- Plain Python already reads this glTF end to end, including the split `.bin` and decoded keyframes. The
  Blender route would first have to survive an importer that must cope with a required DDS extension and
  a buffer file that doesn't exist on disk.
- It removes the biggest risk the earlier docs named (whether XPlane2Blender is scriptable) and replaces
  it with one we can test: is our OBJ8 valid? The spec plus X-Plane's own shipping objects answer that.
- Re-running the converter after an upstream re-pin is free. Hand edits in a `.blend` would be lost.
- Refinement happens in mapping files that survive regeneration, not in a GUI.

**Amendments agreed with the decision:**
1. X-Plane's shipped aircraft are the reference implementation. They already overturned two assumptions.
2. Blender + XPlane2Blender may be installed **once**, purely as an oracle (export a known-good button
   and diff against ours) and as a viewer. It is not a build dependency.
3. MSFS's vertex packing rules come from Asobo's open-source Blender importer, read as documentation.

**Scope order:** cockpit → exterior → cabin.

## Target architecture

Modelled on how Laminar builds the A330 [measured, `04`]:

| Output object | Contents | Why |
|---|---|---|
| **One interior cockpit object** | Every manipulator, on invisible (`ATTR_draw_disable`) click zones | Clicks are only legal in the cockpit object, and every default aircraft has exactly one |
| **Visible geometry objects, one per texture sheet** | Meshes + their animations + `ATTR_light_level` lamps | One texture per OBJ is a hard format limit |
| **Lamp/annunciator object(s)** | Emissive lamp meshes | Mirrors `cockpit_annunciators.obj`; keeps lit textures together |
| **Device objects** | `ATTR_cockpit_device` surfaces for PFD/ND/ECAM/MFD | The display lane, still unowned |
| **Exterior objects** | Fuselage, wings, gear, engines | Fewer animations, no manipulators |

Splitting clicks away from visible geometry is what makes this work: because click zones are invisible,
the interactive object needs no texture, so the cockpit's 72 base-colour textures never have to be
merged into one atlas. **This rests on one unverified assumption** — that manipulators register on
`ATTR_draw_disable` geometry — which Phase 1 tests before anything is built on it.

## Pipeline

```
FBW glTF ──► reader ──┐
  (geometry,          ├──► scene model ──► planner ──► OBJ8 writer ──► out/*.obj
   animations)        │    (nodes, meshes,   (split by      (VT/IDX/TRIS,
FBW behaviour XML ────┘     anims, materials) texture &      ANIM_*, ATTR_*)
  (UseTemplate records)                       role)
map/lvar_map.yaml ─────────────────────────────┘        textures ──► KTX2→PNG + channel repack
  (L:var → dataref/command contract)
```

Stages and the problems each must solve:

1. **glTF reader.** Unpack MSFS's non-standard attributes — the rules are measured in `01` (VEC4 int8
   normals over 127, half-floats in integer UV and colour fields, interleaved strides) — join the split
   `.bin`, bake static parent transforms, flatten the hierarchy, and drop what OBJ8 can't carry (vertex
   colours, second UV set, 12 skinned meshes).
2. **Behaviour reader.** Parse `UseTemplate` records into configuration rows: node, template, state
   variable, lamp codes, power, momentary, tooltip. Never expand MSFS templates.
3. **Mapping.** One translation rule per FBW template, plus `lvar_map.yaml` for L:var → dataref/command.
   Unmapped or missing nodes are **skipped and reported**, never fatal (~40% of XML IDs name no node).
4. **Animation translation.** Dataref-value keyframes instead of time; stepped animation via doubled
   keys; quaternion channels to axis-and-angle; the 120 scale channels to `ANIM_show`/`ANIM_hide` where
   they mean visibility, otherwise reported as unconvertible.
5. **OBJ8 writer.** Correct sticky-attribute ordering, nested `ANIM` blocks, one texture set per file.
6. **Texture pipeline.** KTX2 → PNG, MSFS ALBD/COMP/NORM → X-Plane albedo + normal + material_gloss,
   normal convention fix.
7. **Coverage report.** Every node, animation and template use, with converted / skipped / unsupported
   and the reason. This is the project's progress metric.

## Phases

| Phase | Exit criterion |
|---|---|
| **0. Research** | ✅ `04-xplane-target.md` written; MSFS vertex packing measured and verified (`01`); KTX2 tool still to choose, which Phase 4 needs but Phases 1–3 do not |
| **1. Harness** | A test aircraft loads an object we produced; the invisible-click-zone question is answered in the sim; a stand-in dataref and command exist |
| **2. First button** | `PUSH_OVHD_ELEC_COMMERCIAL2` moves, lights and clicks in X-Plane; its OBJ8 text reviewed line by line and kept as a golden file |
| **3. Converter core** | The whole ELEC overhead panel converts from the XML with no per-node special cases |
| **4. Textures** | The overhead panel renders with correct materials and lit lamps |
| **5. Scale-up** | Full cockpit, then exterior, then cabin; triangle budget and LOD strategy settled |

Throughout: golden-file tests per template, deterministic byte-identical output, and the coverage report.

## Risks

- **Silent wrongness.** OBJ8 attributes are sticky, so a bad ordering rule produces a file that loads and
  renders subtly wrong across ~1,000 animations. Mitigation: conservative output first, golden files,
  and diffing against Laminar's objects.
- **Triangle budget.** 2.87M triangles in the cockpit alone against an X-Plane airliner cockpit of a few
  hundred thousand vertices. Decimation or LOD selection will be needed; unsolved.
- **Textures.** 2.4 GB of KTX2 for the cockpit, needing transcode plus channel repacking.
- **Commands, not datarefs.** X-Plane cockpits are built on commands (604 of ~870 in the A330). The FBW
  XML toggles variables. Without commands from the systems dev, manipulators fall back to dataref types.
- **No `.acf` owner**, so the test harness borrows a default aircraft. Displays remain unowned.
- **One interior object rule.** If it turned out clicks work in several objects, the architecture gets
  simpler; if invisible click zones don't work, it gets harder. Phase 1 decides.

## What the systems dev needs to tell us

Unchanged from `03`, with one addition promoted to the top: **which commands will exist, and their
names.** X-Plane's own airliners bind nearly every cockpit control to a command rather than a dataref,
so the command list shapes the manipulator half of the converter.
