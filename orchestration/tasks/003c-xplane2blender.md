# 003c — Helpful repo: XPlane2Blender

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 10–20 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/003c-xplane2blender.md` |

## Goal

Establish what XPlane2Blender can and cannot do for this project, from its source and docs:
- its version and Blender pairing;
- its X-Plane 12 export features;
- whether its settings can be driven from Python (`bpy`);
- its experimental importer;
- how it handles object transforms.

Also check a set of community instructions nacelle-sim collected (question 6). Facts with citations;
verdicts marked [inferred].

## Inputs

- `helpful-repos/XPlane2Blender/`: the whole repo (`io_xplane2blender/`, `README.md`, `LICENSE`,
  `tests/`, `tests.py`, `mkbuild.py`).
- Git facts recorded by Claude on 2026-10-07 (agy runs no git; cite these as "brief 003c"):
  - HEAD `ee03ed6a96601199d7bccf3d65fb1378664e828e` (2026-05-27, "Start 4.5.0 development"), a
    development commit, not a release. `git describe` gives `v4.4.0-rc-1-3-gee03ed6a`.
  - 1,581 commits since 2010-08-10, 16 of them since 2024-10-07 (full clone).
  - Newest tags: v4.4.0-rc-1 (2025-07-01), v4.3.3-rc-1 (2024-07-22), v4.3.3-beta-3 (2024-06-24),
    v4.2.0-rc.3 (2023-02-25), v4.2.0-rc.2 (2022-04-15), v4.1.0-rc.1 (2022-03-16), v4.2.0-rc.1
    (2022-01-14), v4.1.0-beta.2 (2022-01-06), v4.2.0-alpha.1 (2021-11-03). There is **no**
    `v4.4.0` tag in the clone, although old notes cite a 4.4.0 release
    (`docs/archive/01-upstream-findings.md:370-372`). Check the GitHub releases page.
  - Commits since v4.4.0-rc-1: `0b35adf0` 2025-02-14 "Fixed AttributeError when exporting object
    with draped normal map decals."; `295c894c` 2025-07-01 "Merge pull request #745 from
    Connor-Russell/Draped-Normal-Decal-Fix"; `ee03ed6a` 2026-05-27 "Start 4.5.0 development".
- Web, if reachable: https://github.com/X-Plane/XPlane2Blender/releases (release notes, Blender
  requirements) and https://xp2b-docs.gitbook.io/xplane2blender-docs (manual).
- For X-Plane facts: `docs/archive/04-xplane-target.md` (measured from X-Plane's own aircraft). If
  that path does not exist, try `docs/04-xplane-target.md`.

## Exclusions

- Do not install or run Blender or the test suite.
- No recommendations about this project's pipeline. Claude decides that in docs/50 and docs/60.

## Questions

1. **Identity:** `bl_info` (version, minimum Blender) with path:line, compared with the tags above;
   the latest GitHub release and its Blender requirement (release-notes URL, fetched last per
   rule 13); the license.
2. **X-Plane 12 export features.** For each one, give where it is implemented: the path:line of the
   property definition and of the code that writes the OBJ8 directive.
   - animations: `ANIM_*`, dataref keyframes, show/hide, loops
   - manipulators: list every `ATTR_manip_*` type supported
   - `ATTR_light_level`
   - `ATTR_cockpit_device` and cockpit regions
   - `ATTR_draw_disable`
   - LODs (`ATTR_LOD`)
   - materials and PBR: `NORMAL_METALNESS`, `TEXTURE_MAP`, `GLOBAL_specular`, decals
   - lights
   - wheel empties
   - texture settings: how the one-texture-set-per-OBJ rule is enforced
3. **Scriptability from Python:**
   - where the X-Plane properties are registered: the `bpy.props` / `PropertyGroup` classes and the
     `bpy.types.*` they attach to, with path:line;
   - the attribute path a script would set for (a) a dataref keyframe animation, (b) a manipulator
     type and its command, (c) a light-level animation, (d) an export root/collection and its OBJ file
     name;
   - whether an export can be triggered from a script (the operator id, with path:line);
   - whether `tests/` or `tests.py` drive the export headlessly (evidence).
4. **Experimental importer:** is importer code present in this clone (path)? What does it read, and
   what status and limitations does it state?
5. **Transforms:** how the exporter handles object location, rotation and scale for (a) static meshes
   and (b) animated objects or bones, and any warnings or errors it raises about unapplied scale or
   rotation (path:line).
6. **Community steps.** For each step below, give a verdict (correct / partly correct / wrong /
   can't tell) and the evidence (path:line or URL):
   1. "Download the compatible release of XPlane2Blender, install the .zip via Blender Preferences
      (do not unzip it first), enable the add-on, and restart Blender."
   2. "Apply all object scale and rotation (Ctrl+A → Apply All Transforms)." Also: is this right for
      animated parts?
   3. "Ensure proper UV-mapping and materials setup. For PBR materials, configure your normal and
      metalness settings in the X-Plane material panels."
   4. "Group your mesh parts into a dedicated collection or parent them to an empty meant for export."
   5. "In the Scene or Object properties tab, designate the collection/object as an X-Plane exportable
      target and name your .obj file."
   6. "Export the model directly as an X-Plane OBJ8 file into your target project directory."
   7. "For aircraft, import and attach the .obj via Plane Maker (under misc objects)." Answer only
      from sources you can cite (repo docs or developer.x-plane.com); otherwise "can't tell".
   8. "X-Plane to Blender: XPlane2Blender", i.e. is XPlane2Blender an X-Plane → Blender tool?

## Output schema

~~~markdown
# 003c — XPlane2Blender

Brief: 003c rev 1 · Model: … · Date: … · Repo HEAD: <sha> · Nearest tag: …

## 1. Identity
| Field | Value | Citation |
|---|---|---|

## 2. X-Plane 12 export features
| Feature | Supported? | Property (path:line) | Writer (path:line) | Notes |
|---|---|---|---|---|

## 3. Scriptability
| Task | Attribute path or operator | Citation |
|---|---|---|

## 4. Experimental importer

## 5. Transforms

## 6. Community steps
| # | Step (short) | Verdict | Correct version or caveat | Evidence |
|---|---|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Section 3 gives concrete attribute paths with path:line, or says plainly that they could not be
  found.
- Section 6 has a verdict and evidence for all 8 steps ("can't tell" is fine with a reason).
- Differences between HEAD and the latest release are noted wherever they affect an answer.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
