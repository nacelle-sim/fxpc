# 018d — Vihaan's port (reference): model conversion and liveries

| Field | Value |
|---|---|
| Revision | 1 (2026-11-04) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/018d-vihaan-model-liveries.md` (the only file you write) |

## Goal

`Other-A380-Conversion/` is another FBW A380X → X-Plane 12 conversion ("A380 for X-Plane 12" by
Vihaan2012-cmyk, GPLv3). FXPC uses it as a **reference only** (PROTOCOL rule 16). FXPC keeps its own
factory (`tools/fxpc/`) and will compare outputs with their release, then write its own versions of what
works better (AO bake, texture size choice), plus its own **livery converter for users' MSFS liveries**.
Claude needs their converter's method and findings, step by step, as facts with path:line. Never paste
code, never paraphrase it line by line.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Their HEAD: `98d4279f32894408f5917ca7157d05c42c35f8d3`
(2026-11-02). Use `rg --no-ignore` or explicit paths (rule 10). Line counts measured by Claude.

- Converter `Other-A380-Conversion/msfs2xp-aircraft/`: `src/main.rs`, `src/model/` (4,399 lines),
  `src/rig.rs` (2,210), `src/lights.rs` (375), `src/screens.rs` (137), `src/stations.rs`, `src/sasl.rs`
  (140), `src/behaviour/` (5,835), `src/acf.rs` (only the object list and livery parts).
- Converter tools `Other-A380-Conversion/msfs2xp-aircraft/tools/` (35,207 lines in all): `decalbake/`,
  `engine_interior/`, `objdecimate/`, `optimize/`, `paintkit/`, `paintkit3d/`, `hud_hardware/`; skip `gse/`
  and `walkaround/` (out of FXPC's scope) except to name them.
- Texture library `Other-A380-Conversion/Converter/` (`src/` 22,668 lines, `docs/` 674, `LICENSE`).
- Packaging: `Other-A380-Conversion/tools/texture_packs/`, `tools/livery_release.py`,
  `tools/package_release.py` (texture and livery parts), `tools/hold_anim_keys.py`.
- FXPC's factory for comparison: `tools/fxpc/` (module docstrings), `CLAUDE.md` section "Factory".

## Exclusions

- PROTOCOL rule 16: closed paths never opened; `fbw/`, `html_ui/`, `xp-ui/` not used.
- Never open binary assets (rule 9).
- No web fetches.

## Questions

1. **Pipeline.** Input (which built MSFS package paths and files), each step in order, and outputs (object
   files per texture set, LODs kept or dropped, naming), each cited.
2. **Textures.** Formats in and out, BC7 re-encoding, how the 1K/2K/4K/8K sets are made, DDS row order,
   normal-map handling (green channel, signed BC5), how MSFS COMP (occlusion/roughness/metal) becomes
   X-Plane NML/MAT channels (exact channel mapping), emissive/night textures, decals and glass.
3. **AO bake.** What is baked (cockpit, cabin, exterior), with what tool and inputs, how text and labels
   are masked (their "grey labels" finding), and the outputs, cited.
4. **Animations and clicks.** How MSFS animations become OBJ8 keyframes (rest pose, gear, quaternions), what
   the generated SASL module does (datarefs created, how behaviour XML or RPN is evaluated), and how click
   spots and manipulators are built.
5. **Lights.** Exterior light objects and parameters, interior and panel lighting, night textures, cited.
6. **Liveries.** How an MSFS livery package is converted: files read (`texture.cfg` fallbacks,
   `aircraft.cfg`, texture folders), outputs, the 2K/4K variants, and what `paintkit/` and `paintkit3d/`
   produce.
7. **Findings and numbers.** Model problems they found and fixed (cockpit labels, two-sided cowls, far
   meshes, gear fold, decimation), object and triangle counts, texture memory, each cited. Where FXPC's
   factory does the same step differently, add a row saying how (from `tools/fxpc/` docstrings or
   CLAUDE.md, cited).

## Output schema

Markdown: `## 1. Pipeline`, `## 2. Textures` (table: step, theirs, FXPC's, citations),
`## 3. AO bake`, `## 4. Animations and clicks`, `## 5. Lights`, `## 6. Liveries`,
`## 7. Findings and numbers`, `## Extra findings`, `## Commands used`, `## Could not do / open issues`.
First line: brief 018d, revision 1, the model, the date, their HEAD SHA.

## Acceptance criteria

- Claude opens at least 5 citations, including the COMP→MAT mapping, one AO row and one livery row.
- Every input above is cited at least once, or listed under "Could not do" with a reason.
- No code pasted or paraphrased line by line; no closed path opened (rule 16).

Every factual claim must cite path:line or a URL; mark anything else [inferred].
