# 50 — Tooling survey

Status: **draft 1, 2026-10-07.** Built from accepted briefs 003a, 003b, 003c and 004
(`orchestration/reports/`), plus measured facts in `docs/archive/`. Tools not yet surveyed are listed
in section 4.

Tags: **[measured]**, **[sourced]**, **[inferred]**, **[unverified]**.

## 1. What the tools have to handle

These facts about FBW's files decide whether a tool fits (`docs/archive/01-upstream-findings.md`):

- glTF 2.0 exported by Asobo MSFS2024 Blender I/O 6.4.4 on Blender 4.5.10. `extensionsRequired:
  ["MSFT_texture_dds"]` plus about 15 `ASOBO_*` extensions (`:208-214`).
- The cockpit LOD00 buffer is split on disk into `.bin.part01` + `.part02`, and the glTF names a
  `.bin` that does not exist (`:201-207`).
- Off-spec vertex packing: int8 normals/tangents, float16 UVs and colours inside integer accessors,
  interleaved strides of 36/44/48 bytes (`:216-234`).
- 1,040 named animations, with keyframes in the glTF (`:189-197`).
- Textures: 410 KTX2 files, 5.0 GB (report 001 §D).

## 2. Tools surveyed

| Tool | What it is | Version / state | License | Maintained? | Fits FBW's files? | Evidence |
|---|---|---|---|---|---|---|
| **msfs2blend** | Blender importer for FS2020 glTF, built for painting liveries | 0.4 (`io_msfs_gltf.py:34`), Blender ≥ 3.0 | Apache-2.0 | **No**: last commit 2022-07-10, 21 open issues | **No.** Handles one external `.bin` only (`:281-285`); never reads NORMAL, TANGENT or COLOR_0; no KTX2; no animations; needs Windows `texconv.exe` and an MSFS install. Its float16 UV decoding (`:57`) matches FBW's packing, so it is useful as documentation only. | report 003a |
| **XPlane2Blender** | Blender add-on that **exports** OBJ8 | Clone HEAD `ee03ed6a` = 4.5.0 development (`__init__.py:25`, `bl_info` minimum Blender 2.80). Latest GitHub release: **v4.4.0-rc-1**, 2025-07-01, marked "Latest" | GPLv3 (tool only; its output is not GPL [inferred]) | Yes: 16 commits since 2024-10 | **Yes, for export.** Supports dataref animations, 20+ manipulator types, `ATTR_light_level`, `ATTR_cockpit_device`, `ATTR_draw_disable`, LODs, X-Plane 12 PBR (`NORMAL_METALNESS`, written at `xplane_header.py:103-104,136`), lights, wheel manipulators. **Fully scriptable:** properties live on `bpy.types.{Collection,Scene,Object,Bone,Material}.xplane` (`xplane_props.py:2646-2671`) and export is `bpy.ops.export.xplane_obj` (`xplane_export.py:38`); `tests.py` runs Blender headless (`tests.py:198,211`: `-b`, `--python`). No importer in this clone. | report 003c |
| **msfs-avionics-mirror** | Microsoft's avionics framework source (msfs-sdk) | `framework-v2.4.3` | MIT + MSFS-only clause (`LICENSE:1-6`); its package.json files say MIT / Modified MIT | Yes (tracks MSFS updates) | **Not a tool for us.** EXCLUDED by `docs/10` (row 12); reference for the license only, clean room | report 003b |
| **X-Plane plugin SDK 4.3.0** | C headers for XPLM plugins | 4.3.0 (2026-02-21), needs X-Plane 12.4.0+ | BSD-style (`xplane-sdk/license.txt`) | Yes | **Yes**: the systems bridge, avionics devices, datarefs and commands. See `docs/40`. | report 004 |
| **X-Plane 12.4.4 beta SDK (440)** | Panel Graphics API, CEF, Dear ImGui hooks, XLua 2.0 | beta only (12.4.4-b4 installed); C headers not public yet; usage examples ship in `Resources/test_plugins/` | per X-Plane / SDK | Yes | **Likely yes** for rebuilt cockpit displays (Panel Graphics) and the EFB (CEF) [inferred]. See `docs/40` and brief 006. | report 004; brief 006 |
| **Plane Maker** | Laminar's `.acf` editor | ships with X-Plane 12.4.4-b4 (binary dated 2026-10-06) | X-Plane EULA | Yes | Needed for the `.acf` (flight model, object attachment). The `.acf` is text; attached objects appear as `P _obja/<n>/_v10_att_file_stl` (`docs/archive/04-xplane-target.md:51-55`). | archive 04 |

## 3. The community Blender → X-Plane steps, checked

Source: report 003c §6, corrected in review.

