# 018b — Vihaan's port (reference): the native FMS and MFD

| Field | Value |
|---|---|
| Revision | 1 (2026-11-04) |
| Suggested model | **gemini-3.8-flash-high** (Gemini 3). Never `gemini-4-argon-*` (nacelle-sim, 2026-10-20) |
| Rough runtime | 15–25 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/018b-vihaan-fms-mfd.md` (the only file you write) |

## Goal

`Other-A380-Conversion/` is another FBW A380X → X-Plane 12 conversion ("A380 for X-Plane 12" by
Vihaan2012-cmyk, GPLv3). FXPC uses it as a **reference only** (PROTOCOL rule 16). FXPC will build its own
FMS (porting FBW's PORTABLE files from our upstream, rebuilding the rest from the FCOM) and its own native
MFD. Claude needs a **map**: which FBW files their FMS rests on, where its data comes from in X-Plane, how
it talks to the rest of the aircraft, and how they tested it. Report facts with path:line; never paste
code, never paraphrase it line by line.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Their HEAD: `98d4279f32894408f5917ca7157d05c42c35f8d3`
(2026-11-02). Our FBW upstream: `fbw-aircraft/` at `0a808f087932b8c46a022b9d98d35f04151a12a4`. Use
`rg --no-ignore` or explicit paths (rule 10). Line counts measured by Claude (`wc -l`, `.rs/.md/.toml`).

| Path under `Other-A380-Conversion/` | Lines |
|---|---|
| `crates/fms/` | 7,482 |
| `crates/fms_lnav/` | 4,667 |
| `crates/fms_vnav/` | 9,080 |
| `crates/fms_perf/` | 3,384 |
| `crates/fms_data/` | 1,726 |
| `crates/fms_host/` | 6,995 |
| `crates/mfd_host/`, `crates/mfd_native/`, `crates/mfd_tree/` | 3,333 / 454 / 158 |
| `crates/mfd_pages_a/` … `crates/mfd_pages_d/` | 1,575 / 3,297 / 4,446 / 1,747 |
| `tools/fms_oracle/` | 59 |

Docs: `docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md`,
`docs/superpowers/plans/2026-10-21-native-fms-mfd.md`, `…/plans/2026-10-22-native-fms-lnav.md`,
`…/2026-10-22-native-fms-vnav.md`, `…/2026-10-22-native-fms-perf.md`, `…/2026-10-22-native-fms-phase2.md`,
`…/2026-10-22-fms-data.md`, `…/2026-10-22-mfd-native-assembly.md`, `…/2026-10-22-mfd-pages-a.md` to `-d.md`,
`docs/analysis/2026-10-20-fms-and-flying-audit.md`.

## Exclusions

- PROTOCOL rule 16: closed paths never opened; `fbw/`, `html_ui/`, `xp-ui/` not used. When a crate cites an
  FBW file, record the path as cited; do not open their `fbw/` copy.
- No web fetches.

## Questions

1. **Crate inventory.** One row per crate above: purpose in one line (from its own docs or module
   comments), lines, test count (`rg -c '#\[test\]'`), its dependencies (`Cargo.toml`), and whether it draws
   anything or only computes.
2. **FBW sources cited.** Every FBW TypeScript or C++ path cited in these crates and docs (`rg -o` for
   `\.tsx?` and `\.cpp` paths), one row each: the path as cited, the citing file:line, and whether a file
   with that name exists in `fbw-aircraft/` (give its full upstream path, or "not found"). Claude maps each
   one to FXPC's licence class.
3. **Nav data.** Where their FMS reads navigation data in X-Plane (X-Plane's own files such as
   `Resources/default data/` or `Custom Data/`, CIFP, Navigraph, their own format…), with file names,
   formats and citations.
4. **Interfaces.** The variables, datarefs or messages the FMS publishes for guidance (lateral, vertical,
   speeds) and reads from the systems, autopilot and MCDU/MFD (names exactly as written, with citations).
   Which ones are FBW L:var names.
5. **Testing.** What `tools/fms_oracle/` and the crates' tests compare against (FBW's TypeScript run
   somewhere? recordings from MSFS? hand values?), where the golden data lives, and test counts.
6. **FCOM use.** Every place their FMS/MFD docs cite an FCOM section or page, with what it is used for.
7. **State and gaps.** What their docs list as done, partial or missing for the FMS and MFD, cited.

## Output schema

Markdown: `## 1. Crates` (table), `## 2. FBW sources cited` (table: cited path, citing file:line, upstream
path or "not found"), `## 3. Nav data`, `## 4. Interfaces` (table: name, direction, meaning, citation),
`## 5. Testing`, `## 6. FCOM use`, `## 7. State and gaps`, `## Extra findings`, `## Commands used`,
`## Could not do / open issues`. First line: brief 018b, revision 1, the model, the date, both SHAs.

## Acceptance criteria

- Claude opens at least 5 citations, including two rows of table 2 and one interface row.
- Every crate above appears in table 1.
- No code pasted or paraphrased line by line; no closed path opened (rule 16).

Every factual claim must cite path:line or a URL; mark anything else [inferred].
