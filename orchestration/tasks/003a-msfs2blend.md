# 003a — Helpful repo: msfs2blend

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 5–10 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/003a-msfs2blend.md` |

## Goal

Establish what msfs2blend is, whether it is maintained, and whether it could import FBW's **source**
A380X glTF files. Facts with citations. A fit verdict is allowed but must be marked [inferred].

## Inputs

- `helpful-repos/msfs2blend/`: the whole repo (`io_msfs_gltf.py`, `README.md`, `LICENSE`).
- Git facts recorded by Claude on 2026-10-07 (agy runs no git; cite these as "brief 003a"):
  - HEAD `296246a5158766a2f85277c43d87dde35400a36e` (2022-07-10, "Update README.md"); `git describe`
    gives `v0.4-1-g296246a`;
  - 67 commits, first 2020-09-02, last 2022-07-10, none since 2024-10-07 (full clone, not shallow);
  - tags: v0.1.1 (2020-09-03), v0.2 (2020-09-15), v0.3 (2021-08-03), v0.4(exp) and v0.4 (both
    2022-07-10).
- For comparison only: `docs/archive/01-upstream-findings.md`, sections "Cockpit glTF" and
  "Vertex data packing". These are measured facts about FBW's files. (If that path does not exist,
  try `docs/01-upstream-findings.md`.)
- Web, if reachable: https://github.com/bestdani/msfs2blend (releases, issues).

## Exclusions

- Do not open FBW's glTF or `.bin` files; use the measured facts in the archive doc.
- Do not install or run anything (no Blender).

## Questions

1. **Identity:** `bl_info` (name, version, minimum Blender, category), with path:line; whether the
   `bl_info` version matches the latest tag (git facts above); the license (first lines of `LICENSE`).
2. **Maintenance:** from the git facts above, plus open and closed issues and the latest GitHub
   release (web, if reachable, done last per rule 13).
3. **Expected inputs:** what the add-on preferences and import flow require (texconv.exe, MSFS install
   path, `texture.cfg`, …), with path:line in the code and the README.
4. **glTF handling.** For each item give path:line, or "not handled":
   1. `extensionsRequired` / `MSFT_texture_dds`, and any other `MSFT_*` or `ASOBO_*` extensions;
   2. buffers: how an external `.bin` is resolved (FBW's cockpit LOD00 references a `.bin` that is
      split on disk into `.bin.part01` + `.bin.part02`);
   3. vertex decoding, compared with FBW's measured packing: NORMAL as VEC4 int8 → xyz/127; TANGENT
      as VEC4 int8; TEXCOORD_0/1 as int16 holding float16 bits; COLOR_0 as uint16 holding float16;
      interleaved strides of 36/44/48 bytes;
   4. node hierarchy and transforms; skins and bones;
   5. animations (README line 43 says it imports meshes and UVs only: confirm in the code);
   6. materials and textures: how DDS or KTX2 files are handled (FBW's textures are KTX2, per the
      archive doc).
5. **Blender compatibility:** Blender APIs it uses that changed in Blender 4.x (for example the
   mesh normals API), only where the code shows it. Mark these [inferred].

## Output schema

~~~markdown
# 003a — msfs2blend

Brief: 003a rev 1 · Model: … · Date: … · Repo HEAD: <sha>

## 1. Identity
| Field | Value | Citation |
|---|---|---|

## 2. Maintenance
| Field | Value | Citation |
|---|---|---|

## 3. Expected inputs
| Input | Required? | Citation |
|---|---|---|

## 4. glTF handling
| Feature | What FBW's source glTF needs (archive doc path:line) | What msfs2blend does (path:line) | Match? |
|---|---|---|---|

## 5. Blender compatibility

## Fit verdict [inferred]

## Suggested hands-on test (for nacelle-sim, later)

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Every row in section 4 cites both sides.
- The verdict is marked [inferred] and rests only on cited rows.
- Nothing was installed, run or modified.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
