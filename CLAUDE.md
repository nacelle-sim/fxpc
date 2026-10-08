# FXPC — FlyByWire A380X → X-Plane 12 (objects & animations lane)

FXPC (F.B.W.X-Plane.Conversion) ports FlyByWire's open-source **A380X** (`fbw-a380x` in
https://github.com/flybywiresim/aircraft) from MSFS to X-Plane 12, as part of a wider goal of a
full FBW aircraft family in X-Plane. This repo is the **objects/animations lane**, owned by Yosh.

Yosh's core idea: don't hand-port ~1,000 repetitive cockpit animations. **Build converter tooling**
that reads the MSFS glTF + XML behaviors and emits X-Plane OBJ8.

Status as of 2026-09-20: upstream measurements done, X-Plane target researched, **no code written yet**.
**Decided:** a Python converter writes OBJ8 text directly — *no Blender in the pipeline* (it may be
installed once as an oracle/viewer only). Next step is the Phase 1 test harness, then one overhead
pushbutton end to end. See `docs/05-converter-plan.md`.

## Lanes

| Lane | Owner | Scope |
|---|---|---|
| Objects, materials, animations, manipulators, lamp bindings | Yosh (this repo) | glTF → OBJ8, converter tooling |
| Systems translation layer (MSFS L:var → X-Plane dataref) | Another developer | Already loaded FBW systems into X-Plane; details not yet known to us |
| `.acf` / flight model (Plane Maker), cockpit displays (PFD/ND/ECAM/MFD), sound (Wwise → FMOD), liveries | **Unowned — needs an owner** | X-Plane will not load the aircraft without an `.acf` |

The systems dev's variable mapping is the contract between lanes: see `map/lvar_map.example.yaml`.

## Read these first

1. `docs/00-project-charter.md` — scope, roles, toolchain, licensing, repo layout
2. `docs/01-upstream-findings.md` — measured facts about the FBW repo (with the commands used)
3. `docs/02-conversion-design.md` — how MSFS constructs map to X-Plane (its Blender-era slice plan is
   superseded by `05`)
4. `docs/03-open-questions-and-next-steps.md` — commands run, open questions, unverified assumptions
5. `docs/04-xplane-target.md` — what X-Plane needs: OBJ8 facts and how Laminar's own aircraft are built
6. `docs/05-converter-plan.md` — **the current plan**: decision, architecture, pipeline, phases, risks

Docs label claims as **[measured]** (seen in real output), **[inferred]** (reasoned, not confirmed) or
**[unverified]** (needs checking). Keep that discipline when you add to them.

## Ground rules

- **Upstream is read-only.** Never edit or commit files from the FBW clone. Tools read it via the
  `FBW_UPSTREAM` env var (default `/mnt/data/fxpc/fbw-aircraft`). Do not copy upstream assets into
  this repo (5.3 GB, and CC BY-NC 4.0 — see charter).
- **Convert semantically.** The FBW templates (`FBW_Push_Toggle` etc.) wrap ASOBO SDK templates whose
  internals are not in the repo. Read the template *parameters* and generate the X-Plane equivalent
  from what they mean. Do not try to interpret the expanded MSFS behavior.
- **Verify before scaling.** Check every OBJ8 construct against the spec *and* against X-Plane's own
  shipped aircraft (`/mnt/data/X-Plane 12/Aircraft/Laminar Research/` — the A330-300 is an airliner
  cockpit built the way we need). Convert one button, read its OBJ8 text line by line and test it in
  the sim before generating hundreds.
- **Flag guesses.** Don't present an inference as a fact.

## Environment

- Fedora Linux 44 (KDE Plasma), **fish 4.6.0**
- Upstream clone: `/mnt/data/fxpc/fbw-aircraft` (`git clone --depth 1 --recurse-submodules --shallow-submodules`)
  - `fbw-a380x/src/base` = 100 MB; `large-files/fbw-a380x/src/base` = 5.3 GB (models/textures)
- X-Plane 12 install: `/mnt/data/X-Plane 12/` [confirmed 2026-09-20] — also our OBJ8 reference library
- Toolchain: **Python 3.14** with Pillow and numpy (both present); ImageMagick available. A KTX2
  transcoder is still needed. **Blender is not part of the pipeline**; if installed it is 4.5 LTS +
  XPlane2Blender 4.4.0, used only as an oracle/viewer.

## Working conventions

Yosh's standing preference (set in claude.ai chat): he runs shell commands himself as long as each is
thoroughly explained. In Claude Code, default to the spirit of that:

- For every command say **what it does, where to run it (cwd), and why**.
- Make ordering explicit ("run B only after A finishes"). Mark independent commands as independent.
- Ask before running anything slow, large, or writing outside this repo.
- After a command, ask him to paste the output when you need it. (He can relax this in Claude Code.)
- **fish gotchas:** quote globs (`--include='*.xml'`, `-name '*.gltf'`) or fish errors on no-match;
  no heredocs (`<<EOF`) — write files with editor tools or `bash -c`; `&&` works.

## Planned repo layout

```
fxpc/
  CLAUDE.md
  docs/
  map/lvar_map.yaml     L:var -> dataref contract (shared with the systems dev)
  tools/                bpy converter scripts + XML template parsers
  blender/              .blend files with XPlane2Blender export roots
  out/                  exported OBJ8s/textures (gitignored)
  upstream -> /mnt/data/fxpc/fbw-aircraft   (symlink, gitignored)
```

## Key facts to keep in mind (details in docs)

- Cockpit glTF (`A380_COCKPIT_LOD00.gltf`): 4,205 nodes, **1,040 named animations**; keyframes live in
  the glTF, and the XML behaviors reference them by `NODE_ID`/`ANIM_NAME`. The name join is confirmed
  for animating button templates, but ~40% of XML `NODE_ID`s name no node at all — skip and report.
- Its buffer is **split on disk** (`.bin.part01` + `.part02`); the `.bin` the glTF names doesn't exist.
- It is **2.87M triangles** with **72 base-colour textures** (229 KTX2 images, 2.4 GB) — both far beyond
  a normal X-Plane cockpit, so reduction and texture conversion are real work.
- X-Plane rules that shape the output: one texture set per OBJ; clicks only in the single interior
  cockpit object; invisible (`ATTR_draw_disable`) click zones are standard practice; cockpit controls are
  bound to **commands**, not datarefs; there is no scale animation.
- XML behaviors are almost pure `UseTemplate` calls (only 1 raw `<Animation` block). 484 distinct L:vars.
- Most L:vars seen are `A32NX_`-prefixed even in the A380X, so the map cannot key on aircraft prefix.
- Pushbutton lamps follow one formula, so lamp conversion is one derived-variable template, not
  hundreds of custom expressions.
- Displays (HTML/React instruments rendered to textures in MSFS) are likely the hardest item in the
  whole port and have no owner yet.
