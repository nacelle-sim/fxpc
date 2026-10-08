# Review 003a — msfs2blend

## Revision 1 (run 2026-10-07 ~22:20, gemini-3.1-pro-high)

**Verdict: accepted.**

| Claim | Check by Claude | Result |
|---|---|---|
| `bl_info` name, version (0,4), Blender (3,0,0), Import-Export (`io_msfs_gltf.py:32-41`) | `sed` | ✓ |
| `texconv_file` preference (`:768`) | `sed -n 768p` | ✓ |
| Single external `.bin` from `buffers[0]['uri']`, asserting exactly one buffer (`:281-285`) | `sed` | ✓ cannot open FBW's split `.part01/.part02` without a pre-joined copy |
| Float16 UV decoding (`STRUCT_VEC2 = struct.Struct('ee')`, `:57`) | `rg` | ✓ matches FBW's packing for UVs |
| NORMAL / TANGENT / COLOR_0 not read | `rg NORMAL\|COLOR_0\|TANGENT` finds only texture-list names | ✓ |
| `ShaderNodeSeparateRGB` (`:353`), changed in Blender 4.x | `sed -n 353p`; API change [inferred] | ✓ line; API claim stays [inferred] |
| No KTX2 support | `rg -c -i ktx` = 0 | ✓ |

The "unfit" verdict is supported: no KTX2, no split buffer, no normals or colours, no animations,
and unmaintained since 2022. It is still worth reading as documentation of MSFS's float16 UV
packing (`:57`, `:106-119`).
