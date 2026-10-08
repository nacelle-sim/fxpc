# Review 003c — XPlane2Blender

## Revision 1 + resumed conversation (2026-10-07 ~22:20–22:35, gemini-3.1-pro-high)

**Verdict: accepted, with one correction.** The first run (conversation
`4adeb70f-eba3-46bd-9699-ba1711c7c343`, 314 s, 397k tokens) read the code but never updated the report
(a breach of rule 14), then hit a denied command. Resuming the same conversation with "write the
report now, no new shell commands" produced the full report. **Resume-to-write is a good recovery
pattern.**

| Claim | Check by Claude | Result |
|---|---|---|
| `bl_info` version 4.5.0, minimum Blender 2.80.0 (`__init__.py:25-26`) | `sed -n 20,30p` | ✓ |
| Export operator `export.xplane_obj` (`xplane_export.py:38`) | `bl_idname` at line 38 | ✓ |
| Property groups attached to `bpy.types.{Collection,Scene,Object,Bone,Material}.xplane` (`xplane_props.py:2646-2671`) | `sed` | ✓ **XPlane2Blender is scriptable from bpy** |
| `manip.command` property (`xplane_props.py:862`) | `rg` | ✓ |
| Root-bone scale warning comment (`xplane_bone.py:420`) | `sed -n 420p` | ✓ |
| No experimental importer in this clone | no `*import*` files in `io_xplane2blender/` | ✓ |
| Community step 1 "can't tell" | `README.md:21-25` gives exactly these steps | ✗ → corrected to "correct" |

Open: the latest GitHub release's stated Blender pairing (the web fetch was denied). From `gh` on
2026-10-07, the "Latest" release is v4.4.0-rc-1 (`docs/sources.md`).

### Second spot-check pass (while writing docs/50)

agy's line numbers drift. Corrections, applied in docs/50:
- headless tests: `tests.py:198,211`, not `:140-150`;
- `NORMAL_METALNESS`: written at `xplane_header.py:103-104,136`, not `:430` (the v1200 requirement is
  unverified);
- `isExportableRoot`: `xplane_props.py:2180`, not `:2178`.

The facts stand; only the line numbers were off. docs/ always cite Claude-verified lines.