| # | Step as collected | Verdict | What is actually right |
|---|---|---|---|
| 1 | Download the XPlane2Blender release, install the .zip via Preferences (don't unzip), enable, restart | **Correct** | As in `XPlane2Blender/README.md:21-25`. Blender 4.2+ moved the button to "Install from Disk" in the Add-ons menu [inferred, unverified]. Pick the release matching your Blender version (latest: v4.4.0-rc-1). |
| 2 | Apply all scale and rotation (Ctrl+A) | **Partly correct** | Fine for static meshes, whose transforms are baked anyway (`xplane_bone.py:447-475`). **Don't** apply rotation on animated parts: their local axes are the animation pivots. OBJ8 cannot animate scale, so scale is baked (`:432-435`). |
| 3 | UVs and materials; normal and metalness in the X-Plane material panels | **Correct** | Settings live in XPlane2Blender's layer/material properties; `NORMAL_METALNESS` is written at `xplane_header.py:103-104,136`; that it needs X-Plane 12 output is [unverified]. |
| 4 | Group into a collection or parent to an empty | **Correct** | Both collections and objects can be export roots (`xplane_props.py:1945,2180`). |
| 5 | Mark the collection/object as exportable and name the .obj | **Correct** | `is_exportable_collection` / `isExportableRoot` and `layer.name` (`xplane_props.py:1262,1945,2180`). |
| 6 | Export as OBJ8 | **Correct** | `bpy.ops.export.xplane_obj`. |
| 7 | "Attach the .obj via Plane Maker (under misc objects)" | **Mostly correct** | "Miscellaneous objects" are OBJs stored in the aircraft's `objects/` folder and attached in Plane Maker (`Instructions/Plane Maker Manual.html:3313`); they are stored as `_obja` entries in the `.acf` (560 keys in the A330, report 008). The **cockpit** object is either `<ACF name>_cockpit.obj` or a misc object flagged as the cockpit (`:2452`). Clicks only work in that one interior cockpit object (`docs/archive/04-xplane-target.md:66-75`). |
| 8 | "XPlane2Blender: X-Plane → Blender" | **Wrong** | It exports Blender → X-Plane. It has no importer in this clone; an experimental importer appeared in a 4.2.0 alpha (`README.md:7`). |

## 4. Not yet surveyed (candidate briefs)

| Tool | Why it matters | Next step |
|---|---|---|
| Asobo MSFS Blender I/O (the exporter FBW used, 6.4.4) | Its importer, if any, is the most likely way into Blender; its code documents the vertex packing | nacelle-sim clones it into `helpful-repos/`; brief 007 |
| Blender's built-in glTF importer | Must cope with a *required* `MSFT_texture_dds` extension and the split `.bin` | Hands-on test (section 5) |
| KTX2 tools | **Done, see §6** | — |
| X-Plane MCP servers (`xplane-ai-mcp`, X-Plane Control) | Live dataref and command checks while validating | Brief 008 |
| X-Plane Web API | Validation without a plugin (datarefs/commands since 12.1.1, flight start/update since 12.4.0) | Covered in report 004 |

## 6. Texture tooling: installed and tested (2026-10-07, approved by nacelle-sim)

| Tool | Version | Where | License | Evidence |
|---|---|---|---|---|
| KTX-Software (`ktx`, `toktx`, …) | v4.4.2 (latest stable, 2025-10-04) | `toolchain/ktx-4.4.2/` (run with `LD_LIBRARY_PATH=toolchain/ktx-4.4.2/lib`) | Apache-2.0 for its own files; bundled third-party parts under other open-source licenses (`toolchain/ktx-4.4.2/share/doc/KTX-Software/html/license.html`). A build tool only, never shipped | SHA-1 `c6b08c81…` matched the release's `.sha1` |
| texture2ddecoder | 1.0.6 | `toolchain/pyenv/` (Python venv, with numpy and Pillow) | MIT (`pip show`) | — |

Test on one cockpit texture set, `A380X_COCKPIT_AFT_MISC01_{ALBD,COMP,NORM}` [measured, `ktx info`]:

| Map | Format | Size | MSFS sidecar flags |
|---|---|---|---|
| ALBD | `BC3_UNORM` (DXT5), 13 mips | 4096² | compression, mipmap, `HasTransp` |
| COMP | `BC7_UNORM`, 12 mips | 2048² | `FL_BITMAP_METAL_ROUGH_AO_DATA`, no gamma |
| NORM | `BC5_SNORM`, 12 mips | 2048² | `FL_BITMAP_TANGENT_DXT5N`, no gamma |

- `ktx extract` cannot write PNG from BC blocks; `ktx extract --raw` extracts the blocks, and
  texture2ddecoder decodes them. All three decode to correct-looking images (`out/tests/textures/`,
  gitignored).
- **BC5 is signed.** A plain BC5 decode gives garbage normals. XOR-ing each block's endpoint bytes with
  `0x80` (an order-preserving signed → unsigned mapping) before decoding gives a flat-normal mean of
  (130, 135, 251). The factory must do this.
- COMP's channel order is consistent with occlusion / roughness / metallic in R / G / B [inferred from
  the image statistics; to confirm against MSFS documentation].
- Untested idea: X-Plane loads DDS, and DDS can hold the same BC blocks, so some maps might be
  rewrapped without re-encoding [inferred]. Whether X-Plane accepts BC5/BC7 DDS is [unverified].

## 5. What this means for the factory (input to docs/60)

Two routes from glTF to OBJ8 stay open:

- **A. Direct:** Python reads the glTF and writes OBJ8 text. Plain Python already decoded FBW's
  cockpit glTF, including the split buffer and the vertex packing (`docs/archive/01`, "Vertex data
  packing"). No GUI, deterministic, easy to re-run on a new upstream pin.
- **B. Through Blender:** import into Blender, then set XPlane2Blender properties from `bpy` and export.
  Scriptability is now confirmed (report 003c), which removes the biggest risk the old docs named.
  This still depends on an importer that can read FBW's files, which is untested.

**The choice is made in docs/60**, after two cheap hands-on tests (nacelle-sim, later):
1. Import `A380_COCKPIT_LOD00.gltf` (with a joined `.bin` copy outside the clone) into Blender 4.5 LTS
   with the stock importer, then with Asobo's add-on. Record what loads.
2. Hand-build one button in Blender with XPlane2Blender, export it, and compare the OBJ8 text with a
   Laminar A330 object.

XPlane2Blender is worth keeping either way, as an **oracle**: export a known-good button and diff it
against the factory's output.
