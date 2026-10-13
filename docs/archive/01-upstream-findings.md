# Upstream findings (flybywiresim/aircraft, A380X)

All **[measured]** unless marked otherwise. Commands were run from `/mnt/data/fxpc/fbw-aircraft`
(a `--depth 1` clone with submodules): by nacelle-sim in fish 4.6.0 (session 1), and by Claude Code with
nacelle-sim's OK (session 2, 2026-09-19; commands in `03-open-questions-and-next-steps.md`). Package root used below:

```
P=fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X
L=large-files/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X
```

**Pinned upstream (A0):** main repo `0a808f087932b8c46a022b9d98d35f04151a12a4` (the default-branch
tip when cloned, **not** the v0.14.0 release tag); `large-files` submodule
`5f07408bfec09c66dd6b5c5e484027f64664fb43`, which matches the pointer the main repo records (no `+` in
`git submodule status`). All session-2 numbers below are for these commits.

## Sizes

| Path | Size |
|---|---|
| `fbw-a380x/src/base` | 100 MB |
| `large-files/fbw-a380x/src/base` | 5.3 GB (includes textures for everything; how much is the default livery is unknown) |

## Attachment folders (`<root>/attachments/flybywire/`)

- Small tree: `Function_Exterior_A380X_RR`, `Function_Interior_A380X`, `Function_Interior_A380X_Cabin`,
  `Part_Exterior_Fuselage`, `Part_Exterior_Gear_Body_LH`, `Part_Exterior_Gear_Body_RH`,
  `Part_Exterior_Gear_Nose`, `Part_Exterior_Gear_Wing_LH`, `Part_Exterior_Gear_Wing_RH`,
  `Part_Exterior_Wings`, `Part_Interior_Cabin`, `Part_Interior_Cabin_Seats`, `Part_Interior_Cockpit`
- Large-files tree: the same `Part_*` folders plus `Part_Interior_A380`; no `Function_*` folders.
- `Function_*` folders contained **no glTFs** [measured]; that they hold behavior/config is [inferred].

## Model files: 24 glTFs [measured, list complete]

Small tree: `Part_Exterior_Gear_Body_LH/model/A380_GEAR_BODY_LH_LOD00.gltf`, `..._RH/..._RH_LOD00.gltf`.

Large-files tree:
- Fuselage: `A380_FUSELAGE.gltf`, `_LOD02`, `_LOD03`
- Gear: `A380_GEAR_BODY_LH_LOD00`, `_RH_LOD00`, `A380_GEAR_NOSE`, `_LOD01`, `A380_GEAR_WING_LH`, `_RH`
- Wings: `A380_WINGS`, `_LOD01`, `_LOD02`
- Interior: `Part_Interior_A380/model/FBW_A380X_INTERIOR.gltf`
- Cabin: `A380_CABIN_LOD00`, `_LOD01`, `_LOD02`; seats: `A380_CABIN_SEATS_LOD00`
- Cockpit: `A380_COCKPIT_LOD00` … `_LOD03`
- Common: `common/model/Helper.gltf`

Observations: LODs are separate files; the gear body LOD00 files exist in both trees (the large-files
copy probably wins in the build [inferred]); **no engine, tail, door or control-surface glTFs** appeared —
probably inside the fuselage/wings files [inferred].

## Behavior XML

- Main cockpit behaviors: `$P/attachments/flybywire/Part_Interior_Cockpit/model/A380_Cockpit_Behavior.xml`
  (5,490 lines).
- **Plus 36 more XML files** under `.../Part_Interior_Cockpit/model/behaviour/` (session 2): A380 panel
  files such as `fcu.xml`, `rmp.xml`, `kccu.xml`, `overhead/*.xml`, `pedestal/`, `generic/`, and the
  template definitions in `legacy/generated/`. Commands A1–A3 read only the main file.
- **Only 1 raw `<Animation` block** across both trees — behaviors are almost entirely `UseTemplate` calls.
- **484 distinct `L:` variable names** in behavior XML (regex `L:[A-Za-z0-9_]+`; may include template
  fragments; excludes variables used only in instrument/systems code).

### `UseTemplate` histogram (top 30, ~1,064 uses; tail unseen)

