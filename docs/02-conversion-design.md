# Conversion design (proposal — nothing here is implemented yet)

> **Superseded in part (2026-09-20).** The MSFS→X-Plane concept mapping below still stands, but the
> toolchain and slice plan do not: the converter writes OBJ8 directly and Blender is out of the
> pipeline. See `05-converter-plan.md`, and `04-xplane-target.md` for the X-Plane side.

Tags: **[measured]** seen in upstream output, **[inferred]** reasoned, **[unverified]** must be
checked (SDK docs, OBJ8 spec, or hands-on) before relying on it.

## Approach

Build a converter, not a hand port. Inputs: the cockpit/exterior glTFs (geometry + keyframed
animations) and the behavior XML (`UseTemplate` parameter records). Output: Blender scenes with
XPlane2Blender properties set, exported to OBJ8.

**Key design decision:** the `FBW_*` templates wrap `ASOBO_*` SDK templates whose internals are not in
the repo. So the converter treats each `UseTemplate` as a **configuration record** — read its
parameters (`NODE_ID`, `TOGGLE_SIMVAR`, `SEQn_CODE`, `MOMENTARY`, …) and generate the X-Plane
equivalent from what they *mean*. It does not try to expand or emulate the MSFS behavior.

## Concept mapping

| MSFS | X-Plane | Notes |
|---|---|---|
| glTF node + same-named animation (`ANIM_NAME == NODE_ID`) | OBJ8 `ANIM_*` keyed to a dataref, authored as XPlane2Blender dataref keyframes | Join **confirmed** for animating button templates where the node exists; ~40% of XML IDs name no node, so skip and report ([measured], 01). Pushbuttons are 2 STEP keys (frames 1–2), not 0–100. Multi-channel animations (e.g. 8) drive several bones from one dataref. |
| State variable (`TOGGLE_SIMVAR`, `L:` var) | Dataref from `lvar_map.yaml` | Many nodes → one variable **occurs** [measured]; the nodes are distinct buttons, so whether it is intended is unknown. The map must allow it. |
| `A:` SimVars | X-Plane native datarefs **or** systems layer | Command C: few uses; sim-state vars (on ground, trim, baro) likely map natively, while MSFS system concepts (`CIRCUIT *`, `LIGHT POTENTIOMETER`, `FUELSYSTEM VALVE SWITCH`) need mapping [inferred]. |
| Lamp `SEQ1/SEQ2` + `EMISSIVE_DIM` + power | Derived dataref → per-mesh `ATTR_light_level` animation | See "Lamps" below. XPlane2Blender supports per-mesh light-level animation [research]. |
| `LEFT_SINGLE_CODE` / `MOMENTARY` / click areas | OBJ8 manipulator (`ATTR_manip_command`, `_push`, `_toggle`, …) bound to a command or dataref | **[unverified]** exact manipulator choice per template; commands must come from the systems dev. |
| `TOOLTIPID` (state-dependent) | Manipulator tooltip (static) | One wording per button, or split. |
| `INVERTED`, `INVERTED_ANIMATION` | Flip keyframe values | |
| `NORMALIZED_TIME_1/2` (0.1 / 0.5) | Press animation timing | Semantics **[unverified]**. |
| `WWISE_EVENT_*` | FMOD sound events | Out of scope for now. |
| Separate LOD glTFs | OBJ8 LODs | **[unverified]** how XPlane2Blender models LODs (export-root LOD settings?). |
| MSFS PBR maps (packed roughness/metal/occlusion) | X-Plane 12 PBR layout | Scripted channel repack; layout details **[unverified]**. |
| HTML/React instrument textures | ??? | No equivalent built in; unowned. |

## Lamps: one derived-variable template

From the `FBW_Push_Toggle` definition [measured; SEQ1 and SEQ2 branches both verified in session 2.
Without a `SEQ2_CODE`, the SEQ2 condition defaults to `TOGGLE_SIMVAR`; see 01]:

```
lamp_n = ((SEQn_CODE or ANN==0) and SEQn_POWERED and SEQ_POWERED) * dim
dim    = 0.1 if ANN == 2 else 1          # ANN = L:A32NX_OVHD_INTLT_ANN
```

X-Plane animations take a single dataref value and evaluate no expressions. So per lamp, emit a
**derived variable** into `map/lvar_map.yaml` (section `derived:`): a name, the expression, and its
inputs. Two ways to satisfy it, to be decided with the systems dev:

1. The systems layer evaluates derived expressions (needs a small RPN evaluator: `and or ! == * if{}els{}`), or
2. The converter compiles each expression to a tree the systems layer implements directly.

Command B (01) found a small vocabulary: at least `and or ! == * + % &gt; if{ } els{ }`, plus variable
reads. It only saw first lines of a few tags, so treat it as a lower bound.

## Buckets and effort

1. **Direct** — keyframed part driven by one variable (gear, doors, surfaces, most switches/knobs).
   Automatable.
2. **Expression-driven** — lamps and logic; needs derived datarefs (above).
3. **Interaction** — click areas → manipulators; a second converter with the same repetitiveness.

Templates dominate: the top 10 cover ~687 uses. Start with a translation table for the most-used
templates (`FBW_Push_Toggle`, `FBW_Covered_Push_Toggle`, `FBW_Push_Held`, `FBW_Stepless_Potentiometer`,
`ASOBO_LIGHTING_*_Emissive_Template`, `FBW_Anim_Interactions`), then work down the histogram.

Defer the ~270 buttons that feed HTML instruments (laptop keys, MCDU, KCCU, RMP, DCDU) until the
display path is decided.

## Vertical slice (next milestone)

Convert **one** overhead pushbutton end to end:

1. Pick `PUSH_OVHD_ELEC_COMMERCIAL2`: its node, same-named animation and `_SEQ2` lamp are confirmed
   in the glTF ([measured], 01). For the second button use `PUSH_OVHD_AIRCOND_PACK1`, which has both a
   SEQ1 FAULT and a SEQ2 OFF lamp node. **Not GALYCAB**: its FAULT lamp has no `_SEQ1` node.
2. Join the split LOD00 `.bin` into a work copy outside the clone (01, "File facts"), then import the
   cockpit glTF into Blender 4.5 LTS. Isolate the button node and its animation.
3. **Hand-build** the X-Plane version in Blender's UI with XPlane2Blender: dataref keyframes for the
   press, a light-level animation for the lamp, a manipulator. Export and **read the OBJ8 text**.
4. Only then script it in `bpy`, reproducing the hand-built result exactly.
5. Register the button's variables and derived lamp variable in `lvar_map.yaml`; get the systems dev to
   publish datarefs; test live by setting datarefs through the X-Plane web API / MCP.

What the slice answers: whether XPlane2Blender's dataref and keyframe properties are cleanly
scriptable from `bpy` (**[unverified]** — the biggest technical risk in the converter plan), and what
the per-button effort really is.

## Risks

- XPlane2Blender API scriptability [unverified].
- Displays and `.acf` have no owner. Control-surface animations must line up with the `.acf`.
- Upstream churn: `master` moves daily; pin a tag/commit. The `generated/` template file suggests
  upstream regenerates it.
- Performance: a heavy airframe + double-deck cabin in OBJ8; material/draw-call cleanup needed.
- License: check any MSFS-derived assets before distribution.
