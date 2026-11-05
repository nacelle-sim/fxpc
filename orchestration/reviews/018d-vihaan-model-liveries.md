# Review 018d: Vihaan's port, model conversion and liveries

Reviewer: Claude, 2026-11-04. Run: agy 1.4.12, gemini-3.8-flash-high, conversation
`c50ace92-16fa-4fc4-987d-dfca0626a462`, 741 s, 442,054 tokens, `denied_actions` empty, stderr clean. Safety
check: nothing changed in `fbw-aircraft/`, `helpful-repos/` or `Other-A380-Conversion/`.

**Verdict: accepted.** Seven of seven checks are right, with line ranges that hold the claim. No closed path was
opened. Formulas are given as their constants and expressions, which is the level a reference needs (rule 16).
FXPC still writes its own code: each item below becomes a factory change only after a sim check and the gate.

| # | Claim | Citation | Result |
|---|---|---|---|
| 1 | MAT gloss = (1 − roughness/255)^2.2 × 255; metalness scaled by gloss | `Converter/src/texture/mod.rs:806-828` | ✓ |
| 2 | Normal maps: green inverted (DirectX → X-Plane), B = 0 | `Converter/src/texture/mod.rs:942-963` | ✓ (the inversion is at `:959`) |
| 3 | AO bake: LOCAL 1.0, GLOBAL 0.40, FLOOR 0.22, blur 3 % of the texture; skips decals, emissives, screens, glass | `msfs2xp-aircraft/tools/optimize/bake_fbw_ao.py:24-28, 41-48` | ✓ |
| 4 | Liveries: textures missing from a livery are left out, so X-Plane falls back to the base; an albedo without its COMP is written plain | `msfs2xp-aircraft/src/main.rs:3945-3968` | ✓ |
| 5 | FBW's `empty_weight_cg_position` gives a CG with 16 % on the nose; Airbus AC 07-03-00 WV003 gives 7.77 % | `msfs2xp-aircraft/src/main.rs:61-82` | ✓ |
| 6 | FXPC's own MAT: R = COMP.B × metallicFactor, G = 255 − COMP.G × roughnessFactor | `tools/fxpc/textures.py:8-9` | ✓ |
| 7 | Direct AO multiply is off (`BAKE_OCCLUSION = false`) | `msfs2xp-aircraft/src/main.rs:305-334` | ✓ (`:333`) |

Taken into `docs/70` §5 as items to test, not as code.