| Uses | Template | Uses | Template |
|---:|---|---:|---|
| 118 | ASOBO_GT_Interaction_Tooltip | 20 | FBW_Airbus_Fuel_Pump |
| 91 | FBW_Push_Toggle | 20 | FBW_A380X_RMP_Button |
| 88 | FBW_A380X_Laptop_Keyboard_Key_Template | 20 | ASOBO_GT_Visibility_Code |
| 69 | FBW_MCDU_BUTTON_Template | 19 | ASOBO_LIGHTING_Potentiometer_Emissive_Template |
| 65 | ASOBO_LIGHTING_Panel_Emissive_Template | 19 | ASOBO_GT_Emissive_Gauge |
| 63 | FBW_A380_KCCU_Generic_Button | 18 | FBW_Airbus_DCDU_Generic_Inop_Switch |
| 61 | ASOBO_GT_Anim | 18 | FBW_A380X_BacklightIndicator_Button_Template |
| 48 | FBW_Covered_Push_Toggle | 16 | FBW_Spoiler_Surface_Template |
| 42 | FBW_Anim_Interactions | 16 | FBW_Gnd_Equipment |
| 42 | ASOBO_GT_Anim_Code | 16 | FBW_A380X_Components_Door |
| 39 | ASOBO_GT_Component_Emissive_Gauge | 15 | A32NX_Audio_Panel_Volume_Dummy |
| 27 | FBW_Push_Held | 14 | ASOBO_GT_Switch_3States |
| 25 | FBW_AIRBUS_Push_Dummy_Template | 13 | FBW_Control_Surface_Template |
| 23 | FBW_Stepless_Potentiometer | 13 | FBW_A380X_ND_Setting_Label_Template |
| 20 | FBW_Airbus_Fuel_Pump | 13 | FBW_A380X_GenericEmissive / ASOBO_GT_Push_Button_Airliner |

**Transcription error in this table (found in session 2):** `FBW_Airbus_Fuel_Pump` appears twice
(left column last row, right column first row) and the last cell holds two templates, so this is not
exactly the top 30. Re-capture the histogram if the exact tail matters. Also, uses ≠ distinct nodes:
`FBW_Push_Toggle` has 91 uses by this grep (one is the nested use inside `FBW_Covered_Push_Toggle`'s
definition), 90 real usages and 70 distinct literal `NODE_ID`s across the 37 cockpit behavior files.

The top 10 account for ~687 uses. **[inferred, rough]** grouping of the top 30: buttons/switches/pots/
tooltips ≈ 420; panel lighting/emissives ≈ 170; buttons feeding HTML instruments (laptop keys, MCDU,
KCCU, RMP, DCDU) ≈ 270; gear/doors/surfaces/spoilers ≈ 60.

`ASOBO_*` templates are defined by the MSFS SDK, not this repo. `FBW_*` ones are defined in the repo.

### `FBW_Anim_Interactions` [measured, seen in the A32NX tree]

Takes `ANIM_TYPE` (e.g. `KNOB`, `KORRY_BUTTON`), `ANIM_TEMPLATE` (a per-control template name such as
`FBW_Airbus_ADIRS_Knob`) and `ID`. The type list is small but the per-control list is probably long.

## `FBW_Push_Toggle`

**Definition:** `$P/attachments/flybywire/Part_Interior_Cockpit/model/behaviour/legacy/generated/A32NX_Interior_Generics.xml`
(template at lines 185–330, read in full in session 2). Upstream's own `AGENTS.md` says behavior XML in
`generated` folders is generated and must not be hand-edited; the generator itself was not located.

It wraps `ASOBO_GT_Push_Button_Airliner` with `NODE_ID` and `ANIM_NAME` both set to `#NODE_ID#`.

Parameters seen:
- `NODE_ID`, `TOGGLE_SIMVAR` (state variable), `MOMENTARY`, `INVERTED`, `INVERTED_ANIMATION`,
  `DOWN_CODE`, `LEFT_SINGLE_CODE`, `DISABLE_SEQ1/2`, `TOOLTIPID`
