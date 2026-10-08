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

## Fit verdict [inferred]

## Suggested hands-on test (for Yosh, later)

## Commands used

## Could not do / open issues
