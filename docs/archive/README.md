# Archive: pre-revamp docs (2026-09-19 to 2026-09-21)

These files predate the **2026-10-07 revamp**, from when FXPC was the objects/animations lane of a
multi-person port. Their plans, lane structure and converter decision are **superseded** (see
`CLAUDE.md`). Their **[measured]** findings remain valid for the upstream commits they were measured
on: main `0a808f087932b8c46a022b9d98d35f04151a12a4` and large-files
`5f07408bfec09c66dd6b5c5e484027f64664fb43`. Cite them as `docs/archive/<file>:<line>`. Paths inside
these files still use their old locations (`docs/0N-…`, `map/…`).

| File | Still useful | Superseded |
|---|---|---|
| `00-project-charter.md` | The upstream pin | Lanes, toolchain choices, effort assessment. Its license summary is replaced by a direct reading of `fbw-aircraft/README.md:114-126`. |
| `01-upstream-findings.md` | Nearly all of it: layout, glTF facts, vertex packing, the XML↔glTF join, `FBW_Push_Toggle`, the lamp formula, the corrections list | Remarks about asking the systems dev. Its `UseTemplate` histogram has a known transcription error (noted in the file); brief 002 recounts it. |
| `02-conversion-design.md` | The MSFS → X-Plane concept mapping table | The Blender-era slice plan and the systems-dev dependencies |
| `03-open-questions-and-next-steps.md` | Measurement commands A0–D (re-runnable on a new pin) and the list of unverified assumptions | The next steps and the questions for the systems dev |
| `04-xplane-target.md` | OBJ8 facts, the A330 reference patterns, local tooling facts | Its "Phase 1" framing |
| `05-converter-plan.md` | The per-stage problem list (input for `docs/60`) | The decision "Python writes OBJ8, no Blender" (reopened, not reversed: `docs/50` and `docs/60` decide) and phases 1–5 |
| `lvar_map.example.yaml` | The schema idea and one measured RPN lamp expression | Its role as a contract between lanes. `TODO(systems-dev)` now means TODO(nacelle-sim). |

## Summary at the revamp

What survives ([measured]):
1. Upstream pin: main `0a808f0`, large-files `5f07408` (2026-09-19).
2. FBW's license statement, now read directly (`fbw-aircraft/README.md:114-126`).
3. Upstream layout: 24 glTFs (each LOD a separate file), 37 cockpit behaviour XMLs, ~1,064 `UseTemplate` uses, 484 L:vars, 1 raw `<Animation>`.
4. Cockpit LOD00: 4,205 nodes, 1,040 animations, 2.87M triangles, 72 base-colour textures (229 KTX2, 2.4 GB), a split `.bin`, exported by Asobo MSFS2024 Blender I/O 6.4.4, with `MSFT_texture_dds` plus ~15 `ASOBO_*` extensions.
5. MSFS vertex packing: int8 normals / 127, float16 values in int16/uint16 fields, interleaved strides.
6. The XML↔glTF name join holds for animating buttons; ~40% of `NODE_ID`s name nothing (skip and report).
7. `FBW_Push_Toggle` semantics, the single lamp formula, and the 2-key STEP press (~1.49 mm).
8. X-Plane (A330 reference): one texture set per OBJ, one interior click object, invisible click zones, manipulators bound to commands, no scale animation; KTX2 needs a transcoder.

What is superseded:
9. Lanes and ownership (the systems dev, the unowned lanes, `lvar_map` as a contract between lanes). nacelle-sim owns everything.
10. "Python writes OBJ8, no Blender": reopened, not reversed.
11. Converter phases, the vertical slice, Blender setup: these wait until after the documentation phase.
12. Questions for the systems dev: dropped. The useful ones become design questions in `docs/20` and `docs/60`.
13. The wider FBW-family goal: now the A380X only.