- Power: `SEQ_POWERED`, `SEQ1_POWERED`, `SEQ2_POWERED` (defaults `1`)
- Lamps: `SEQ1_CODE`, `SEQ2_CODE`, `SEQn_EMISSIVE_DRIVES_VISIBILITY`, `SEQn_CODE_DRIVES_VISIBILITY`
- `NORMALIZED_TIME_1` = 0.1, `NORMALIZED_TIME_2` = 0.5 (press timing; exact semantics **[unverified]**)
- `WWISE_EVENT_1/2`: `mpb1on`/`mpb1off` (momentary) or `pb1on`/`pb1off`
- Momentary buttons track state in `L:XMLVAR_Momentary_#NODE_ID#_Pressed`
- Default `EMISSIVE_DIM`: `(L:A32NX_OVHD_INTLT_ANN, number) 2 == if{ 0.1 } els{ 1 }`

**Lamp formula [measured].** For each lamp n in {1, 2}:

```
SEQn_EMISSIVE = ((SEQn_CODE  or  (L:A32NX_OVHD_INTLT_ANN) == 0)  and SEQn_POWERED and SEQ_POWERED) * EMISSIVE_DIM
```

i.e. the lamp shows if its condition is true or the annunciator switch is 0, gated by power, and
multiplied by 0.1 when the switch is 2. That 0 = TEST and 2 = DIM is **[inferred]** from this formula,
not from the switch definition. This is one template shared by every button, so lamp conversion is
**one derived-variable template**, not hundreds of expressions.

Both branches are now verified (session 2, lines 277–321). When `SEQn_CODE` is present, SEQ1 and SEQ2
use the identical formula above. When it is absent, **the two lamps differ**:
- SEQ1 without `SEQ1_CODE`: lights only in TEST (gated by power, dimmed).
- SEQ2 without `SEQ2_CODE`: if `TOGGLE_SIMVAR` is set, the condition is `(TOGGLE_SIMVAR, Bool)`
  (or its negation if `INVERTED`); only without a `TOGGLE_SIMVAR` does it fall back to TEST only.
- `DISABLE_SEQn` forces that lamp to 0.
- Upstream quirk: the non-inverted branch is written `<false>` (lowercase) at line 306, while every
  other branch uses `<False>`. Whether MSFS treats these alike is unknown. The converter should read
  it as False.

**Click and state [measured, lines 225–275].** With `TOGGLE_SIMVAR` set, `LEFT_SINGLE_CODE` is
`(TOGGLE_SIMVAR, Bool) ! (>TOGGLE_SIMVAR)`: a click toggles the L:var directly. For non-momentary buttons
without `DOWN_CODE`, `DOWN_STATE_CODE` is `(TOGGLE_SIMVAR)` (negated if `INVERTED_ANIMATION`), so the
button's pressed-in state follows the variable. How `ASOBO_GT_Push_Button_Airliner` turns
`DOWN_STATE_CODE` and `NORMALIZED_TIME_1/2` into animation positions is SDK-internal **[unverified]**.
Of the 90 usages, 47 set `TOGGLE_SIMVAR` and 3 are `MOMENTARY`; the rest use custom `LEFT_SINGLE_CODE`.

**Real usage** (A380X, `A380_Cockpit_Behavior.xml` ~line 1622):

```xml
<UseTemplate Name="FBW_Push_Toggle">
    <NODE_ID>PUSH_OVHD_ELEC_COMMERCIAL2</NODE_ID>
    <TOGGLE_SIMVAR>L:A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON</TOGGLE_SIMVAR>
    <SEQ_POWERED>(L:A32NX_ELEC_DC_2_BUS_IS_POWERED, Bool)</SEQ_POWERED>
    <SEQ2_CODE>(L:A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, Bool) !</SEQ2_CODE>
    <SEQ1_EMISSIVE_DRIVES_VISIBILITY>False</SEQ1_EMISSIVE_DRIVES_VISIBILITY>
    <SEQ2_EMISSIVE_DRIVES_VISIBILITY>False</SEQ2_EMISSIVE_DRIVES_VISIBILITY>
    <SEQ1_CODE_DRIVES_VISIBILITY>False</SEQ1_CODE_DRIVES_VISIBILITY>
    <SEQ2_CODE_DRIVES_VISIBILITY>False</SEQ2_CODE_DRIVES_VISIBILITY>
    <TOOLTIPID>%((L:A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, Bool))%{if}Turn OFF
        commercial%{else}Turn ON commercial%{end}</TOOLTIPID>
</UseTemplate>
```

At this commit the block is lines 1622–1633 (`NODE_ID` on 1623); it matches the capture above exactly.

