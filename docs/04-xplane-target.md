# X-Plane target notes (what we must emit)

Phase 0 reference. Tags as elsewhere: **[measured]** = read from the OBJ8 spec or from files in the local
X-Plane 12 install, **[inferred]** = reasoned from those, **[unverified]** = still to check.

Sources:
- OBJ8 spec: <https://developer.x-plane.com/article/obj8-file-format-specification/>
- Manipulators: <https://developer.x-plane.com/article/manipulators/>
- X-Plane 12 material model: <https://developer.x-plane.com/article/the-x-plane-12-material-model/>
- Local install `/mnt/data/X-Plane 12/` (confirmed to exist), in particular
  `Aircraft/Laminar Research/Airbus A330-300/` — a shipping X-Plane 12 airliner, read as a reference
  implementation on 2026-09-20.

## OBJ8 essentials [measured, spec]

Plain text. Header seen in real files: `I` / `800` / `OBJ`, then texture and global directives, then
`POINT_COUNTS <verts> <lites> <lines> <indices>`, then vertex, index and command records.

| Thing | Form | Notes |
|---|---|---|
| Vertex | `VT x y z nx ny nz s t` | **No vertex colour, no second UV set.** |
| Indices | `IDX <n>` / `IDX10 <n>×10` | zero-based |
| Draw | `TRIS <offset> <count>` | count is a multiple of 3 |
| Textures | `TEXTURE`, `TEXTURE_LIT`, `TEXTURE_NORMAL`, `TEXTURE_MAP <usage>` | **one of each per file** |
| State | `ATTR_*` are sticky until changed; `ATTR_reset` restores defaults | ordering bugs render wrong but still load |
| LOD | `ATTR_LOD <near> <far>` | metres, near inclusive / far exclusive |
| Lamp | `ATTR_light_level <v1> <v2> <dataref> [brightness]` | scales the lit texture; dataref clamped to v1..v2 |
| Blending | `ATTR_blend`, `ATTR_no_blend [ratio]`, `ATTR_shadow_blend` | alpha test vs translucency |

**Coordinates:** +Y up, +X east, +Z south, right-handed, **metres**. Texture coordinates run left→right
and **bottom→top**.

**Animation commands:** `ANIM_begin`/`ANIM_end`, `ANIM_trans`, `ANIM_rotate`, `ANIM_trans_begin`/
`ANIM_trans_key`/`ANIM_trans_end`, `ANIM_rotate_begin`/`ANIM_rotate_key`/`ANIM_rotate_end`,
`ANIM_show`/`ANIM_hide <v1> <v2> <dataref>`, `ANIM_keyframe_loop`.
**There is no `ANIM_scale`** — scale animation cannot be expressed at all.

**Materials (X-Plane 12):** metalness workflow. `NORMAL_METALNESS` after a normal-map directive makes the
blue channel base reflectance; `GLOBAL_specular` sets the default specular level; gloss/roughness comes
from a map or a constant. Real files also use `TEXTURE_MAP normal`, `TEXTURE_MAP material_gloss`,
`TEXTURE_MODULATOR`, `NORMAL_DECAL_PARAMS`, `GLOBAL_cockpit_lit` [measured, A330]. The exact per-channel
layout of `material_gloss`, and whether normal maps are OpenGL or DirectX convention, are **[unverified]**
— the docs page doesn't state them.

**Manipulators:** *"Manipulations can only be used on cockpit objects!"* [measured, quote]. Types include
`ATTR_manip_command` (fires a command while held), `ATTR_manip_command_axis`, `ATTR_manip_drag_axis`,
`ATTR_manip_drag_xy`, plus dataref buttons (push, radio, toggle, delta, wrapping), and newer VR-friendly
types (`ATTR_manip_command_knob2`, `_switch_up_down2`, `ATTR_manip_drag_rotate`, `ATTR_axis_detent`).
Every manipulator takes a cursor and a tooltip; tooltips cannot contain newlines.

## How a shipping X-Plane 12 airliner is actually built [measured, A330-300]

The `.acf` is text. Attached objects appear as `P _obja/<n>/_v10_att_file_stl <path>`, where the path is
relative to the aircraft's `objects/` folder (`../Name_cockpit.obj` reaches the aircraft root). The A330
attaches **43 objects**, 20 of which make up the cockpit.

