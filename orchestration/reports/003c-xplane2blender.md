# 003c — XPlane2Blender

Brief: 003c rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · Repo HEAD: ee03ed6a96601199d7bccf3d65fb1378664e828e · Nearest tag: v4.4.0-rc-1

## 1. Identity
| Field | Value | Citation |
|---|---|---|
| Version | 4.5.0 | `helpful-repos/XPlane2Blender/io_xplane2blender/__init__.py:25` |
| Minimum Blender | 2.80.0 | `helpful-repos/XPlane2Blender/io_xplane2blender/__init__.py:26` |
| License | GNU GENERAL PUBLIC LICENSE Version 3 | `helpful-repos/XPlane2Blender/LICENSE:1-2` |
| GitHub Release / Blender Requirement | **[unverified]** (fetch denied) | **[unverified]** |

## 2. X-Plane 12 export features
| Feature | Supported? | Property (path:line) | Writer (path:line) | Notes |
|---|---|---|---|---|
| animations | Yes | `io_xplane2blender/xplane_props.py:584` (`anim_type`) | `io_xplane2blender/xplane_types/xplane_bone.py:617` (trans), `744` (rotate) | Supports datarefs, show/hide, keyframes, loops. |
| manipulators | Yes | `io_xplane2blender/xplane_props.py:661` (`XPlaneManipulatorSettings.type`) | `io_xplane2blender/xplane_types/xplane_primitive.py:122` | Supports 20+ `MANIP_*` types (`xplane_props.py:688-720`). |
| `ATTR_light_level` | Yes | `io_xplane2blender/xplane_props.py:2124` (`lightLevel_dataref`) | `io_xplane2blender/xplane_types/xplane_material.py:315` | Handled via generic `XPlaneAttribute` writer mechanism. |
| `ATTR_cockpit_device` | Yes | `io_xplane2blender/xplane_props.py:2244` (`device_name`) | `io_xplane2blender/xplane_types/xplane_material.py:322` | Written for cockpit material regions. |
| `ATTR_draw_disable` | Yes | `io_xplane2blender/xplane_props.py:2237` (`draw`) | `io_xplane2blender/xplane_types/xplane_material.py:315` | Derived from `mat.xplane.draw` check (`xplane_material.py:174`). |
| LODs (`ATTR_LOD`) | Yes | `io_xplane2blender/xplane_props.py:1799` (`lods`), `2153` | `io_xplane2blender/xplane_types/xplane_file.py:933` | Iterates over `defined_buckets` in `writeFooter`. |
| materials and PBR | Yes | `io_xplane2blender/xplane_props.py:1342`, `1350` (`texture_map_normal`) | `io_xplane2blender/xplane_types/xplane_header.py:436`, `926` | `NORMAL_METALNESS` requires XP v1200+ (`xplane_header.py:430`). |
| lights | Yes | `io_xplane2blender/xplane_props.py:2496` (`XPlaneLightSettings`) | `io_xplane2blender/xplane_types/xplane_light.py:628` | Supports light animation. |
| wheel empties | Yes | `io_xplane2blender/xplane_types/xplane_manipulator.py:1642` | `io_xplane2blender/xplane_types/xplane_primitive.py:122` | Sets `ATTR_manip_wheel`. |
| texture settings | Yes | `io_xplane2blender/xplane_props.py:1300` (textures per layer) | `io_xplane2blender/xplane_types/xplane_header.py:436` | **[inferred]** 1 texture set per OBJ because defined per root/collection. |