`PUSH_OVHD_ELEC_GALYCAB` (lines 1648–1659, now captured in full): `SEQ_POWERED` = DC 2 bus,
`SEQ1_CODE` = `(L:A32NX_OVHD_ELEC_GALY_AND_CAB_PB_HAS_FAULT, Bool)` (FAULT),
`SEQ2_CODE` = `(L:A32NX_OVHD_ELEC_GALY_AND_CAB_PB_IS_AUTO, Bool) !`, and a state-dependent tooltip.
It omits `SEQ1_EMISSIVE_DRIVES_VISIBILITY`, which makes no difference because the template's
default is `False`.

**Shared variables [measured]:** `PUSH_OVHD_ELEC_COMMERCIAL`, `_COMMERCIAL2` and `_ELMU` all use
`A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON`; `_GALYCAB` and `_PAX` share
`A32NX_OVHD_ELEC_GALY_AND_CAB_PB_IS_AUTO`. Session 2 adds:
- In the glTF each of these is a **separate mesh node** with its own `PUSH_BASE.*` parent and its own
  same-named animation.
- Their `SEQ_POWERED` differs: COMMERCIAL = DC 1 and DC ESS; COMMERCIAL2, ELMU and GALYCAB = DC 2;
  PAX = DC ESS.

So they are distinct physical buttons in the model. That the shared variable is an upstream stand-in
for unimplemented systems is **[inferred]**; ask the systems dev. The map must allow many nodes → one
variable either way.

Another upstream inconsistency: `PUSH_OVHD_AIRCOND_PACK1`'s tooltip reads
`L:A32NX_AIRCOND_PACK1_TOGGLE`, while its `TOGGLE_SIMVAR` is `L:A32NX_OVHD_COND_PACK_1_PB_IS_ON`.

**Tooltips** are state-dependent (`%{if}…%{else}…%{end}`); X-Plane manipulator tooltips are static, so
pick one wording per button or split it [inferred].

## Cockpit glTF [measured]

`Part_Interior_Cockpit/model/A380_COCKPIT_LOD00.gltf` (large-files tree): **4,205 nodes, 1,040 named
animations.** First 15 names (name, channel count): `SEAT_CPT_MOVE_UP_DOWN_ANIM` (8),
`SEAT_CPT_MOVE_FWD_AFT_ANIM` (1), `BIGARMREST_CPT_STOW_ANIM` (1), `BIGARMREST_CPT_UP_DOWN_ANIM` (2),
`BIGARMREST_CPT_TILT_ANIM` (2), `SEAT_CPT_MOVE_FWD_AFT_CLICK` (1), `SEAT_CPT_MOVE_UP_DOWN_CLICK` (1),
`SMALLARMREST_CPT_STOW_ANIM` (2), `SMALLARMREST_CPT_FWD_ANIM` (2), `SEAT_FO_*` equivalents.

So keyframes live in the glTF, some animations drive several channels/bones, and the 1,040 include
non-button items (seats, armrests). The `_ANIM` / `_CLICK` naming suggests separate animations for
motion and click targets [inferred].

**File facts (session 2):**
- All 4,205 node names and all 1,040 animation names are unique (`sort -u` count = total).
- **The LOD00 buffer is split in the repo:** `A380_COCKPIT_LOD00.bin.part01` (104,857,600 bytes =
  100 MiB) + `.part02` (855,024 bytes). The glTF references `A380_COCKPIT_LOD00.bin`, which does
  **not exist** in the clone. The two parts joined in order equal the declared `byteLength`
  (105,712,624), and keyframes decode to sensible values. So it is a plain byte split **[inferred,
  strongly]**. How FBW's build rejoins it was not found (grep of js/mjs/ts/sh/json/py for `part0`).
  LOD01–03 each have a single `.bin`. **A Blender import needs a joined copy first**, and that copy
  cannot live in the read-only clone.
- Exporter (`asset.generator`): *"Khronos glTF Blender I/O v4.5.51 and Asobo Studio MSFS2024 Blender
  I/O v6.4.4 with Blender v4.5.10"*. That is the same Blender series as our target.
- `extensionsRequired: ["MSFT_texture_dds"]` (textures are DDS). `extensionsUsed` also lists ~15
  `ASOBO_*` extensions, including `ASOBO_property_animation`, `ASOBO_material_*`, `ASOBO_tags`,
  `ASOBO_unique_id` (on every node checked) and `ASOBO_asset_optimized` with
  `UseOnlyFilenameForImageURI: true`: image URIs are bare file names and the textures sit in
  `$L/.../Part_Interior_Cockpit/texture/`, not beside the glTF.

