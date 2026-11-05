# 018d — Vihaan's port (reference): model conversion and liveries

Brief 018d, revision 1 | Model: gemini-3.8-flash-high | Date: 2026-11-04 | Their HEAD: 98d4279f32894408f5917ca7157d05c42c35f8d3

## 1. Pipeline

Vihaan's model conversion pipeline (`msfs2xp-aircraft`) transforms an MSFS aircraft package into a loadable X-Plane 12 aircraft.

### Inputs
- **MSFS package root**: Directory containing `manifest.json` and `SimObjects/` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:50-51`).
- **SimObject aircraft directory**: Found via `SimObjects/AirPlanes/<aircraft>` containing `model/` GLTF/BIN files, `sound/sound.xml`, `systems.cfg`, `panel/panel.cfg`, and startup state `apron.flt` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2818, 2859-2874`).
- **Model behavior XML**: Interior behavior definitions (`model.cfg` interior XML or `A380_Cockpit_Behavior.xml`) and Asobo definitions (`fs-base-aircraft-common\ModelBehaviorDefs`) (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:205-212, 2877-2878`).
- **Flight model stations**: Ingested from `flight_model.cfg` `station_load.N` and reduced to X-Plane's 9 station limits (`Other-A380-Conversion/msfs2xp-aircraft/src/stations.rs:1-11, 49-50`).
- **Plane Maker template**: Base `.acf` template (e.g. Laminar default A330.acf) with accompanying `airfoils/` folder (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:167-171, 4060-4099`).
- **SASL 3 plugin**: User-supplied SASL 3 archive or directory copied into `plugins/sasl/` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:197-200, 3830`, `Other-A380-Conversion/msfs2xp-aircraft/src/sasl.rs:16-28`).
- **Screens assets**: Fonts and images from `html_ui/Fonts` and `html_ui/Images` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3846-3850`).
- **Livery packages**: Optional external livery folders passed via `--livery` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:56-57, 3909-3912`).

### Pipeline Steps in Order
1. **CLI parsing and directory setup**: Parse flags, establish aircraft folder name, create `<root>/objects/` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2812-2820`).
2. **Texture indexing**: Gather all `texture*` subdirectories under `SimObjects` (excluding built-in livery variants), indexing available DDS, KTX2, and PNG files by lowercase filename (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2821-2828, 1455-1480`).
3. **Flight and systems state ingestion**: Extract sound node names from `sound.xml`, read `systems.cfg`, parse starting electrical/switch states from `apron.flt`, and parse display screens from `panel.cfg` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2859-2875`, `Other-A380-Conversion/msfs2xp-aircraft/src/screens.rs:41-50`).
4. **Cockpit behavior resolution**: Expand interior XML templates against Asobo definitions; map controls to datarefs, levers, commands, sound triggers, and emissive rules (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2876-2898`, `Other-A380-Conversion/msfs2xp-aircraft/src/behaviour/mod.rs:27-80`).
5. **GLTF model loading & preparation**:
   - Locate and sort `model/*.gltf` (excluding `*_lod`), packing single `.bin` buffers into in-memory GLB (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2901-2920, 1496-1510`).
   - Normal offset for decals: Lift decal vertices along normals (0.3 mm interior, 1.5 mm exterior) to avoid z-fighting (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2922, 2066-2085`).
   - Sound node positioning: Map world transform coordinates for nodes listed in `sound.xml` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2923-2928`).
   - Passenger cabin substitution: Strip LOD0 cabin geometry (5.65M triangles); splice in the `a380_cabin` subtree from the package's `LOD01` model (180k triangles), or omit entirely if `--no-cabin` is set (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2935-2964, 2126-2130`).
   - Exterior light node filtering: Retain airframe housings and glass lenses while discarding unmodeled placeholder geometry (`glTFValidator` or empty material) on `LIGHT_ASOBO_` / `LIGHT_AMBIENT_` nodes (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2987-3041`).
   - Rigging: Compile node animations and animation clips into dataref mappings and Lua updates (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3056-3063`, `Other-A380-Conversion/msfs2xp-aircraft/src/rig.rs:1-86`).
   - Nose skin flight deck masking: Identify exterior fuselage meshes overlapping the windscreen and hide them when viewing from inside (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3073-3100`).
   - Grouping: Segment mesh geometry by material/texture and lighting state via `split_by_texture_lit` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3190`).
   - OBJ8 emission & LOD generation:
     - Exterior objects build 3-level animated LOD chains using `meshopt` border-locked simplification (L0 100%, L1 25%, L2 6% with sloppy fallback), excluding glass, decals, tyres, and manipulators (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3360-3447`).
     - Set explicit LOD cutoffs: 1500 m for tyres (`TIRE_LOD_FAR_M`), 150 m for passenger cabin (`--cabin-lod-far`), and 1000 m for cockpit objects (`COCKPIT_LOD_FAR_M`) to prevent origin-distance culling (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3214-3226, 3300-3304`).
     - Write OBJ8 files named `<model_name>_<index:03>.obj` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3321, 3455`).
   - Click spots: Create invisible click objects `<model_name>_click.obj` with bounding box shapes for small parts, full geometry for seats/tables, and duplicate touch screen manipulators (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3521-3735`).
   - Exterior lights: Generate `objects/lights.obj` with `LIGHT_PARAM` directives at light node positions (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3738-3746`, `Other-A380-Conversion/msfs2xp-aircraft/src/lights.rs:98-254`).
6. **Systems configuration & SASL installation**:
   - Write bindings and variables to `cockpit_bindings.txt`, `plugins/fbw_a380_systems/cockpit_variables.txt`, and `sound_triggers.txt` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3755-3814`).
   - Generate `data/modules/main.lua` and `configuration.ini`, installing SASL 3 (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3828-3833`, `Other-A380-Conversion/msfs2xp-aircraft/src/sasl.rs:16-50`).
7. **HTML UI asset sync**: Copy font and image files from `html_ui` to `<root>/html_ui` (excluding EFB fonts) (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3844-3860`).
8. **Texture processing**: Convert queued texture jobs in parallel via rayon (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3917-3937`).
9. **Livery conversion**: Process textures for built-in package variants and external livery packages into `liveries/<name>/objects/` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3939-3988`).
10. **Icons**: Convert `thumbnail.jpg` into X-Plane aircraft and livery icons (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3991-4004`).
11. **Cockpit object arbitration**: Ensure only one interior object carries `ObjKind::Cockpit` (bit 0x800 in ACF `_obj_flags`), demoting duplicate clickable objects to `ObjKind::Cabin` to avoid X-Plane dropping them (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:4005-4056`, `Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs:30-62, 104-106`).
12. **Aircraft `.acf` synthesis**: Measure exterior model bounds, patch template `.acf` object list, copy airfoil directory (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:4058-4113`, `Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs:748-755, 2033-2097`).
13. **Post-processing**: Write `README.txt` and execute `tools/optimize/optimize.py` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:4115-4173`).

### Outputs
- `objects/<model_name>_<index:03>.obj`: Segmented by texture set and lighting (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3321, 3455`).
- `objects/<model_name>_click.obj`: Transparent click geometry carrying manipulators (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3635, 3727`).
- `objects/lights.obj`: Exterior lighting nodes (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3741`).
- `objects/*.dds`, `objects/*_NML.png`, `objects/*_MAT.png`: Converted textures (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:7-11, 1911-2049`).
- `liveries/<name>/objects/`: Converted livery textures (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3943`).
- `plugins/sasl/`: SASL 3 runtime with generated `data/modules/main.lua` and `configuration/configuration.ini` (`Other-A380-Conversion/msfs2xp-aircraft/src/sasl.rs:16-50`).
- `plugins/fbw_a380_systems/`: `cockpit_variables.txt`, `sound_triggers.txt`, `sound_nodes.txt` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3783, 3811, 3819`).
- `<name>.acf`: Plane Maker aircraft definition (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:4092`).

---

## 2. Textures

| Step / Aspect | Vihaan's Port (`Other-A380-Conversion`) | FXPC Factory (`tools/fxpc`) | Citations |
|---|---|---|---|
| **Output formats** | Colour and night textures written as DXT1/DXT5 DDS; normal and material/gloss maps written as uncompressed RGB8 PNG. | All textures written as PNG (`<name>_ALB.png`, `<name>_NRM.png`, `<name>_MAT.png`, `<name>_LIT.png`). | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:7-11, 1923-1976`; `Other-A380-Conversion/Converter/src/texture/mod.rs:928-939`; `tools/fxpc/textures.py:1-17` |
| **BC7 re-encoding** | Decodes BC7 to RGBA8; re-encodes interior textures to DXT1 (if effectively opaque) or DXT5 using `texpresso` (ClusterFit / IterativeClusterFit) with full mip chains down to 1x1. | Decodes BC7 KTX2 directly to uncompressed RGBA PNG. | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:1536-1620`; `Other-A380-Conversion/Converter/src/texture/mod.rs:1631-1683`; `tools/fxpc/textures.py:4-11` |
| **DDS row order** | Preserved top-row first as in source; vertical block flips were tested and discarded because they rendered textures upside down in X-Plane. | Native PIL/image row order into PNG. | `Other-A380-Conversion/Converter/src/texture/mod.rs:8-16, 610-614`; `CLAUDE.md:257` |
| **Normal maps (channels & signed BC5)** | Inverts green channel: R = normal X, G = `255 - p[1]` (DirectX green-down to OpenGL green-up), B = 0. Decodes signed BC5 (`Bc5s`). Flatness heuristic (`NORMAL_FLAT_LIMIT = 5.0`) shrinks flat maps to 256; `LETTERED_NORMAL_MAPS` held at 1024 floor. | Keeps FBW's green channel (`normal_green="keep"`, R=X, G=Y, B=0); tested flipped green in sim run 5 and judged it mangled on inside-out geometry [unverified]. | `Other-A380-Conversion/Converter/src/texture/mod.rs:942-963, 915-926`; `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:439-462`; `tools/fxpc/textures.py:5-6, 14-16`; `CLAUDE.md:237-238` |
| **COMP to MAT channel mapping** | MSFS COMP (R=AO, G=Roughness, B=Metalness). X-Plane MAT: Red = `round(metalness * gloss / 255.0)`, Green = `round((1.0 - roughness / 255.0)^2.2 * 255.0)`, Blue = 0. Material flatness heuristic (`MATERIAL_FLAT_LIMIT = 8.0`) capped at 1024. | X-Plane MAT: Red = `COMP.B * metallicFactor`, Green = linear gloss `255 - COMP.G * roughnessFactor`, Blue = 0. | `Other-A380-Conversion/Converter/src/texture/mod.rs:806-828, 965-1020`; `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:1963-1976`; `tools/fxpc/textures.py:8-11` |
| **UV padding dilation** | Dilates used UV triangles outward into unused atlas padding (`dilate_outside_uv`) to stop unmapped roughness 0 averaging into coarse mips and blowing out button faces to white mirror sheen. | Shrinks uniform textures to 8x8 if all pixels within 2 per channel; no UV-space padding dilation. | `Other-A380-Conversion/Converter/src/texture/mod.rs:973-1060`; `tools/fxpc/textures.py:78-80` |
| **Ambient occlusion in albedo** | Default converter pipeline keeps `BAKE_OCCLUSION = false` because per-material multiply darkens panels by 30-57%. Post-conversion tool `bake_fbw_ao.py` bakes high-frequency local AO detail into DXT albedo while preserving text. | No AO baking; albedos retain source color. | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:305-334`; `Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/bake_fbw_ao.py:1-12, 41-48`; `tools/fxpc/textures.py:1-17` |
| **Emissive & night textures** | Night textures for alpha-tested decals take the albedo's alpha (`Job::LitMasked`) to eliminate solid white rectangular placard boxes. Emissive factor > 1.0 handled via `hdr_light_level` nits. | Multiplies `emissiveTexture` by `emissiveFactor` (clamped to 1.0) into `<name>_LIT.png`. | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:408-420, 1977-1990, 2524-2565`; `tools/fxpc/textures.py:7, 49-50` |
| **Decals and glass** | Decals: `dilate_transparent` prevents dark bleeding fringes; `preserve_alpha_coverage_under` retains stroke coverage across mips. Glass: opacity baked into alpha (`Job::Faded`), rendered with `BLEND_GLASS` and `glass_specular: 0.5`. | Decals: baseColorBlendFactor baked into alpha. Glass: opacity baked into albedo alpha; rendered with `BLEND_GLASS`. | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:354-356, 377-388, 1548-1581, 1991-2030, 3247-3254`; `Other-A380-Conversion/Converter/src/texture/mod.rs:1723-1751`; `CLAUDE.md:233, 244-248` |
| **Resolution sets (1K/2K/4K/8K)** | CLI caps (`--max-texture`, `--exterior-max`, `--interior-max`, `--cabin-max`, `--surface-max`, `--fuselage-max`), batch conversion script `convert.sh`, and `build_pack.py` / `package_release.py`. | Fixed `max_size=4096` in `textures.py`. | `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:84-152, 1912-1921`; `Other-A380-Conversion/tools/texture_packs/convert.sh:1-20`; `Other-A380-Conversion/tools/texture_packs/build_pack.py:32-74`; `tools/fxpc/textures.py:73` |

---

## 3. AO bake

### What is Baked
FlyByWire's ambient occlusion (the red channel of MSFS `_COMP.DDS` textures) is baked into the cockpit panel albedos (`_ALBEDO*.dds`) (`Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/bake_fbw_ao.py:3-11, 141`). Decals, emissives, display screens, glass, blur discs, and keyboards are explicitly skipped via regex `DECAL|EMIS|TXTLIT|_LIT|DISPLAY|GLASS|BLUR|SCREEN|KEYBOARD` (`bake_fbw_ao.py:28`).

### Tools and Inputs
- **Tool**: `Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/bake_fbw_ao.py`.
- **Inputs**: Converted aircraft objects directory (`*.dds`), FBW source texture directory (`*_COMP.DDS`), backup directory for original albedos, text work directories from `tools/decalbake` (`<work>/<name>_baked.png` and `<name>_src.png`), and `copies.json` coordinate transforms (`bake_fbw_ao.py:1-11, 75-90, 135-150`).

### The "Grey Labels" Finding and Masking Method
1. **The Over-Darkening Problem**:
   Straight per-material multiplication (`convert_for_xplane_capped_with_ao` in `Converter/src/texture/mod.rs:1685-1722` and `msfs2xp-aircraft/src/main.rs:305-334`) was rejected during early testing (`BAKE_OCCLUSION = false`). In MSFS, COMP ambient occlusion is applied strictly to an ambient lighting term. Because X-Plane 12 has no separate cockpit ambient term, multiplying albedo directly darkens direct lighting as well. On busy panels such as `A380_COCKPIT_MISC02`, mean occlusion across sampled texels is 0.305; direct baking dropped mean panel luminance by 57%, causing panels to look heavily grimy (`msfs2xp-aircraft/src/main.rs:308-311`, `bake_fbw_ao.py:4-5`).
2. **Local Detail Separation**:
   `bake_fbw_ao.py:41-48` isolates local contact shadows and crevices from broad illumination:
   - Resizes AO to target dimensions and normalizes to `0..1`.
   - Computes a Gaussian blur with a radius equal to 3% of the texture dimension (`BLUR_FRACTION = 0.03`).
   - Calculates local ratio: `local = np.minimum(1.0, (ao + 0.02) / (around + 0.02))`.
   - Combines local and global terms in linear light: `f = (1 - LOCAL * (1 - local)) * (1 - GLOBAL * (1 - ao))` with `LOCAL = 1.0`, `GLOBAL = 0.40`, clamped to `FLOOR = 0.22`.
3. **Text and Label Masking**:
   If ambient occlusion is multiplied across white panel lettering, the text dims and turns dull grey ("grey labels" defect). To eliminate this, `bake_fbw_ao.py:75-90, 117-119` generates a text mask by taking the pixel difference between decalbake's `<name>_baked.png` and original unbaked `<name>_src.png`:
   - `ink = (np.abs(baked - src).max(axis=2) > 10).astype(np.uint8) * 255`.
   - Expands the mask using a 5x5 MaxFilter (`ImageFilter.MaxFilter(5)`).
   - Sets the occlusion factor to 1.0 over the mask: `f[mask] = 1.0` (`bake_fbw_ao.py:118-119`).
   - Consequently, panel surfaces receive contact shadows while lettering remains pristine white.

### Outputs
The tool overwrites the DDS files in place, preserving original DXT1/DXT5 fourcc headers, mip counts, and block payloads via `dds_payload` (`bake_fbw_ao.py:51-59, 121-131`).

---

## 4. Animations and clicks

### MSFS Animations to OBJ8 Keyframes
- **Rest Pose Architecture**: Mesh geometry is written in its rest pose using glTF node transforms (`Other-A380-Conversion/msfs2xp-aircraft/src/model/anim.rs:1-16`). At runtime, animated nodes compute offsets from rest pose:
  $$\mathbf{v}' = \mathbf{D}_w (\mathbf{v} - \mathbf{p}_0) + \mathbf{p}_0 + \mathbf{A}(\mathbf{t} - \mathbf{t}_0)$$
  where $\mathbf{D}_w = \mathbf{q}_p (\mathbf{r} \mathbf{r}_0^{-1}) \mathbf{q}_p^{-1}$, $\mathbf{p}_0$ is the node's rest world origin, and $\mathbf{q}_p$ is the parent rotation quaternion (`anim.rs:8-10`).
- **Pivot and Rotation Commands**:
  - Translates pivot to origin: `ANIM_trans pivot_x pivot_y pivot_z` (`anim.rs:612`).
  - Single-axis rotation: Emits `ANIM_rotate_begin axis_x axis_y axis_z <dataref>` with keyframes `ANIM_rotate_key <frac> <deg>` (`anim.rs:633-638`).
  - Multi-axis rotation: Converts quaternions to Euler XYZ angles and emits three sequential orthogonal rotations along `[1,0,0]`, `[0,1,0]`, `[0,0,1]` (`anim.rs:644-648`).
  - Returns pivot: `ANIM_trans -pivot_x -pivot_y -pivot_z` (`anim.rs:649`).
  - Tolerancing: `reduce` applies a Douglas-Peucker style threshold (0.02 deg for rotation, 0.5 mm for translation) to prune redundant keyframes (`anim.rs:594, 628`).
- **Translations and Scale**:
  - Emits `ANIM_trans_begin <dataref>` and `ANIM_trans_key <frac> dx dy dz` (`anim.rs:599-604`).
  - Channels scaling to near-zero emit `ANIM_hide lo hi <dataref>` (`anim.rs:578-590`).
- **Keyframe Slope Holding**:
  - X-Plane extrapolates keyframe slope past first and last keys, causing overshoots (such as tray tables standing upright when stowed because their fold started at 0.667). `Other-A380-Conversion/tools/hold_anim_keys.py:1-38` inserts holding keys at frame 0 and frame 1 (`ANIM_*_key 0 ...` and `ANIM_*_key 1 ...`).
- **Gear Leg Travel Measurement**:
  - `rig.rs:80-85, 1336-1347, 1400-1415` measures compression travel in metres directly from each gear leg's clip (`gear_travel_m` for nose, left body, right body, left wing, right wing) rather than assuming a constant, normalizing deflection in Lua via `comp(i) = clamp(g(DEFL, i) / GEAR_TRAVEL[i + 1], 0, 1)`.

### Generated SASL Module
- **Datarefs Created**:
  - `fbw/anim/*`: 0..1 over each exterior animation clip (`Other-A380-Conversion/msfs2xp-aircraft/src/rig.rs:3-9, 1350-1355`).
  - `fbw/cockpit/*`: Cockpit control positions and manipulators (`rig.rs:12-16, 1352-1355`).
  - `fbw/cockpit/lt/*` and `fbw/cockpit/vis/*`: Helper datarefs for legend light levels and visibility (`rig.rs:27-31, 1353-1354`).
  - `fbw/options/cabin_visible`: Toggle for passenger cabin draw calls (`rig.rs:1421-1429`).
- **Evaluation of Behaviour XML & RPN**:
  - `Other-A380-Conversion/msfs2xp-aircraft/src/behaviour/bind.rs:686-749` translates MSFS RPN click code and emissive formulas into Lua functions.
  - Stack helpers in Lua: `P(s, v)` pushes, `Q(s)` pops, `B(x)` converts booleans to 1/0 (`rig.rs:1456-1458`).
  - `CMD(name)` / `CMD_HELD(name, v)` triggers X-Plane commands (`rig.rs:1476-1494`).
  - `rd(name)` and `wr(name, v)` interface with systems datarefs (`rig.rs:1452-1453`).
  - Control helpers: `knob_pp` handles push/pull/turn encoders (`rig.rs:1506-1521`), `switch_hold` handles momentary held switches with auto-repeat (`rig.rs:1523-1548`), `look_slow` samples discrete clicks at 20 Hz (`rig.rs:1466-1467`), and `look_lag` smoothly animates clips configured with `ANIM_LAG` (`rig.rs:1470-1471`).

### Click Spots and Manipulators
- **Invisible Click Objects**: Cockpit click spots are written into `<model_name>_click.obj` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:3635, 3727`).
- **Proxy Shapes**: Small knobs, buttons, and switches generate padded bounding boxes (`click_shape`) placed slightly in front of the surface to reduce triangle counts and guarantee click priority over base geometry (`main.rs:3586-3591`). Large parts (seats, armrests, tables) and screens keep their true meshes (`main.rs:3590-3591, 3557-3564`).
- **Circuit Breakers**: 52 overhead/pedestal circuit breakers are made clickable by moving manipulators into the click object, avoiding X-Plane's penalty for multiple cockpit objects (`main.rs:3069-3072, 3530-3548`).
- **Touch Screen Duplication**: Touch screens (`TOUCH_SCREENS`: EFB, OIT left/right, MFD, ND left/right) clone screen geometry and UVs with `ATTR_manip_device hand <id> <id>` into both the drawn cockpit object and the click object (`main.rs:3141-3159, 3549-3582`, `Other-A380-Conversion/msfs2xp-aircraft/src/screens.rs:37`).
- **Single Cockpit Object Arbitration**: X-Plane tests clicks on exactly one interior object marked with bit 0x800 in ACF `_obj_flags`. Any other interior object claiming this flag is skipped entirely by the engine (`main.rs:4005-4026`). The converter designates `<model_name>_click.obj` as the single `ObjKind::Cockpit`, demoting all other interior objects to `ObjKind::Cabin` (`main.rs:4027-4056`, `Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs:30-62, 104-106`).

---

## 5. Lights

### Exterior Light Objects and Parameters
Written to `objects/lights.obj` by `Other-A380-Conversion/msfs2xp-aircraft/src/lights.rs:98-254`, mapping MSFS `systems.cfg` `lightdef.` lines to X-Plane `LIGHT_PARAM` directives:
- **Nav Lights (Type 3)**:
  - Red (left wingtip): `LIGHT_PARAM airplane_nav_pm/bb {at} 1 0 0 0 3000cd -1 0 0 0.043619335` (`lights.rs:122-126`).
  - Green (right wingtip): `LIGHT_PARAM airplane_nav_pm/bb {at} 0.020 0.738 0.361 0 3000cd 1 0 0 0.043619335` (`lights.rs:127-131`).
  - Tail (white): `LIGHT_PARAM airplane_nav_pm/bb {at} {white} 0 3000cd 0 0 1 0.043619335` (`lights.rs:132-136`).
  - Wingtip Obstruction: `LIGHT_PARAM airplane_nav_pm/bb {at} {white} 0 3000cd {side} 0 0 0.043619335` (`lights.rs:150-154`).
- **Beacons (Type 1)**: Red, belly and roof, 32,500 cd (`lights.rs:155-159`).
- **Strobes (Type 2)**: White wingtips and tail, 100,000 cd (`lights.rs:160-164`).
- **Landing Lights (Type 5)**: 765,000 cd forward beam. Nose takeoff lights mapped to slots 0 and 1; fuselage/belly landing lights mapped to slots 2..5 based on `systems.cfg` Index (`lights.rs:166-195`).
- **Taxi & Turn-off (Type 6)**:
  - Taxi: Circuit Index:1 (`is_taxi_light_index`), 150,000 cd on nose gear and wing-root fixtures (`lights.rs:203-213`).
  - Runway Turn-off: Circuit Index:2/3 on `generic_lights_switch:0`, 65,000 cd angled 40° outboard (`lights.rs:214-220`).
- **Wing Scan (Type 8)**: 20,000 cd angled back along leading edge (`lights.rs:222-227`).
- **Logo Lights (Type 9)**: 20,000 cd on horizontal stabilizer angled up and inward at the vertical fin (`lights.rs:228-233`).
- **Animation Attachment**: Lights on moving nodes (such as nose gear) are enclosed in `ANIM_begin` / `ANIM_end` blocks using the animator's command stack (`lights.rs:240-250`).

### Interior and Panel Lighting
- **Emissive XML Evaluation**: Cockpit annunciators, backlights, and switch legends evaluate MSFS `<Material><EmissiveFactor><Parameter><Code>` rules (`Other-A380-Conversion/msfs2xp-aircraft/src/behaviour/emissive.rs:1-12`).
- **Direct vs Lua Driving**: Linear single-variable reads drive `ATTR_light_level` directly on the target dataref (`emissive.rs:24-25`). Complex expressions compile to Lua functions updating `fbw/cockpit/lt/<node>` at 20 Hz (`emissive.rs:26-29`, `Other-A380-Conversion/msfs2xp-aircraft/src/rig.rs:1472-1473`).
- **HDR Photometric Nits**: `Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:2524-2565` (`hdr_light_level`) checks for materials with glTF `emissiveFactor` exceeding 1.0 (notably `A380X_FC_DECK_SIDEWALLS` at `[5.0, 5.0, 5.0]`). It calculates peak nits against `BASELINE_NITS = 1000.0` (producing 5000 nits) and appends the nit ceiling to `ATTR_light_level`, enabling X-Plane 12's photometric lighting pipeline (`main.rs:2542-2562`).

### Night Textures
- Converted to DXT1/DXT5 DDS (`msfs2xp-aircraft/src/main.rs:7-11, 4121`).
- `Job::LitMasked` forces decal night textures to inherit the albedo's alpha channel, ensuring X-Plane's alpha test discards transparent background texels instead of rendering opaque white boxes (`main.rs:408-420, 1977-1990`).

---

## 6. Liveries

### Conversion Process and Files Read
- **Variant Discovery**: Reads `SimObjects/AirPlanes/<aircraft>/aircraft.cfg` via `cfg_title` to find built-in variants (such as `_FlyByWire_A380_842-PRIDE`) (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:1437-1453`).
- **External Liveries**: Accepts external MSFS livery packages via `--livery <pkg>` (`main.rs:3909-3912`). Reads `manifest.json` for livery titles (`main.rs:3911`).
- **Texture Directories**: Discovers all subdirectories under `SimObjects` whose names begin with "texture" via `texture_dirs()` (`main.rs:1456-1466, 3911`).
- **Texture Fallback Handling**:
  - Vihaan's converter does **not** parse MSFS `texture.cfg` fallback lines (e.g. `fallback.1=...`).
  - Instead, it builds an index of only the textures present in the livery package's own folders (`texture_index`, `main.rs:1469-1480`).
  - For each output texture, if the source file is not in the livery index (`lookup(src)` is `None`), the texture is omitted from `liveries/<name>/objects/` (`main.rs:3945-3968`).
  - This relies on X-Plane's native livery fallback mechanism: any texture not found in a livery's `objects/` directory automatically falls back to the base aircraft `objects/` folder.
  - Albedo fallback: If a livery supplies a new albedo but lacks the corresponding COMP texture, `Job::Albedo` writes an unbaked plain albedo (`main.rs:3955-3958`).
- **Fuselage Texture Resolution**: `--fuselage-max` isolates livery-specific exterior lettering textures (`FUSE`, `TAIL`, `TITLE`, `REGISTRATION`) so they can retain 4096 or 8192 resolution without incurring the memory cost of upscaling the entire airframe (`main.rs:138-152, 1912-1915`).
- **Icons**: Locates `thumbnail.jpg` in livery texture folders and writes `A380_icon11.png` and `A380_icon11_vr.png` (`main.rs:3991-4004`).

### Packaging (2K and 4K Editions)
- `Other-A380-Conversion/tools/livery_release.py:1-100`:
  - Packages installed livery folders into `livery-<id>-2k.zip` and `livery-<id>-4k.zip` (folders suffixed ` 4K` become the 4K edition).
  - Resizes `A380_icon11.png` to a 960px Lanczos JPEG preview (`livery-<id>.jpg`, quality 86) (`livery_release.py:90-96`).
  - Generates `liveries.json` with metadata: id, airline, registration, country, ICAO, IATA, model, engines, and SHA256 checksums (`livery_release.py:54-74, 101-108`).

### Paint Kits
- **2D Paint Kit (`paintkit/`)**:
  - `Other-A380-Conversion/msfs2xp-aircraft/tools/paintkit/make_paintkit.py` and `README.md:1-97`.
  - Produces multi-layer PSD files using zip compression (`pytoshop`).
  - Layers include: UV wireframe preview (`render_wireframe`, accounting for OBJ8 vertical UV flip `1 - v`), panel line and rivet detail extracted via high-pass luminance division (`make_panel_detail`), UV island masks via union-find (`find_islands`), and flattened RGB composite previews (`paintkit/README.md:57-81`).
- **3D Paint Kit (`paintkit3d/`)**:
  - `Other-A380-Conversion/msfs2xp-aircraft/tools/paintkit3d/HOW TO PAINT.txt:1-53`, `build_kit.py`, `kit_panel.py`, `export_livery.py`.
  - Blender 4.2+ workspace (`A380 3D Paint Kit.blend`) with customized UI panel for Texture Paint mode.
  - Exports `<name>` (2K, exterior sheets capped at 2048) and `<name> 4K` (4K, exterior sheets capped at 4096) (`HOW TO PAINT.txt:38-46`).
  - Packages DDS sheets with mips, modified cabin and placard textures, IFE screens (`textures/ife/ife_logo.png`, `ife_background.png`), cabin mood lighting configurations (`cabin.json`), `operator.json`, `validation.json`, and rendered `A380_icon11.png`.

---

## 7. Findings and numbers

### Model Defects Found and Resolved
1. **Cockpit Labels and Placards**:
   - *Problem*: Direct COMP ambient occlusion multiplication dropped panel luminance by 30-57% (`A380_COCKPIT_MISC02` mean occlusion 0.305), causing switch legends and fixture plates to render as muddy grey (`msfs2xp-aircraft/src/main.rs:305-334`, `tools/optimize/bake_fbw_ao.py:4-5`). Furthermore, emissive night textures in MSFS are 100% opaque, which defeated X-Plane's alpha test and rendered solid white rectangles over cockpit placards (`msfs2xp-aircraft/src/main.rs:408-420`).
   - *Fix*: `bake_fbw_ao.py:75-90, 117-119` generates a differential text mask between baked and unbaked panels, forcing the AO factor to 1.0 over text. `Job::LitMasked` copies albedo alpha into the night texture (`msfs2xp-aircraft/src/main.rs:1977-1990`). `dilate_transparent` prevents dark border bleed on decals (`msfs2xp-aircraft/src/main.rs:1991-2000`). Decal meshes are offset along vertex normals by 0.3 mm (interior) and 1.5 mm (exterior) to eliminate coplanar z-fighting (`msfs2xp-aircraft/src/main.rs:2066-2085`).
2. **Two-Sided Cowls**:
   - *Problem*: Separated/detached cowl pieces (`a380_cowldetach_*.obj`) were modeled as single-sided shells and appeared see-through when viewed from behind (`Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/cowl_piece_backfaces.py:1-4`).
   - *Fix*: `cowl_piece_backfaces.py:26-42` duplicates vertex and index tables, inverts normals (`back[:, 3:6] *= -1`), reverses triangle winding, and remaps UVs to a dedicated inside flat texel.
3. **Cockpit Windscreen Occlusion & Far Meshes**:
   - *Problem*: Exterior nose skin meshes over the cockpit windscreen are opaque in MSFS exterior views; drawn in X-Plane, they blacked out the flight deck (`msfs2xp-aircraft/src/main.rs:3073-3100`). Exterior objects also cast interior shadows during cockpit shadow passes, costing 2.5 million triangles per frame (`Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs:80-92`).
   - *Fix*: Nose skin meshes are identified by bounding box and hidden from the internal view (`msfs2xp-aircraft/src/main.rs:3077-3095`). Distant exterior objects (wings, gear, aft fuselage) are wrapped in `ANIM_hide 0.5 1.5 fbw/anim/eye_in_flight_deck` (`Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/hide_exterior.py:1-40`). `casts_into_flight_deck` in `acf.rs:88-92` clears `OBJ_FLAG_INTERIOR_SHADOW` on exterior parts further than 3 m from the pilot's eye.
4. **Gear Fold and Keyframe Overshooting**:
   - *Problem*: In gear collapse scenarios, failed legs played standard retraction animations rather than breaking away (`Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/gear_collapse_fold.py:1-4`). In addition, X-Plane extrapolated animation slopes past first/last keys, causing tray tables to stand upright when stowed (`Other-A380-Conversion/tools/hold_anim_keys.py:1-8`).
   - *Fix*: `gear_collapse_fold.py:12-60` injects custom rotation poses around leg hinges driven by `fbw/anim/gear_fold_N`. `hold_anim_keys.py:21-38` clamps animation curves by inserting boundary keys at 0 and 1.
5. **Decimation & LOD Optimization**:
   - *Problem*: MSFS ships no exterior LOD models; tyre assemblies alone contained 868,432 triangles (30% of the exterior), and the full passenger cabin held 5.65 million triangles (`msfs2xp-aircraft/src/main.rs:3205-3207, 2931-2940`).
   - *Fix*: The passenger cabin LOD0 is replaced with the LOD01 graft (180k triangles), culled at 150 m (`msfs2xp-aircraft/src/main.rs:2931-2964, 3302`). Tyres are culled at 1500 m (`msfs2xp-aircraft/src/main.rs:3205-3215, 3300-3301`). Exterior meshes generate automated 3-level LODs with meshoptimizer (`msfs2xp-aircraft/src/main.rs:3360-3447`). Small cockpit controls (knobs, screws, keyboard) are decimated via `objdecimate` (`Other-A380-Conversion/msfs2xp-aircraft/tools/objdecimate/src/main.rs:1-15`, `Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/optimize.py:85-92`).

### Triangle Counts and Memory Footprints
- **Passenger cabin LOD0**: 5,650,000 triangles (`msfs2xp-aircraft/src/main.rs:2932, 2940`).
- **Passenger cabin LOD01 graft**: ~180,000 triangles (`msfs2xp-aircraft/src/main.rs:93, 2933, 2950`).
- **Tyre assemblies**: 868,432 triangles (`msfs2xp-aircraft/src/main.rs:3206`).
- **Full exterior model**: ~2,500,000 to 2,800,000 triangles (`msfs2xp-aircraft/src/main.rs:86, 3207`).
- **Exterior texture capping at 2048**: Saved 565 MB of video memory (`msfs2xp-aircraft/src/main.rs:126-127`).
- **Plain surface texture capping at 2048**: Saved ~280 MB of video memory (`msfs2xp-aircraft/src/main.rs:134-135`).
- **Cabin texture capping at 2048**: Uses ~242 MB of video memory (`msfs2xp-aircraft/src/main.rs:115`).
- **Lettered normal maps floor at 1024**: Added 78 MB of VRAM, avoiding the ~3 GB required to keep all normal/material maps uncompressed (`msfs2xp-aircraft/src/main.rs:435-438`).
- **COMP metal/gloss capping at 1024**: Saved ~5 GB over FBW's source 4096 maps (`msfs2xp-aircraft/src/main.rs:1966-1967`).
- **Unreferenced textures omission**: Saved 76 files and 0.62 GB on disk/VRAM (`msfs2xp-aircraft/src/main.rs:153-154, 3886-3888`).

### Comparison with FXPC Factory
- **Image Formats**: FXPC outputs uncompressed PNG for all textures (`tools/fxpc/textures.py:1-17, 73-80`). Vihaan outputs DXT1/DXT5 DDS for albedo/night and RGB8 PNG for normal/material (`msfs2xp-aircraft/src/main.rs:7-11, 1923-1976`).
- **Normal Map Orientation**: FXPC keeps FBW's green channel (`normal_green="keep"`, `tools/fxpc/textures.py:14-16`, `CLAUDE.md:237-238`). Vihaan inverts green (`255 - p[1]`) to translate DirectX normal convention to OpenGL (`Converter/src/texture/mod.rs:942-963`).
- **Material Gloss**: FXPC computes linear gloss `255 - roughness` (`tools/fxpc/textures.py:9`). Vihaan applies non-linear gamma curve: `gloss = round((1 - roughness / 255)^2.2 * 255)` (`Converter/src/texture/mod.rs:806-808`).
- **Material Metalness**: FXPC passes raw metalness scaled by metallicFactor (`tools/fxpc/textures.py:8`). Vihaan modulates metalness by surface gloss (`round(metalness * gloss / 255)`) to prevent dark plastic parts with high metalness values glaring as chrome (`Converter/src/texture/mod.rs:810-828`).
- **LOD Generation**: FXPC has not yet integrated multi-LOD automated mesh simplification into its model pipeline (`CLAUDE.md:209-211`). Vihaan implements a full 3-level LOD meshoptimizer chain in Rust (`msfs2xp-aircraft/src/main.rs:3360-3447`).
- **Avionics & Automation**: FXPC builds native plugin avionics with XLua (`CLAUDE.md:208, 240-250`). Vihaan generates SASL 3 Lua glue (`msfs2xp-aircraft/src/main.rs:3828-3833`, `src/sasl.rs:16-50`).

---

## Extra findings

- **Engine Detachment & GSE Models**: The tool suite includes engine separation modeling (`place_interior.py`, `cowl_separation.py`, `engine_damage.py`) where separated cowls spawn detached physics fragments (`a380_cowldetach_*.obj`, `a380_engdetach_*.obj`) (`Other-A380-Conversion/msfs2xp-aircraft/tools/engine_interior/place_interior.py:9-13`, `Other-A380-Conversion/msfs2xp-aircraft/tools/optimize/cowl_separation.py:1-25`).
- **HUD Projector Hardware**: The converter generates dual physical cockpit HUD projector units (`objects/a380_hud_unit.obj`) using `place_hud.py`, complete with stow/deploy hinge animations (`STOW_DEG = -95.0`) driven by `fbw/hud/l/deploy` and `fbw/hud/r/deploy` (`Other-A380-Conversion/msfs2xp-aircraft/tools/hud_hardware/place_hud.py:1-22`).
- **Converter License**: The texture conversion library (`Other-A380-Conversion/Converter/LICENSE`) is licensed under the MIT License by `vihaan.2012`.
- **Flight Model CG Correction**: Vihaan discovered that MSFS's `empty_weight_cg_position` produced an empty CG of -16 ft, placing 16% weight on the nose gear and preventing rotation in X-Plane. Airbus AC 07-03-00 WV003 requires 7.77% on the nose (7.70 ft forward of main gear), implemented via `--cg-z -8` (`Other-A380-Conversion/msfs2xp-aircraft/src/main.rs:61-82`).

---

## Commands used

```bash
rg -n "fn main" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
ls Other-A380-Conversion/msfs2xp-aircraft/src
rg -n "ObjKind|livery|_obj" Other-A380-Conversion/msfs2xp-aircraft/src/acf.rs
ls Other-A380-Conversion/Converter/src
ls Other-A380-Conversion/Converter/src/texture
ls Other-A380-Conversion/Converter/docs
ls Other-A380-Conversion/Converter/docs/superpowers
rg --files Other-A380-Conversion/Converter/docs
rg -n "fn normal_png|fn material_png|fn convert_for_xplane" Other-A380-Conversion/Converter/src/texture/mod.rs
rg -n "fn gloss|fn metal\(" Other-A380-Conversion/Converter/src/texture/mod.rs
rg -n "fn write_texture" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
rg -n "fn encode_dds" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
ls Other-A380-Conversion/tools
ls Other-A380-Conversion/tools/texture_packs
rg -n "texture|livery|pack" Other-A380-Conversion/tools/package_release.py
rg -n "Factory" CLAUDE.md
ls tools/fxpc
ls Other-A380-Conversion/msfs2xp-aircraft/tools/decalbake
rg -n -i "grey|gray|label|mask" Other-A380-Conversion/msfs2xp-aircraft/tools/decalbake/bake.py
rg -n -i "grey|gray" Other-A380-Conversion/msfs2xp-aircraft/tools/decalbake
rg -n -i "grey label|gray label" Other-A380-Conversion
rg -n -i "decalbake" Other-A380-Conversion
rg -n "quaternion|rest_pose|rotat|keyframe" Other-A380-Conversion/msfs2xp-aircraft/src/rig.rs
ls Other-A380-Conversion/msfs2xp-aircraft/src/model
rg -n "ANIM_|quaternion|keyframe|rest_pose" Other-A380-Conversion/msfs2xp-aircraft/src/model/
rg -n "fn main_lua" Other-A380-Conversion/msfs2xp-aircraft/src/rig.rs
ls Other-A380-Conversion/msfs2xp-aircraft/src/behaviour
rg -n "fn to_lua|fn translate" Other-A380-Conversion/msfs2xp-aircraft/src/behaviour/
rg -n "fn hdr_light_level|fn light_of" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
rg -n "texture\.cfg" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
rg -n "texture\.cfg" Other-A380-Conversion
rg -n -i "texture\.cfg|fallback\." Other-A380-Conversion
rg -n "fn texture_dirs|fn variants|fn texture_index" Other-A380-Conversion/msfs2xp-aircraft/src/main.rs
ls Other-A380-Conversion/msfs2xp-aircraft/tools/paintkit
ls Other-A380-Conversion/msfs2xp-aircraft/tools/paintkit3d
rg -n -i "texture\.cfg" Other-A380-Conversion/tools/ Other-A380-Conversion/msfs2xp-aircraft/
ls Other-A380-Conversion/msfs2xp-aircraft/tools
ls Other-A380-Conversion/msfs2xp-aircraft/tools/engine_interior
ls Other-A380-Conversion/msfs2xp-aircraft/tools/objdecimate
ls Other-A380-Conversion/msfs2xp-aircraft/tools/hud_hardware
ls Other-A380-Conversion/msfs2xp-aircraft/tools/optimize
```

## Could not do / open issues

- **Out of scope per brief**: `Other-A380-Conversion/msfs2xp-aircraft/tools/gse/` and `Other-A380-Conversion/msfs2xp-aircraft/tools/walkaround/` were named only and skipped.
- **Closed paths per PROTOCOL rule 16**: `src/js/`, `src/radios.rs`, `tools/reference/`, `msfs/`, `xp-ui/lib/gate_all.json`, `xp-ui/tools/gate-*`, `fbw/`, `html_ui/`, and `xp-ui/` were not opened.
- **`texture.cfg` fallbacks**: Not parsed by Vihaan's pipeline (`msfs2xp-aircraft`); missing textures in livery packages fall back to `objects/` through X-Plane's native lookup rather than converter-time resolution.

