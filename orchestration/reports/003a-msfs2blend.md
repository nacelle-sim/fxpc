# 003a — msfs2blend

Brief: 003a rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · Repo HEAD: 296246a5158766a2f85277c43d87dde35400a36e

## 1. Identity
| Field | Value | Citation |
|---|---|---|
| Name | MSFS glTF importer | helpful-repos/msfs2blend/io_msfs_gltf.py:32 |
| Version | (0, 4) | helpful-repos/msfs2blend/io_msfs_gltf.py:34 |
| Minimum Blender | (3, 0, 0) | helpful-repos/msfs2blend/io_msfs_gltf.py:35 |
| Category | Import-Export | helpful-repos/msfs2blend/io_msfs_gltf.py:41 |
| Version tag match | Yes (v0.4 matches 0.4) | brief 003a |
| License | Apache License 2.0 | helpful-repos/msfs2blend/LICENSE:1-2 |

## 2. Maintenance
| Field | Value | Citation |
|---|---|---|
| Last commit date | 2022-07-10 | brief 003a |
| Commits | 67 | brief 003a |
| Commits since 2024-10-07 | 0 | brief 003a |
| Open issues | 21 | https://github.com/bestdani/msfs2blend/issues |
| Closed issues | 8 | https://github.com/bestdani/msfs2blend/issues?q=is%3Aissue+is%3Aclosed |
| Latest release | v0.4 | https://github.com/bestdani/msfs2blend/releases |

## 3. Expected inputs
| Input | Required? | Citation |
|---|---|---|
| texconv.exe | Yes | helpful-repos/msfs2blend/README.md:12, helpful-repos/msfs2blend/io_msfs_gltf.py:768 |
| MSFS installation directory (`fs_base_dir`) | Yes | helpful-repos/msfs2blend/README.md:13, helpful-repos/msfs2blend/io_msfs_gltf.py:775 |
| texture.cfg | No (fallback search only) | helpful-repos/msfs2blend/io_msfs_gltf.py:516 |

## 4. glTF handling
| Feature | What FBW's source glTF needs (archive doc path:line) | What msfs2blend does (path:line) | Match? |
|---|---|---|---|
| Extensions | `extensionsRequired: ["MSFT_texture_dds"]`, ~15 `ASOBO_*` extensions (docs/archive/01-upstream-findings.md:210-212) | Handles `MSFT_texture_dds` (io_msfs_gltf.py:313) and `ASOBO_primitive` (io_msfs_gltf.py:155). ignores `extensionsRequired` | Partial |
| Buffers | `.bin` split into `.part01` and `.part02` (docs/archive/01-upstream-findings.md:201-207) | Reads single `.bin` directly from `buffers[0]['uri']` (io_msfs_gltf.py:281-285) | No |
| Vertex decoding | NORMAL/TANGENT VEC4 int8, TEXCOORD int16/float16, COLOR_0 uint16/float16, interleaved (docs/archive/01-upstream-findings.md:223-233) | Interleaved strides and TEXCOORD float16 match (io_msfs_gltf.py:57, 106-119). NORMAL, TANGENT, COLOR_0 ignored | Partial |
| Nodes & bones | 4,205 nodes, bones driven by animations (docs/archive/01-upstream-findings.md:189, 195) | Translates/rotates/scales nodes and keeps hierarchy (io_msfs_gltf.py:245-265, 412-416). Skins/bones not handled | Partial |
| Animations | 1,040 named animations in glTF (docs/archive/01-upstream-findings.md:189-195) | Not handled (README:43) | No |
| Textures | KTX2 files (brief 003a) | Reads `MSFT_texture_dds` only, converts DDS to PNG (io_msfs_gltf.py:313, 429-430). KTX2 not handled | No |

## 5. Blender compatibility
Uses `ShaderNodeSeparateRGB` (helpful-repos/msfs2blend/io_msfs_gltf.py:353) which was changed/removed in Blender 4.0 [inferred].
Does not use the mesh normals API (normals are not read) [inferred].

## Fit verdict [inferred]
Unfit. The addon ignores critical vertex data (normals, tangents, colors), lacks support for `.bin` splitting and KTX2 textures, and ignores nodes/bones/animations required by FBW's glTF files.

## Suggested hands-on test (for nacelle-sim, later)
None recommended since the addon fundamentally cannot parse the provided data correctly.

## Commands used
```bash
rg -n -A 10 "bl_info" helpful-repos/msfs2blend/
head -n 5 helpful-repos/msfs2blend/LICENSE
rg -n "AddonPreferences" helpful-repos/msfs2blend/
sed -n '765,790p' helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n -i "texconv|fs_base|install|preferences" helpful-repos/msfs2blend/README.md
rg -n "texture\.cfg" helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '510,530p' helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "require|Require|must" helpful-repos/msfs2blend/README.md
rg -n "MSFT_|ASOBO_|extension" helpful-repos/msfs2blend/io_msfs_gltf.py
ls -l docs/archive/01-upstream-findings.md
rg -n -A 20 "Cockpit glTF|Vertex data packing" docs/archive/01-upstream-findings.md
rg -n "MSFT|ASOBO|extension" docs/archive/01-upstream-findings.md
rg -n "buffer|bin" helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "STRUCT_" helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '89,120p' helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "nodes|skins|bones|transforms" helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '237,250p' helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '251,270p' helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "skin|bone" helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n -i "animation" helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "DDS|dds|KTX2|ktx2" helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "normal" helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '161,180p' helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '181,200p' helpful-repos/msfs2blend/io_msfs_gltf.py
rg -n "bmesh" helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '334,354p' helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '355,365p' helpful-repos/msfs2blend/io_msfs_gltf.py
sed -n '376,381p' helpful-repos/msfs2blend/io_msfs_gltf.py
grep -i "v0\." /home/.../content.md | head -n 10
rg -o '"total[^}]*"' /home/.../content.md | head -n 20
rg -o ".{0,20}\"totalCount\".{0,30}" /home/.../content.md
```
*(Note: Some commands truncated for brevity due to web fetch content inspection iterations)*

## Could not do / open issues
- The markdown conversion of the GitHub issues page did not contain the raw issue counts easily accessible via simple text parsing, so JSON values within the HTML had to be inspected via `totalCount` parsing instead.