## Vertex data packing [measured 2026-09-20, verified over all 3,558 primitives]

MSFS does **not** store vertex data the way a standard glTF reader expects. Decoding it naively
produces garbage UVs. Measured rules for `A380_COCKPIT_LOD00.gltf`:

| Attribute | Declared | Actually | Decode |
|---|---|---|---|
| `POSITION` | VEC3 float32 | as declared | metres |
| `NORMAL` | **VEC4** int8 | 3 components + padding | `xyz / 127` — unit length in every primitive |
| `TANGENT` | VEC4 int8 | 3 components + sign | `xyz / 127`, `w` is handedness |
| `TEXCOORD_0`, `TEXCOORD_1` | VEC2 int16 | **half-precision floats** | reinterpret the bits as float16 |
| `COLOR_0` | VEC4 uint16 | **half-precision floats** | reinterpret as float16 (1.0 = white) |

Evidence: `COLOR_0` is 15360 everywhere, which is `0x3C00` = 1.0 in float16. Read as float16, all 3,558
primitives give finite UVs in a sane range; read as integers they do not. No accessor sets
`normalized`, and `NORMAL` being VEC4 is itself off-spec.

Vertex data is **interleaved**: bufferView strides of 36, 44 and 48 bytes. A reader must honour the
stride and must not read a full stride past the last element, or it runs off the end of the buffer.

## XML ↔ glTF join (commands A1–A3, A2n, A3n; per-template split by script)

Hypothesis: an XML `NODE_ID` names a glTF node **and** a glTF animation of the same name
(`FBW_Push_Toggle` sets `ANIM_NAME = #NODE_ID#`).

| Set (cockpit LOD00) | XML IDs | also a node name | also an animation name |
|---|---:|---:|---:|
| Main behavior file (A1/A3/A3n) | 543 | 325 | 248 |
| All 37 cockpit behavior files | 644 | 400 | 315 |

Per template, main file (IDs → node / animation matches):

| Template | IDs | node | anim |
|---|---:|---:|---:|
| `FBW_Push_Toggle` | 60 | 45 | 44 |
| `FBW_Covered_Push_Toggle` | 46 | 43 | 43 |
| `FBW_Airbus_Fuel_Pump` | 20 | 20 | 20 |
| `FBW_Stepless_Potentiometer` | 21 | 20 | 16 |
| `FBW_Push_Held` | 16 | 10 | 8 |
| `ASOBO_LIGHTING_Panel_Emissive_Template` | 60 | 38 | 23 |
| `ASOBO_GT_Component_Emissive_Gauge` | 28 | 26 | 0 |
| `ASOBO_LIGHTING_Potentiometer_Emissive_Template` | 16 | 13 | 0 |
| `ASOBO_GT_Interaction_Tooltip` | 119 | 10 | 8 |
| `FBW_Airbus_DCDU_Generic_Inop_Switch` | 18 | 0 | 0 |
| `FBW_AIRBUS_Push_Dummy_Template` | 16 | 0 | 0 |
| `A32NX_Audio_Panel_Volume_Dummy` | 15 | 0 | 0 |
| small `FBW_Airbus_*` switch templates (fire, battery, gen, ext pwr, bleed, crossfeed, anti-ice) | 4–9 each | all | all |

- **218 of the 543 main-file IDs name no node in any of the 24 glTFs** (both trees). By prefix: PUSH
  139, KNOB 33 (e.g. the `KNOB_AUDIOL_*`/`KNOB_AUDIOR_*` series), LIGHTS 19, SWITCH 6, others ≤ 4. That
  these are stale or A32NX-era entries is **[inferred]**.
- 16 `FBW_Push_Toggle` IDs have no same-named animation, e.g. `PUSH_OVHD_ADIRS`, `PUSH_OVHD_HYD_PTU`,
  `PUSH_OVHD_EVAC_HORN`, `PUSH_CKPT_DOOR`.
- Emissive-only templates name real nodes but no animations, which is expected since they don't move.

**Verdict:**
- **Confirmed** for animating button and switch templates: where the node exists, the same-named
  animation almost always exists too (Push_Toggle 44/45, Covered 43/43, Fuel_Pump 20/20).
