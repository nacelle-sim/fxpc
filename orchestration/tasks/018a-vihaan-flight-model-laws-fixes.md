# 018a — Vihaan's port (reference): flight model and .acf, FBW's C++ control laws, fixes to FBW's Rust

| Field | Value |
|---|---|
| Revision | 1 (2026-11-04) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/018a-vihaan-flight-model-laws-fixes.md` (the only file you write) |

## Goal

`Other-A380-Conversion/` is another FBW A380X → X-Plane 12 conversion ("A380 for X-Plane 12" by
Vihaan2012-cmyk, GPLv3). FXPC uses it as a **reference only** (PROTOCOL rule 16): Claude will write FXPC's
own flight model builder, its own hosting of FBW's C++ control laws and its own fixes, and needs a map of
what that project found and did. Report **what each part does, its inputs, outputs, values and findings**,
each with path:line. Never paste code, never paraphrase it line by line.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Their HEAD: `98d4279f32894408f5917ca7157d05c42c35f8d3`
(2026-11-02). Our FBW upstream: `fbw-aircraft/` at `0a808f087932b8c46a022b9d98d35f04151a12a4`. The folder is
gitignored: use `rg --no-ignore` or explicit paths (rule 10). Line counts measured by Claude (`wc -l`).

- **Flight model and .acf:** `Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs` (2,632 lines),
  `Other-A380-Conversion/tools/acf_patch.py` (85), `Other-A380-Conversion/tools/test_acf_patch.py`,
  `Other-A380-Conversion/docs/flight-model.md`,
  `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-flight-model.md`,
  `Other-A380-Conversion/docs/physics/flight-controls.md`,
  `Other-A380-Conversion/docs/physics/landing-gear-brakes.md`,
  `Other-A380-Conversion/tools/package_release.py` (only the .acf and airfoil steps).
- **FBW's C++ control laws:** `Other-A380-Conversion/src/fbw_cpp/` (1,559 lines: `shim.cpp`, `shim.h`,
  `prim_shim.cpp`, `prim_shim.h`, `gen_types.py`, `fbw_types_layout.h`, `stubs/`),
  `Other-A380-Conversion/build.rs` (269), `Other-A380-Conversion/Cargo.toml`. The FBW sources they compile
  are in our upstream under `fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/` (read their paths there, never in
  their `fbw/`).
- **Fixes to FBW's Rust systems:** the 40 files in `Other-A380-Conversion/patches/fbw-rust/`, and
  `Other-A380-Conversion/docs/fbw-differences.md`.

## Exclusions

- PROTOCOL rule 16: the closed paths are never opened; `fbw/`, `html_ui/`, `xp-ui/` are not used.
- Their own engine model, FADEC and "hyperrealism" (wear, damage, failures, MEL, persistence) are out of
  FXPC's scope: name them where they touch a question, do not survey them.
- No web fetches.

## Questions

1. **.acf builder.** A table of every Plane Maker property their converter or `acf_patch.py` sets: property
   name, value or rule, the FBW source key (`flight_model.cfg`, `engines.cfg`, … with the FBW path in
   `fbw-aircraft/` if they name one) and the citation. Then: what is taken from the user's own A330 (which
   files, which parts kept), how airfoils are handled, and what is built at install time versus in the
   converter.
2. **Calibration.** Every calibration they describe (what was tuned, against what reference, the numbers
   before and after, how they measured), and every open gap they list.
3. **FBW C++ hosting.** Which FBW C++ files and directories they compile (paths as in our upstream), how the
   build is driven (`build.rs`, compiler, flags), the interface between their Rust and FBW's C++ (struct
   and field names as declared, update rate, threading), which MSFS functions they stub (symbol names), and
   anything Windows-only.
4. **The 40 Rust patches.** One row per patch: file name, FBW file(s) it touches (from its `---`/`+++`
   lines), lines added and removed (count `^+`/`^-` lines with `rg -c`), and its category as the patch or
   their docs describe it: **bug fix** (FBW behaviour wrong or crashing outside MSFS), **added model**, or
   **tuning**. For bug fixes, one line on the symptom, cited. Headers or descriptions at most 3 lines; never
   paste hunks.
5. **FBW differences.** Each behaviour difference from FBW that `docs/fbw-differences.md` records, with its
   citation and whether it is a fix to FBW or their own addition.
6. **X-Plane findings** that would apply to any FBW-faithful A380 in X-Plane (ground handling, gear, brakes,
   reversers, flight model quirks), each with its citation.

## Output schema

Markdown, in this order: `## 1. .acf builder` (table: property, value/rule, FBW source, citation),
`## 2. Calibration`, `## 3. FBW C++ hosting` (tables: compiled files; interface fields; stubs),
`## 4. Rust patches` (table: patch, FBW files, +/−, category, symptom, citation), `## 5. FBW differences`,
`## 6. X-Plane findings`, `## Extra findings`, `## Commands used`, `## Could not do / open issues`.
First line under the title: brief 018a, revision 1, the model, the date, their HEAD SHA and our upstream SHA.

## Acceptance criteria

- Claude opens at least 5 citations, including two `.acf` rows, one C++ interface row and two patch rows.
- Every input above is cited at least once, or listed under "Could not do" with a reason.
- No code pasted or paraphrased line by line; no closed path opened (rule 16).

Every factual claim must cite path:line or a URL; mark anything else [inferred].
