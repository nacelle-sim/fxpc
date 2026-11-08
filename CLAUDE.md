# FXPC — FlyByWire A380X → X-Plane 12

FXPC (F.B.W.X-Plane.Conversion) is a free, non-commercial, faithful re-conversion of FlyByWire's
open-source **A380X** (`fbw-a380x` in https://github.com/flybywiresim/aircraft) to X-Plane 12.
**All credit for the aircraft belongs to the FlyByWire Simulations team.** The A320neo is out of
scope, because a study-level one already exists for X-Plane (ToLiss).

**Solo project:** nacelle-sim, Claude (Claude Code) and Google Antigravity (`agy`). nacelle-sim owns every part:
models, animations, systems, displays, flight model, sound. Repo: https://github.com/nacelle-sim/fxpc
(**private** while it is built; source and release go public once the aircraft is finished, and there is no
hand-off: nacelle-sim, 2026-11-04. Do not make it public before then without a new decision).
**Platforms:** Linux first (nacelle-sim's Fedora); Windows later, once a tester is found (nacelle-sim, 2026-11-04).

**Resting (nacelle-sim, 2026-11-08):** the project is paused and offered to Vihaan2012-cmyk's conversion, which is further along and has FBW's support.

**Last phase (2026-10-08 to 2026-11-08): factory build (phases 2–3 of `docs/00`).** Phase 1 (docs and
planning) is closed: nacelle-sim accepted the licensing audit (`docs/10`) and the factory plan (`docs/60`) on
2026-10-08. The factory lives in `tools/fxpc/` and is run with `./fxpc` (see "Factory" below).
Proving tests (`docs/60` §4) are run as the factory reaches them, not as a separate gate.
**Work order (nacelle-sim, 2026-11-04; replaces the display order of 2026-10-20):** PFD (done) → EWD (done
2026-10-22, with the ECAM core: flight phases, T.O/LDG memos) → SD (frame, permanent data, page selection,
the Trent ENG page and the APU page done 2026-10-23, seen working in run 11; ELEC AC done 2026-11-04; **the remaining SD pages come first**, then the ND (nacelle-sim, 2026-11-04): ELEC DC, HYD, BLEED, PRESS/COND, WHEEL, FUEL, DOOR, then F/CTL, C/B, CRZ, STATUS as their data exists, VIDEO after its proving test, `docs/60` §9.3) → ND →
F/O → 7-segment (BAT and the FCU's EFIS CP windows done 2026-11-04; AFS CP windows, clock, RTPI, ISIS, RMPs) →
**FMS → MFD → flight model** (our own .acf builder, FBW's C++
control laws, fixes to FBW's Rust) → OIS → EFB. All on the pinned upstream. Whether newer upstream
"streams" convert is tested at M7.
**Sim testing:** nacelle-sim tests in X-Plane only when the static readiness gate (`docs/60` §10, checked by
`./fxpc check`) passes. Claude owns that gate and says when it is green. Since 2026-10-11 Claude may
also run X-Plane itself (`./fxpc shot`, below) and verifies visual fixes with its own screenshots
before handing nacelle-sim a run. **Displays: Claude and agy test only on the bench** (`./fxpc bench`;
nacelle-sim, 2026-10-13): never `./fxpc shot` or X-Plane for display work. **nacelle-sim does all in-game
display testing.** nacelle-sim also reviews displays on the bench and leaves click notes in
`out/bench/notes/` (read them when display work starts; move handled ones to `done/`).

## Licensing is gate zero

- FBW `README.md:114-126`: original source code is GPLv3; original 3D assets are CC BY-NC 4.0; assets
  made under Microsoft's "Game Content Usage Rules" stay under those rules (that sentence names the
  A32NX).
- The FBW A380X dev team told nacelle-sim the model conversion would work, but some code is under terms not
  compatible with a conversion. They pointed to `helpful-repos/msfs-avionics-mirror/LICENSE` lines
  4–6: the Software "and any derivative works thereof are licensed only for usage in Microsoft Flight
  Simulator".
- Every upstream component gets one class in `docs/10-licensing-audit.md`:
  - **PORTABLE**: may be converted, with attribution and license obligations noted.
  - **REIMPLEMENT**: rebuilt from public or real-aircraft sources (the Airbus references for displays,
    below), or observed sim behaviour. Never translate the code. **Since 2026-10-20 (nacelle-sim), FBW's
    code may be read as a reference and its values used** (limits, thresholds, timings, texts, formula
    constants). Source order (2026-10-22): QTR FCOM → KAL FCOM → Briefing for Pilots → FBW values →
    [inferred]. The Airbus documents win on a conflict, and both citations are noted. FBW's code also
    shows whether FBW's implementation matches them (FBW is still adding features). **Exception: the
    engine is FBW's Trent 900** (nacelle-sim, 2026-10-22); no Trent FCOM exists to us, so engine-specific
    values come from FBW. Cite FBW values by path:line. Microsoft's code stays closed
    (msfs-avionics-mirror, EXCLUDED rows 10–11). See `docs/10` §2.
  - **EXCLUDED**: cannot be used at all.
- The audit is accepted (2026-10-08) and is encoded as data in `overlays/classes.toml`; the factory
  converts only PORTABLE files. Still commit **no** upstream code or assets, and no factory output
  (`out/` is CC BY-NC material). Read the license texts; never rely on memory or summaries. Anything unclear becomes a question for FBW, never a guess. Claude is
  not a lawyer.
- **Vihaan's port is a reference, never a source** (nacelle-sim, 2026-11-04). Vihaan2012-cmyk's "A380 for
  X-Plane 12" (a second FBW A380X conversion, v1.0.4, Windows-only, FBW's instruments in Chromium) is
  cloned at `Other-A380-Conversion/` (gitignored). Read its code and docs for approaches, values and
  X-Plane findings, and cite them by path:line. **Never copy or translate its code**: FXPC writes its
  own, so the work stays ours. FBW's code still comes only from our upstream, never from their edited
  copy. Some paths are closed (Asobo-derived shims, similarity material): `docs/10` §7,
  PROTOCOL rule 16. Comparison and per-item notes: `docs/70`.

## Orchestration (Claude + agy)

- **agy** does the bulk reading of big trees (the ~5.4 GB upstream clone, `helpful-repos/`, long SDK
  docs) and writes one structured report per brief.
- **Claude** writes briefs, starts runs, and reviews reports, spot-checking at least 5 citations in
  each. Claude also makes the licensing and architecture calls and writes the final docs. Never pull
  whole repositories into context: delegate the sweep, then spot-check.
- The loop lives in `orchestration/`: `PROTOCOL.md` (rules for agy, invocation, safety check),
  `LEDGER.md`, `tasks/`, `reports/`, `reviews/`. Only accepted findings flow into `docs/`.
- **No brigade** (nacelle-sim, 2026-11-04: it cost too many tokens). Claude does the work itself; agy
  does the bulk reading.

## Docs

Tag every claim **[measured]** (seen in real files or output, with path:line or command),
**[sourced]** (from a cited external doc), **[inferred]** or **[unverified]**.

| Doc | Status |
|---|---|
| `docs/00-charter.md` | v1: scope, solo setup, phases, definition of done |
| `docs/10-licensing-audit.md`, plus `NOTICE.md` and `CREDITS.md` drafts | Draft 1 |
| `docs/20-msfs-vs-xplane.md` | Draft 1 (briefs 001–008) |
| `docs/30-fbw-a380x-inventory.md` | Draft 1 |
| `docs/40-xplane-12.4-sdk.md` | Draft 1 (briefs 004, 006) |
| `docs/50-tooling-survey.md` | Draft 1 (briefs 003a–c) |
| `docs/60-factory-plan.md` | Draft 1 |
| `docs/70-other-conversion.md` | Vihaan's port compared with FXPC; reference notes per work item (briefs 018a–d) |
| `docs/sources.md` | Every external repo and doc: URL, SHA or version, license |
| `docs/archive/` | Pre-revamp docs. Their plans are superseded; their [measured] facts still hold (see its README) |

## Ground rules

- **Upstream is read-only.** Never edit or commit files from the FBW clone
  (`/mnt/data/fxpc/fbw-aircraft`; env `FBW_UPSTREAM`). Its pinned SHA is recorded in
  `docs/sources.md`. Never commit `helpful-repos/`, the upstream clone, `out/` or `*.blend1`.
- **Upstream's own `CLAUDE.md`/`AGENTS.md`** is FBW's guide for its contributors. Use it as a map of
  their repo; it does not govern work here.
- **Never invent** dataref names, commands, SDK functions or license terms, and never present an
  inference as a fact.
- **Convert semantically** (for the factory). FBW templates wrap ASOBO SDK templates whose internals
  are not in the repo. Read the template parameters and generate the X-Plane equivalent from what
  they mean.
- **Verify against the spec and against X-Plane's shipped aircraft**
  (`/mnt/data/X-Plane 12/Aircraft/Laminar Research/`, especially the A330-300) before scaling anything.

## Environment

- Fedora Linux 44 (KDE Plasma). nacelle-sim's shell is **fish 4.6.0**; Claude's Bash tool runs **bash**.
- X-Plane **12.4.4-r1** (release; nacelle-sim updated 2026-10-30 from the betas b4/b5; the binary's version string
  says `12.4.4-r1`) at `/mnt/data/X-Plane 12/`. `Log.txt` is written
  at launch, so it can lag the installed version.
- agy **1.4.3** at `~/.local/bin/agy` (updated itself from 1.3.5 on 2026-10-20). Its version can change between sessions, so check
  `agy --version`. `agy models` lists the models. **Every run passes `--model gemini-3.8-flash-high`
  (Gemini 3); never `gemini-4-argon-*`**, which nacelle-sim found significantly worse at usage
  (2026-10-20).
- `gh` is logged in as `nacelle-sim` (active; owns the repo since 2026-10-13) and `Yosh145`. Python 3.14 with Pillow and numpy, and ImageMagick, are installed.
  Blender is not installed; whether to use it is under evaluation (`docs/50`).
- `toolchain/` (gitignored): XLua 2.0.0-b3 (beta, for `./fxpc variant display`), KTX-Software 4.4.2 (`toolchain/ktx-4.4.2/bin`, needs
  `LD_LIBRARY_PATH=toolchain/ktx-4.4.2/lib`) and a Python venv `toolchain/pyenv/` (texture2ddecoder,
  numpy, Pillow). nacelle-sim approved installing needed tools there (2026-10-07); ask first for anything heavy.
  FBW's BC5 normal maps are **signed**: see `docs/50` §6.
- Cockpit display font replacement: **B612** (OFL 1.1, `docs/10` §3).
- **Airbus cockpit references** (nacelle-sim; all in the gitignored `fcom/`): never commit, ship or quote
  them at length; cite by section and page. Bulk reading goes to agy.

  | Source (cite as) | File | Text | Notes |
  |---|---|---|---|
  | **QTR** FCOM, Qatar Airways, issue 29 JUN 17, 6,860 A5 pages | `fcom/A380 FCOM (QTR).pdf` | `fcom/text/`, `fcom/index/`, figures `fcom/figs/` | primary; GP7200 fleet. Plain `p2599` means QTR |
  | **KAL** FCOM, Korean Air, revision 03 NOV 11, 7,156 pages | `fcom/Airbus A380 FCOM(KAL).pdf` | `fcom/kal/text/`, `fcom/kal/index/`, `fcom/kal/figs/` | GP7200 fleet; DSC-70-90 values match QTR's. Cite `KAL p4106` |
  | **BRIEF**: Flight Deck and Systems Briefing for Pilots, STL 945.1380/05 Issue 02, March 2006, 303 slides | `fcom/A380 Briefing For Pilots.pdf` | OCR (tesseract): `fcom/brief/text/`, slide images `fcom/brief/pages/`, index `fcom/brief/index/` (ATA chapters) | the whole cockpit explained, both engines (Trent 900 ENG SD page: p294); written before entry into service (2007), so a difference from the FCOMs may be an early standard. No text layer: OCR may misread, check the slide image. Cite `BRIEF p294` |

  Text is one file per PDF page (`pNNNN.txt`; BRIEF `pNNN.txt`). Rebuild: `FCOM_ROOT=fcom/kal python3 -I fcom/tools/fcom_index.py`
  (index), `fcom/tools/brief_ocr.sh` then `python3 -I fcom/tools/brief_index.py` (BRIEF). Search all three:
  `python3 -I fcom/tools/find.py PATTERN`.
- Upstream clone: `/mnt/data/fxpc/fbw-aircraft` (depth 1, with submodules), main `0a808f0`,
  large-files `5f07408`. `fbw-a380x/src/base` is 100 MB; `large-files/fbw-a380x/src/base` is 5.3 GB.
- `helpful-repos/` (gitignored): msfs2blend, msfs-avionics-mirror, XPlane2Blender.
  msfs-avionics-mirror has a restricted license, so clean-room rules apply: read only what a brief
  allows.
- `xplane-sdk/` (gitignored): X-Plane plugin SDK **4.3.0** (BSD-style license; requires X-Plane
  12.4.0+). Its `README.txt` holds the release notes for every SDK version.
- agy's permission rules live in `~/.gemini/antigravity-cli/settings.json`, which is global and
  outside this repo; changes need nacelle-sim's OK. What was added, and why: `orchestration/PROTOCOL.md`,
  section "agy permissions".

## Working conventions

- **Claude may run shell commands within this project's scope** (nacelle-sim, 2026-10-07). That scope is
  this repo, the upstream clone, `helpful-repos/`, the X-Plane install (read-only), agy runs, git, and
  `gh` for this repo. Say briefly what each command does and why.
- **Ask first** before anything outside that scope, anything slow or large, installs, and any
  outward-facing action not already agreed (for example making the repo public).
- **Commands for nacelle-sim to run themselves** need what each does, the cwd, why, and the expected time and
  output. Make the ordering explicit and mark which commands are independent.
- **fish gotchas** (for commands nacelle-sim runs):
  - quote globs (`'*.xml'`)
  - no heredocs; use `bash -c` or an editor
  - `&&` works
  - quote names with parentheses (`'files(2)'`)
  - pass a multi-line argument with `(cat f | string collect)`
- **Commits:** small and descriptive, ending with the Co-Authored-By trailer. Never commit upstream
  or third-party content.

## Repo layout

```
fxpc/
  CLAUDE.md
  docs/            new docs (00, 10, … 60, sources.md) and archive/ (pre-revamp)
  orchestration/   Claude↔agy loop: PROTOCOL, LEDGER, tasks, reports, reviews (logs/ ignored)
  fxpc             factory launcher (uses toolchain/pyenv)
  tools/fxpc/      the factory: upstream, ingest/classify, parts, msfs_gltf, models, obj8, textures, preview,
                   systems (+ scenarios/, xplm_host.c for the gate)
  bridge/          our Rust XPLM plugin running FBW's A380 systems crates (GPLv3; built by ./fxpc systems)
  displays/        our display code; proving/ holds the M1 Panel Graphics + CEF test (XLua 2.0)
  overlays/        versioned factory inputs: classes.toml (docs/10 as rules), models.toml (skip rules, …),
                   mapping.toml (glue), systems.toml (A:var → dataref mapping for the systems bridge)
  blender/         empty; whether it is needed is decided in docs/50–60
  out/             build output (ignored)
ignored: fbw-aircraft/, upstream (symlink), helpful-repos/, xplane-sdk/, Other-A380-Conversion/ (Vihaan's port, reference
only), fxpc-context/ (stale copy), orchestration/logs/
```

## Factory

```
./fxpc build    # ingest + classify + systems + models + assemble + preview (default parts: overlays/models.toml)
./fxpc ingest | classify | systems | models [--parts GLOB] [--no-textures] [--only-nodes IDS] | assemble | preview
./fxpc check    # static readiness gate (docs/60 §10); sim testing starts only when it prints READY
./fxpc shot tools/fxpc/shot/scripts/<script>.txt [--folder FXPC_A380X_DISPLAY]
                # Claude's own sim check: X-Plane windowed at UT43 (grass strip), scripted camera,
                # datarefs and screenshots -> out/simshots/<stamp>/ (tools/fxpc/shot/, ~1.5 min)
python -m fxpc.shot.rays OBJDIR EYE TARGET   # ray-cast what lies in front of a surface (PYTHONPATH=tools)
./fxpc bench    # display bench, no X-Plane: http://127.0.0.1:8380/ draws the native displays with the plugin's
                # code from manual inputs or FBW's systems (presets bridge/bench/bench.toml), FCOM overlay,
                # click notes -> out/bench/notes/ (JSON + frame SVG)
./fxpc bench render DISPLAY OUT.png [--set K=V | --systems --action NAME --run S --sim REF=V --lvar N=V ...]
                # one frame (the page's "copy render command" gives the args for what it shows)
./fxpc bench golden --save NAME | --compare NAME
                # the frames in bridge/bench/golden.toml -> out/bench/golden/NAME/; compare = byte-identical
```
Pipeline modules: `systems.py` (FBW's Rust systems → `fxpc_systems` plugin; owns 1,889 L:vars,
docs/60 §9.2) → `behaviour.py` (FBW template expansion) → `templates.py` (one rule per template;
`FBW_Push_Toggle` so far) → `glue.py` + `rpn.py` (XLua datarefs/commands; RPN→Lua; finds the
systems' L:vars, creates the rest) → `models.py` (LODs, ANIM, light levels, click object) →
`lights.py` (exterior LIGHT_PARAMs) → `assemble.py` (also installs the plugin).
Default parts (no `--parts`): `overlays/models.toml [build]` (fuselage, wings, gear, cockpit).
The `.acf` is an A330-based **test shell** (local only) until a Plane Maker base exists in
`overlays/base.acf`.
Defaults: upstream = `$FBW_UPSTREAM` or `./fbw-aircraft`; output `out/`: `work/` (manifest, classes),
`FXPC_A380X/objects/` (OBJ8 + PNG), `reports/` (models coverage), `preview/` (renders of the output).
Fix conversions in `overlays/` or the factory code, never in `out/`.

Measured while building it (2026-10-08; details in the module docstrings):
- **Package merge:** FBW's build copies the source tree, then large-files over it; on a clash the
  large-files copy wins (`igniter.config.mjs:143-145`). The resolver does the same.
- **Axes:** glTF +X = aircraft left, +Y up, +Z forward → X-Plane (−x, y, −z). Left verified against
  Laminar's red nav light at −X.
- **Winding (2026-10-11):** FBW's MSFS glTF already has X-Plane's front faces (winding normal against
  the vertex normal: 479,657 of 479,814 cockpit triangles; every Laminar object 100%), unlike the glTF
  spec. Only mirrored nodes are reversed. Runs 3-8 reversed everything: screens, pushbutton faces and
  decals were culled from the front. Gate `winding`.
- **Assembly:** all parts hang off attach nodes with no transform → one shared origin.
- **Skins:** 12 stabiliser primitives store vertices in the frame of an ancestor (`Bone`), not world
  space as glTF requires; the reader detects this per primitive [inferred rule, reported].
  `WEIGHTS_0` is sometimes SCALAR; a joint index equal to the joint count occurs (→ node transform).
- **Behaviour XML:** most FBW behaviour files *define* templates the main file uses; template
  parameters are inherited by nested templates [inferred]. Cockpit: 1,805 leaf uses after expansion.
- **Glass:** transparency is in `baseColorFactor` alpha (windshield 0.10); it is baked into the albedo.
- **LODs:** MSFS `minSize` = % of screen height of the bounding sphere [sourced]; FBW's 1 km bounds
  helpers make exterior spheres 707 m.
- **Materials:** COMP = glTF metal-rough (G rough, B metal); NORM is DirectX (`ASOBO_normal_map_convention`).
  X-Plane MAT = R metal, G gloss [inferred from Laminar A330]. Normal maps keep FBW's green channel
  (sim run 5 A/B: the flipped maps looked mangled; judged on inside-out geometry, so re-check with
  `./fxpc shot` [unverified]). `GLOBAL_specular 1` only with a normal map (Laminar).
- **XLua 1.5:** a script runs in a namespace whose `parent` is the master `_G` (`init.lua`
  `create_namespace`): never write datarefs through `_G[...]` (run 6 lost every flight-file value);
  the gate's LuaJIT stub does not model the namespace.
  It also turns a global table into a proxy that `pairs`/`ipairs`/`#` cannot walk (run 7): keep tables local.
- **Glass objects (2026-10-11):** "only objects tagged as glass will be drawn as properly translucent"
  (Plane Maker Manual.html:3330): translucent batches go to `_GLASS` (BLEND_GLASS, flags 8195/8194) or
  `_DECAL` (flags 3/2) objects, as Laminar does; they also go last in the `.acf`. Every lit object
  starts with `GLOBAL_cockpit_lit`, as all of Laminar's do. Overrides must not make a BLEND material
  opaque (gate `overrides`: "SCREEN_*" once turned the screens' backlight into a black sheet).
- **Plugin devices (2026-10-11):** XPLMCreateAvionicsEx devices draw on 3D screens (`ATTR_cockpit_device`,
  flags 13 or 5 both work); X-Plane saves a device's popup state in Output/preferences/Miscellaneous.prf.
- **Click zones (2026-10-11):** a control's zone is every mesh under its node plus its `<NODE_ID>_SEQn`
  lamp legends. FBW's pushbutton node is only frame and rim, so copying its own mesh left a hole over the
  face (run 10: clicks landed only on the rim, "left of the button"). Every click batch states its own
  `ATTR_manip`. X-Plane draws click regions with `sim/graphics/misc/show_panel_click_spots`
  (`shot/scripts/click_spots.txt`). X-Plane saves that flag on quit (`_show_hotspots` in
  `Output/preferences/X-Plane.prf`), so a shot script must set it back to 0 before `quit`. Gate `clicks`.
- **DDS:** X-Plane reads DDS in KTX2's row order (run 6); FBW's BC3 albedos rewrap with no flip.
- **Native displays (2026-10-13):** drawn in the systems plugin (`bridge/src/pfd/`, one file per FCOM
  section, on `draw.rs`'s Canvas and `Shapes`; `pg.rs` = Panel Graphics, declared from the XPLM 440 headers in XLua's repo,
  `xplane-sdk/xlua-master-headers/`). Panel Graphics: convex polygons only; no scissor/stencil setup
  while a rotation is active (clip the sphere with a stencil mask recorded first). The captain PFD
  (`fxpc_pfd_capt`, 768 x 1024) is rebuilt from the FCOM: geometry and colours measured on its
  figures (`fcom/figs/`, rendered with `pdftoppm`); FBW's code is never translated (values only, `docs/10` §2). FBW's IR needs 28 s of
  attitude initialisation after NAV (2 s in its preset quick mode). Shot tests tilt the parked aircraft
  with `override_planepath`; releasing it after a tilt crashes the flight. Systems → display decoding
  lives in `displays/` (one file per display, e.g. `PfdCapt`), shared by the plugin and the bench
  (`bin/display_bench/`). **Device table (2026-10-20):** each display is a `cds::Unit` listed in
  `cds::units`; the plugin creates one device per unit (refcon = index, one draw callback); shared
  palette and `Flag` in `cds/`. The gate counts calls per device; a scenario's `[devices.<id>]` sets
  minimums; a created `fxpc_` device that no `[[screen]]` binds fails. Refactors of shared display code
  must keep `./fxpc bench golden --compare stage4-elec-bat-fcu` identical (80 frames, saved 2026-11-04: PFD, EWD,
  SD with the APU and ELEC AC pages, BAT, FCU EFIS CP windows; `stage3-apu` holds the 61 before ELEC AC, BAT and
  FCU, `stage2-sd` those without the APU page, `stage1-ewd` PFD and EWD, `pre-stage0` the PFD alone; frames added
  later report as NEW). Golden sets live in `out/` (not committed): rebuild one from its commit if `out/` is
  lost. **Before `./fxpc assemble` and the gate, run `./fxpc models` on the default parts:** a `--parts` run
  regenerates the XLua glue from those parts only (2026-11-04: the gear scenario then failed). The bench's SVG
  matches the sim in geometry and text size (`XPLMFontDrawString` size = SVG em size: a pitch label is
  26 x 18 px in both); only rasterisation and cockpit brightness/glass need the sim (nacelle-sim's runs).
- **MAT:** glTF's metallicFactor/roughnessFactor are baked in (glass has metallicFactor 0).
- **Animations:** rotation keys come from quaternions and are unwrapped along glTF's short path
  (matrix axes are noise at 180°: run 5's tipped-over knobs). **Texture budget:** X-Plane had ~2 GB
  for textures in run 5; the gate holds loaded texels to Laminar's A330 (~1.5 G), max edge 2048.

## Key measured facts (details in `docs/archive/01` and `04`)

- **Cockpit model** `A380_COCKPIT_LOD00.gltf`:
  - 4,205 nodes, **1,040 named animations**, 2.87M triangles
  - 72 base-colour textures (229 KTX2 images, 2.4 GB)
  - its `.bin` is split on disk into `.part01` and `.part02`
  - exported with Asobo MSFS2024 Blender I/O 6.4.4; requires `MSFT_texture_dds`; ~15 `ASOBO_*`
    extensions
- **Shared buffers:** some primitives share vertex/index buffers; `extras.ASOBO_primitive` gives each
  its slice (`StartIndex`, `PrimitiveCount` triangles, `BaseVertexIndex`, `VertexCount`), like a D3D
  DrawIndexed call (cockpit LOD00: 9 of 3,558 primitives). Ignoring it draws the whole buffer.
- **Rest pose:** gear is retracted in the glTF rest pose; the factory poses it via `ASOBO_GT_Anim`.
- **Vertex data:** MSFS packs it off-spec. Normals are int8 (divide by 127), UVs and colours are
  float16 stored in integer fields, and strides are interleaved.
- **Behaviour XML:**
  - almost all `UseTemplate` calls (1 raw `<Animation>`)
  - 484 distinct L:vars, mostly `A32NX_`-prefixed even in the A380X
  - the XML↔glTF name join holds for animating buttons, but ~40% of `NODE_ID`s name no node: skip
    and report them
- **Pushbutton lamps** follow one formula, so converting lamps is one derived-variable template.
- **X-Plane:**
  - one texture set per OBJ
  - clicks only in the single interior cockpit object
  - invisible (`ATTR_draw_disable`) click zones are standard
  - cockpit controls bind to **commands**
  - no scale animation
- **Displays** (MSFS HTML/JS instruments) are probably the hardest part of the port. 10 of the 16
  A380X instruments use msfs-sdk's FSComponent framework (`fbw-a380x/mach.config.js:30-48`).