- **Refuted as a universal rule:** about 40% of XML `NODE_ID`s point at nothing. The converter must treat
  "no such node" or "no such animation" as *skip and report*, not as an error.

## Lamp nodes

- Lamp meshes follow `<NODE_ID>_SEQ1` / `<NODE_ID>_SEQ2`: LOD00 has 598 nodes ending `_SEQ1` and 299
  ending `_SEQ2`.
- Of the 60 `FBW_Push_Toggle` IDs in the main file, 33 have an `_SEQ1` node and 44 have an `_SEQ2` node.
- That the ASOBO template lights these nodes *by name* is **[inferred]**; the SDK internals are not in
  the repo.
- `PUSH_OVHD_ELEC_GALYCAB` sets a `SEQ1_CODE` (FAULT) but has **no `_SEQ1` node**, so its FAULT lamp has
  no mesh under that name.

21 `FBW_Push_Toggle` usages have both lamp codes, both lamp nodes, a same-named animation, a
`TOGGLE_SIMVAR` and are not momentary. Examples: `PUSH_OVHD_AIRCOND_PACK1`/`2`, `_HOTAIR`,
`PUSH_OVHD_HYD_ENG1PUMP`…`ENG4PUMPB`, `PUSH_OVHD_APU_MASTERSW`, `PUSH_OVHD_VENTILATION_SMOKE`, and three
cargo air-con buttons in `behaviour/overhead/cargo-air-cond.xml`.

## Slice button: `PUSH_OVHD_ELEC_COMMERCIAL2` in the cockpit glTF (command D + script)

```
PUSH_BASE.148                         mesh; t=(-0.1329, 3.4753, 32.2324) m, rotated (quaternion
│                                     (0, -0.2144, 0.9768, ~0)); static
└─ PUSH_OVHD_ELEC_COMMERCIAL2         node 2962, mesh; material A380_COCKPIT_OVHD_KNOBS_4k (no emissive)
   ├─ PUSH_OVHD_ELEC_COMMERCIAL2_SEQ2 mesh; material A380_PUSHBUTTON_DECAL (emissive)  ← the OFF lamp
   └─ PUSH_OVHD_ELEC_COMMERCIAL.002   mesh; material A380_PUSHBUTTON_DECAL (emissive)  ← [inferred] legend
```

- **Animation `PUSH_OVHD_ELEC_COMMERCIAL2`:** 1 channel, `translation` of the button node, `STEP`
  interpolation, 2 keys at t = 0.041667 s and 0.083333 s. That is frames 1 and 2 at 24 fps **[inferred
  fps]**, not frames 0–100.
  - Key 1 = (-0.00001, -0.000494, 0.000059), equal to the node's rest translation.
  - Key 2 = (-0.00001, -0.001986, 0.000060).
  - So the press is **≈ 1.49 mm along the button's local −Y** (glTF units are metres). Both lamp decals
    are children, so they move with it.
- COMMERCIAL, ELMU and GALYCAB have the same 2-key STEP animation (same depth to within 0.01 mm) and a
  `_SEQ2` lamp child. Their other children differ: COMMERCIAL has a `.001` decal, while GALYCAB and ELMU
  have `DOT - OFF WHITE.*` meshes. The `.002` decal child is named after `COMMERCIAL`, not `COMMERCIAL2`, which
  suggests a duplicated object in the source .blend **[inferred]**. The name is cosmetic.
- `A380_PUSHBUTTON_DECAL` has `emissiveTexture`, `emissiveFactor` (0.779, 0.850, 1.0), `normalTexture`
  and `pbrMetallicRoughness`, and no material extensions.

## Expression vocabulary (command B)

Top tokens in `SEQn_CODE`, `SEQ[n]_POWERED` and `ANIM_CODE` values (both trees):
- operators: `*` 100, `!` 58, `+` 28, `or` 14, `and` 12, `&gt;` 3, `%` 3
- the rest: unit fragments (`Percent)`, `seconds)`, `bool)`…), parts of `A:` names (`POINT`, `TIME,`…)
  and template placeholders (`#OVERRIDE_ANIM_CODE#`, `#ANIM_LENGTH#`)

`==`, `if{`, `els{` do not appear in these tags but are in the template's default `EMISSIVE_DIM`.