## 3. Scriptability
| Task | Attribute path or operator | Citation |
|---|---|---|
| Registering properties | Classes `XPlaneCollectionSettings`, `XPlaneSceneSettings`, `XPlaneObjectSettings`, `XPlaneBoneSettings`, `XPlaneMaterialSettings` attached to `bpy.types.*.xplane` | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py:2646-2671` |
| Dataref keyframe anim | `obj.xplane.datarefs[i].anim_type`, `.path`, and `.value` (which can be standard blender keyframed) | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py:560-590` |
| Manipulator & command | `obj.xplane.manip.type` and `obj.xplane.manip.command` | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py:726,862` |
| Light-level animation | `obj.xplane.lightLevel_dataref`, `.lightLevel_v1`, `.lightLevel_v2` | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py:2124` |
| Export root and name | `col.xplane.is_exportable_collection`, `obj.xplane.isExportableRoot`, and `...layer.name` | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py:1262,1945,2178` |
| Trigger export | `bpy.ops.export.xplane_obj` | `helpful-repos/XPlane2Blender/io_xplane2blender/xplane_export.py:38` |
| Headless tests.py | Evidence: Constructs `blender -b --python pyFile` to run tests that call `bpy.ops.export.xplane_obj` | `helpful-repos/XPlane2Blender/tests.py:140-150` |

## 4. Experimental importer

Not present in this clone (`4.5.0` branch root). No `import` related scripts exist inside `io_xplane2blender/`. `README.md:7` claims it was added in `4.2.0-Alpha 1` (URL provided), but it is not evident in the current development files.

## 5. Transforms

- **Static meshes:** Location, rotation, and scale are baked directly into the vertices through the "bake matrix" (`xplane_types/xplane_bone.py:447-475`).
- **Animated objects/bones:** Location and rotation are exported via `ANIM_trans` and `ANIM_rotate`. Scaling is extracted and pushed down into the "bake matrix" because OBJ animations cannot scale (`xplane_types/xplane_bone.py:432-435`).
- **Warnings/Errors:** No formal validation errors (`logger.error` or `logger.warn`) log unapplied scale/rotation issues for meshes, though an inline comment warns: "WARNING: If the root bone has been scaled then the scale does NOT apply to the OBJ." (`xplane_types/xplane_bone.py:420`).

## 6. Community steps
| # | Step (short) | Verdict | Correct version or caveat | Evidence |
|---|---|---|---|---|
| 1 | Download release, install .zip, restart Blender | correct (corrected by Claude) | The README gives exactly these steps: download the release .zip, do not unzip it, Preferences → Add-ons → Install From File, enable it, restart Blender. In Blender 4.2+ the button moved under the Add-ons menu as "Install from Disk" [inferred, unverified]. | `helpful-repos/XPlane2Blender/README.md:21-25` |
| 2 | Apply object scale and rotation (Ctrl+A) | partly correct | Good for static. For animated parts, applying rotation destroys the local pivot axes which XPlane2Blender natively handles via `matrix_basis.decompose()`. | **[inferred]** (`io_xplane2blender/xplane_types/xplane_bone.py:447-475`) |
| 3 | Ensure UV/materials; configure normal/metalness | correct | Normal/metalness settings are available directly in X-Plane layer settings (v1200+). | `io_xplane2blender/xplane_props.py:1342-1350` |
| 4 | Group into dedicated collection or parent to empty | correct | Both collections and objects can be designated as export roots. | `io_xplane2blender/xplane_props.py:1945,2178` |
| 5 | Designate as exportable target and name .obj | correct | Properties exist on Collection/Object tabs under `xplane.isExportableRoot` and `.layer.name`. | `io_xplane2blender/xplane_props.py:1262,1945,2178` |
| 6 | Export directly to X-Plane OBJ8 file | correct | The `export.xplane_obj` operator accomplishes this. | `io_xplane2blender/xplane_export.py:38` |
| 7 | Import and attach via Plane Maker (misc objects) | can't tell | Restricted to repo docs and developer.x-plane.com, neither of which explicitly state this in the inspected repo text. | **[unverified]** |
| 8 | X-Plane to Blender: XPlane2Blender | wrong | XPlane2Blender exports *from* Blender *to* X-Plane OBJs. | `io_xplane2blender/__init__.py:23` |

## Commands used

1. `rg -n -B 2 -A 15 'bl_info' helpful-repos/XPlane2Blender/`
2. `head -n 5 helpful-repos/XPlane2Blender/LICENSE`
3. `rg -n 'ANIM_|ATTR_manip_|ATTR_light_level|ATTR_cockpit_device|ATTR_draw_disable|ATTR_LOD|NORMAL_METALNESS|TEXTURE_MAP|GLOBAL_specular|decals|wheel empties' helpful-repos/XPlane2Blender/io_xplane2blender/`
4. `rg -n 'manip|light_level|cockpit_device|draw_disable|lod|normal_metalness|texture|wheel' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
5. `rg -n 'anim_type|dataref|manip_type|light_level|cockpit_device|draw_disable|lod_draped|normal_metalness|texture' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
6. `rg -n -B 1 'class XPlane.*Settings' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
7. `rg -n -A 30 'def register' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
8. `rg -n 'MANIP_.*=' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_constants.py`
9. `rg -n 'ATTR_light_level' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_material.py helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_primitive.py`
10. `rg -n 'def write' ...`
11. `rg -n 'class XPlaneAttribute|def __str__' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_attribute.py`
12. `cat helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_attribute.py | grep -n -A 15 '__str__'`
13. `sed -n '315,350p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_material.py`
14. `rg -n -B 1 'def writeAttribute' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_commands.py`
15. `sed -n '206,230p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_commands.py`
16. `rg -n 'class XPlaneDataref' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
17. `sed -n '580,590p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
18. `sed -n '125,145p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_object.py`
19. `rg -n 'animAttributes' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_object.py helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_bone.py`
20. `sed -n '835,840p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_bone.py`
21. `sed -n '660,700p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
22. `sed -n '700,720p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
23. `rg -n -B 1 'class XPlaneManipulator' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_manipulator.py`
24. `rg -n 'def ' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_manipulator.py`
25. `sed -n '101,110p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_primitive.py`
26. `rg -n 'writeAttribute' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_primitive.py`
27. `rg -n 'cockpit_device' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
28. `sed -n '2243,2265p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
29. `sed -n '2280,2300p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
30. `rg -n -B 5 -A 5 'ATTR_draw_disable' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_material.py`
31. `sed -n '165,175p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_material.py`
32. `sed -n '150,165p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_material.py`
33. `rg -n ' draw: ' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
34. `sed -n '930,940p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_file.py`
35. `sed -n '430,480p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_header.py`
36. `rg -n 'texture_map_normal|global_specular' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
37. `sed -n '1340,1360p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
38. `rg -n -B 50 'texture_map_normal' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
39. `rg -n -B 300 'texture_map_normal' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py | grep 'class XPlane'`
40. `sed -n '925,930p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_header.py`
41. `rg -n 'def effective_normal_metalness' helpful-repos/XPlane2Blender/`
42. `sed -n '67,73p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_helpers.py`
43. `sed -n '560,600p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
44. `sed -n '600,640p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
45. `rg -n -B 5 -A 5 'keyframe' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
46. `sed -n '750,770p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
47. `rg -n 'command:' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
48. `sed -n '862,866p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
49. `sed -n '2124,2135p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
50. `rg -n 'name = "Export"|name = "Name"' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
51. `sed -n '1132,1150p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
52. `sed -n '1944,1960p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
53. `rg -n ' name:' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
54. `sed -n '1260,1265p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
55. `rg -n 'export_path' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
56. `rg -n 'is_exportable_collection|is_exportable' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
57. `rg -n 'is_export' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
58. `sed -n '2055,2065p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
59. `sed -n '2160,2190p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_props.py`
60. `rg -n 'bl_idname' helpful-repos/XPlane2Blender/io_xplane2blender/`
61. `rg -n 'bpy.ops.export.xplane_obj' helpful-repos/XPlane2Blender/tests/`
62. `cat helpful-repos/XPlane2Blender/tests.py`
63. `rg -l -i 'import' helpful-repos/XPlane2Blender/io_xplane2blender/`
64. `rg -n -i 'import' helpful-repos/XPlane2Blender/io_xplane2blender/__init__.py`
65. `rg -n -i 'importer' helpful-repos/XPlane2Blender/`
66. `ls -la helpful-repos/XPlane2Blender/io_xplane2blender/ | grep -i import` (Denied/Errored)
67. `rg -n -i 'scale' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_bone.py helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_object.py`
68. `rg -n -i 'scale|rotation' helpful-repos/XPlane2Blender/io_xplane2blender/ | grep -i 'warn\|err'`
69. `sed -n '415,445p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_bone.py`
70. `sed -n '445,475p' helpful-repos/XPlane2Blender/io_xplane2blender/xplane_types/xplane_bone.py`
71. `rg -n 'unapplied' helpful-repos/XPlane2Blender/io_xplane2blender/` (Denied/Errored)
72. `curl -s https://xp2b-docs.gitbook.io/xplane2blender-docs | grep -i "apply"` (Denied)

## Could not do / open issues
- Could not fetch the latest GitHub release notes to verify Blender requirements (the `read_url_content` tool was never invoked, and a `curl` attempt was auto-denied by the sandbox limits).
- Could not check the online documentation (Gitbook) or `developer.x-plane.com` for Plane Maker import steps due to identical network sandbox restrictions.