| Object | verts | TRIS | ANIM | clicks | light_level | texture |
|---|---:|---:|---:|---:|---:|---|
| `A330_cockpit.obj` | 26,730 | 805 | 614 | **799** | 1 | `panel_background.png` |
| `A330_cockpit_OUT.obj` | 1,050 | 21 | 592 | 19 | 0 | `panel_background.png` |
| `A330_int1.obj` | 186,152 | 440 | 428 | 0 | 0 | `int1.png` |
| `A330_int2…int9.obj` | 10k–120k each | | | 0 | 0–13 | `int2.png` … `int9.png` |
| `cockpit_annunciators.obj` | 26,858 | 813 | 551 | 0 | **534** | `buttonsUV.png` |
| `FMS.obj` | 84 | 3 | 0 | 0 | 0 (3 × `ATTR_cockpit_device`) | `FMS_screens.png` |

Four patterns matter to us:

1. **One texture per object, so the cockpit is split into ~20 objects.** Each `int*.obj` is one texture
   sheet plus its normal and material maps.
2. **All clicks live in a single object.** Across every default aircraft (23 `.acf` files), there is
   **exactly one interior cockpit object** and at most one exterior one. The `_obj_flags` bitfield marks
   them: bit 11 = interior, bit 12 = exterior [inferred, from correlating flags with manipulator counts].
   Objects without those bits carry animations and lamps but no clicks — with three curiosities
   (`austin_bobblehead.obj`, `engine_RPM_ag.obj`) that do hold one or two manipulators without the flags.
   Whether those work is **[unverified]**.
3. **Invisible click zones are standard.** `ATTR_draw_disable` appears in **30 default objects, including
   every interior cockpit object**. So the clickable object can contain geometry that is never drawn
   [measured]; that clicking still registers on it is **[inferred]** and is a Phase 1 test.
4. **Cockpits are command-driven.** Manipulator types across the A330's cockpit objects: 604
   `ATTR_manip_command`, 71 `axis_knob`, 67 `command_switch_up_down`, 36 `command_knob`, 15 `none`,
   13 `drag_rotate`, 11 `command_switch_left_right`, 7 `keyframe`, 4 `switch_up_down2`, 3 `drag_axis`,
   2 `drag_xy`, 1 `noop`. Dataref manipulators barely appear. **The systems dev's commands matter more
   than their datarefs.**

Also worth copying: annunciator lamps get their own object, and glass displays use `ATTR_cockpit_device`.
The Cessna 172 goes further and gives each instrument its own small object and texture.

## Scale of the problem [measured]

| | FBW A380X cockpit LOD00 | Laminar A330 cockpit |
|---|---|---|
| Triangles | 2,872,887 | not directly comparable; ~630k **vertices** across 20 objects |
| Base-colour textures | 72 (229 images, **2.4 GB, all KTX2**) | ~20 PNG sheets |
| Clickable controls | ~870 `UseTemplate` interactions | 799 manipulators in one object |

X-Plane loads PNG and DDS; **KTX2 must be transcoded** [inferred — the spec page doesn't list formats,
but every default aircraft texture is PNG].

## Local tooling [measured, 2026-09-20]

Present: `magick`/`convert` (ImageMagick), Pillow 12.3.0, numpy 2.4.6, Python 3.14.7.
Absent: `ktx`, `toktx`, `basisu`, Blender.

**KTX2 is not readable with what's installed** [measured]: the files are genuine KTX 2.0 (header
`«KTX 20»`), ImageMagick reports *"no decode delegate"*, and each texture carries a `.json` sidecar
naming MSFS flags (`FL_BITMAP_COMPRESSION`, `FL_BITMAP_MIPMAP`, `HasTransp`). ImageMagick **can** write
DDS/DXT1/DXT5, so only the decode side is missing. Candidates: KTX-Software's `ktx` CLI, `basisu`, or a
Python binding. **Not needed until Phase 4**, so the install decision can wait.

## To verify in Phase 1

- Does a manipulator on `ATTR_draw_disable` geometry still receive clicks?
- Can more than one attached object carry working manipulators, or is the single interior object a hard
  rule? (Decides whether invisible click zones are required or merely convenient.)
- `material_gloss` channel layout, and the normal-map convention (MSFS exports DirectX).
- Maximum texture size X-Plane 12 accepts, and whether DDS is preferable to PNG for load time.
- How `ATTR_cockpit_device` works, for the display lane.