Limits: grep sees only the **first line** of each value and only these tags; `EMISSIVE_CODE`,
visibility codes and so on are not covered. So the operators the derived lamp variables need are at
least `and or ! == * + % &gt; if{ } els{ }`, plus variable reads with units. That is a small evaluator.

## Sim-native `A:` variables (command C)

- Few and mostly templated: the top count is 8 (`A:CABIN SEATBELTS ALERT SWITCH`). Many names carry
  placeholders (`LIGHT POTENTIOMETER:#POTENTIOMETER#`, `CIRCUIT SWITCH ON:#CIRCUIT_ID_WIPERS#`,
  `#EMISSIVE_SIMVAR#`).
- The top 30 mix two kinds:
  - Sim state with obvious X-Plane counterparts **[inferred]**: `SIM ON GROUND`, `SURFACE RELATIVE
    GROUND SPEED`, `ELEVATOR TRIM PCT`, `RUDDER TRIM PCT`, `KOHLSMAN SETTING MB`, `LIGHT BEACON`,
    `LIGHT TAXI`.
  - MSFS system concepts with no one-to-one dataref **[inferred]**: `CIRCUIT SWITCH ON`,
    `CIRCUIT POWER SETTING`, `LIGHT POTENTIOMETER`, `FUELSYSTEM VALVE SWITCH`,
    `GENERAL ENG MASTER ALTERNATOR`, `CONTRAILS CONDITIONS MET`, `ANIMATION DELTA TIME`.
- **The hypothesis "`A:` vars map cleanly to native X-Plane datarefs" is refuted as a blanket rule.**
  Some do; the MSFS-specific ones need the systems layer or `lvar_map.yaml` entries. No gear, flap or
  surface `A:` var reached the top 30; those templates appear to use placeholders.

## Corrections to statements made earlier in the chat

1. Claude said `FBW_Push_Toggle` was "defined under the A32NX tree". **Wrong** — the log line was a
   *usage* inside another template. The definition is in the A380X cockpit `behaviour/legacy/generated/`
   file above.
2. Claude said "every L:var shown is `A32NX_`-prefixed". **Overstated** — most are, but internal
   `XMLVAR_*` variables (e.g. `XMLVAR_Momentary_…`, `XMLVAR_SWITCH_…`) also appear.
3. Claude described a push as "a bool mapped to keyframes 0 and 1". That was a guess from the knob
   template; push buttons are timed (`NORMALIZED_TIME_*`). Semantics unverified.
4. "XML entry, glTF animation and node all join on one name" was a **hypothesis** from
   `ANIM_NAME = #NODE_ID#`. Session 2 result: confirmed for animating button templates where the node
   exists; refuted as a universal rule (see "XML ↔ glTF join").
5. Session 1 said "if `SEQn_CODE` is absent, the lamp lights only in TEST". True for SEQ1 only; SEQ2
   falls back to `TOGGLE_SIMVAR` (see "Lamp formula").
6. The SEQ2 lamp formula was tagged [measured] while its branch had not been seen. It has now been
   seen and matches the SEQ1 formula.
7. Design docs said glTF animations run "frames 0–100". Wrong for pushbuttons: they have 2 STEP keys
   (frames 1–2).

## External research (web, 2026-09-19)

- Upstream README: code GPLv3; original 3D assets CC BY-NC 4.0; MSFS-derived assets under Microsoft's
  Game Content Usage Rules.
- Upstream `package.json`: A380X build copies `fbw-a380x/src/base/...` and
  `large-files/fbw-a380x/src/base/...` into the output package.
- XPlane2Blender v4.4.0: Blender 4.5 LTS support, wheel empties for X-Plane 12.2.0, transparent decal
  fix. XPlane2Blender 4.2.0 release notes: `ATTR_light_level` animations can be set per-mesh (no
  material per animated annunciator) and `ATTR_cockpit_device` is supported.
- Unofficial XPlane2Blender fork for Blender 5+ exists on x-plane.org (April 2026).
- MCP: `gvitzi/xplane-ai-mcp` (X-Plane 12 web API; datarefs/commands over HTTP/WebSocket require
  12.1.1+; flight start/update API requires 12.4.0+); `josvisser66` X-Plane Control plugin.
- GitHub blocked automated browsing of the repo tree, so everything above about repo internals comes
  from nacelle-sim's terminal output, not from browsing.
