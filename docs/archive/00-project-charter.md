# FXPC project charter

Date: 2026-09-19. Origin: planning chat between nacelle-sim and Claude.

## Goal

Port FlyByWire's A380X from MSFS to X-Plane 12 as part of a wider effort (FXPC) to bring the FBW
aircraft family to X-Plane. Source: `fbw-a380x` in https://github.com/flybywiresim/aircraft.

## Division of labor

- **nacelle-sim (this repo):** 3D objects, materials, animations, click manipulators, lamp bindings → OBJ8.
- **Systems dev (other person):** translation layer that maps MSFS L:vars/logic to X-Plane datarefs.
  Per nacelle-sim, FBW systems are already loaded into X-Plane and they work off "translation layer logic".
  We don't yet know their dataref naming convention, whether it has an RPN evaluator, or how far along
  it is.
- **Unowned:** `.acf` (Plane Maker: flight model, gear, control surfaces, engines), cockpit displays,
  sound, liveries. Nothing loads in X-Plane without an `.acf`, so "get the plane loaded" depends on
  someone owning it.

## Upstream

- Repo layout [measured, from package.json]: base files at
  `fbw-a380x/src/base/flybywire-aircraft-a380-842`, plus a `large-files` git submodule
  (`flybywiresim/aircraft-large-files`) with the same path structure. The build copies both.
- Pin a release tag or commit. The repo page showed **v0.14.0 (Dec 1, 2025)** as latest release when
  checked. **Current clone (recorded 2026-09-19):** main `0a808f087932b8c46a022b9d98d35f04151a12a4`
  (default-branch tip, not the v0.14.0 tag), `large-files` `5f07408bfec09c66dd6b5c5e484027f64664fb43`.

## Licensing (not legal advice)

Per the upstream README:
- FBW original source code: **GPLv3**.
- FBW original 3D assets: **CC BY-NC 4.0** (attribution, non-commercial; no ShareAlike clause).
- Assets covered by Microsoft's "Game Content Usage Rules" stay under those rules. The README wording
  is about the A32NX, and **it is unverified whether any A380X assets are MSFS-derived** — check
  before distributing.

Practical implications: free and non-commercial distribution only, credit FBW, note changes, do not
commit upstream assets to this repo, and anything derived from FBW code (e.g. the systems port) is
GPLv3. Worth telling the FBW team about the project (Discord).

## Toolchain

| Tool | Choice | Notes |
|---|---|---|
| Modeling / export | Blender 4.5 LTS + XPlane2Blender **4.4.0** | 4.4.0 added Blender 4.5 LTS support and X-Plane 12.2.0 wheel empties. Blender 5.x works only via an **unofficial** community fork (x-plane.org, April 2026, AI-assisted rewrite) — avoid for production. Clean-install the addon; don't overwrite older versions. |
| glTF import | An MSFS-aware glTF importer for Blender | The cockpit glTF was **exported** with Asobo's *MSFS2024 Blender I/O v6.4.4* on Blender 4.5.10 [measured, `asset.generator`]. Whether that add-on (or Blender's stock importer) **imports** it is [unverified]. `MSFT_texture_dds` is required, and the LOD00 `.bin` is split in the repo (see 01). |
| Converter | Python (`bpy` + XML parsing) | Lives in `tools/`. |
| Live testing | X-Plane web API via community MCP servers | e.g. `gvitzi/xplane-ai-mcp` (datarefs/commands over HTTP/WebSocket need X-Plane 12.1.1+); `josvisser66` "X-Plane Control" plugin also bundles an MCP server. Useful to set a dataref and watch a part move. |
| Blender automation | A community Blender MCP | **[unverified]** not researched in detail. |

Note: nacelle-sim mentioned a "Model Editor". As far as we know X-Plane has no standalone model editor;
OBJ8 authoring is Blender + XPlane2Blender, and Plane Maker only assembles the `.acf`. Unresolved —
ask what they meant if it comes up.

## Planned repo layout

See `CLAUDE.md`. Suggested `.gitignore`: `upstream`, `out/`, `*.blend1`.

## Shared contract: `lvar_map.yaml`

One row per L:var: MSFS name, X-Plane dataref path, type, range/units, writable. The systems dev owns
the X-Plane side; the converter reads it. Starter schema: `map/lvar_map.example.yaml`. Also needs a
section for **derived variables** (pre-computed lamp/logic expressions) — see `02-conversion-design.md`.

## Effort assessment (from the chat)

- **Geometry + materials: moderate.** Both sims are Blender-fed. Work is material translation (MSFS
  packed roughness/metal/occlusion → X-Plane 12 PBR layout), material/draw-call counts, LOD merging on
  a very heavy airframe + cabin. Scriptable, not free.
- **Animations: the right idea, three buckets** — (1) direct keyframed parts, automatable;
  (2) expression-driven, needing derived datarefs from the systems layer; (3) interaction
  (click areas → manipulators), a second converter.
- **Not "just":** the `.acf`, the displays, sound. Displays are probably the single hardest item.
