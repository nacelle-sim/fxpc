"""Model conversion: MSFS glTF parts -> OBJ8 objects + texture sets (docs/60 stages 4a, 4b, 4e).

Axes [measured on A380_WINGS/A380_FUSELAGE]: glTF +X = aircraft left (WINGTIP area of *_LH nodes at
x = +39.6 m), +Y up, +Z forward (nose gear doors at z = +31.6 m). X-Plane: +X right, +Y up, -Z forward
(Laminar A330: rudder hinge at z = +57.8 m; red nav light at x = -4.2 m) [measured]. So
xp = (-x, y, -z): a 180° turn about Y, which keeps handedness; triangles are reversed only because
glTF fronts are counter-clockwise and OBJ8 fronts are clockwise [sourced: glTF 2.0; OBJ8 spec].

LODs: MSFS shows LOD i while the projected bounding sphere of all LODs covers at least minSize_i % of
the screen height [sourced: MSFS 2024 SDK, "LOD Selection System"]. With sphere radius R and vertical
field of view f, that is the distance d_i = 100·R / (minSize_i · tan(f/2)). f is an overlay setting
([lods] vertical_fov_deg) [assumption]; ranges become consecutive OBJ8 ATTR_LODs.

Behaviour (bindings from templates.py) applies to the first LOD only: animations become ANIM blocks,
lamp meshes get ATTR_light_level, click zones go to a separate hidden click object. Everything else
is drawn at the glTF rest pose; the report counts what moves in MSFS but is static here.
"""
import fnmatch
import json
import math
from collections import defaultdict
from pathlib import Path

import numpy as np

from .msfs_gltf import Reader
from .obj8 import AnimHide, AnimRotate, AnimTrans, Batch, Obj8, TextureSet
from .templates import PANEL_NITS
from .textures import TexRef, convert, flat_palette

AXES = np.array([-1.0, 1.0, -1.0], dtype=np.float32)


class Rules:
    def __init__(self, data):
        self.data = data
        self.skips = data.get("skip", [])
        self.overrides = data.get("override", [])
        tex = data.get("textures", {})
        # one edge for every kind, or {ALB = ..., NRM = ..., MAT = ..., LIT = ...}
        ms = tex.get("max_size", 4096)
        self.max_size = {k: int(ms.get(k, 4096) if isinstance(ms, dict) else ms) for k in ("ALB", "NRM", "MAT", "LIT")}
        self.texel_budget = float(tex.get("texel_budget", 0))
        self.normal_green = tex.get("normal_green", "keep")
        lods = data.get("lods", {})
        self.lod_mode = lods.get("convert", "all")
        self.vfov = float(lods.get("vertical_fov_deg", 60.0))
        self.max_distance = float(lods.get("max_distance", 30000.0))
        light = data.get("lighting", {})
        self.default_light_interior = light.get("interior_default")
        self.default_light_exterior = light.get("exterior_default")
        self.screens = data.get("screen", [])

    def screen(self, material_name):
        """Display-screen rule for a material (overlays/models.toml [[screen]]) or None."""
        for sc in self.screens:
            if fnmatch.fnmatchcase(material_name, sc["material"]):
                return sc
        return None

    def skip_reason(self, node_name, material):
        name = material.get("name", "")
        exts = material.get("extensions", {})
        for s in self.skips:
            if "node" in s and fnmatch.fnmatchcase(node_name, s["node"]):
                return s["reason"]
            if "material" in s and fnmatch.fnmatchcase(name, s["material"]):
                return s["reason"]
            if "material_extension" in s and s["material_extension"] in exts:
                return s["reason"]
        return None


class TextureFinder:
    """Image URI -> KTX2 file. MSFS stores bare names (UseOnlyFilenameForImageURI); the files live in
    the part's texture/ folder or the aircraft-wide common/texture/ (house livery) [measured]."""

    def __init__(self, up, gltf_rel, gate=None):
        part_dir = Path(gltf_rel).parent.parent
        self.dirs = [part_dir / "texture", Path("common/texture")]
        self.up = up
        self.gate = gate              # callable(abs path) -> bool: may this file be converted?
        self.missing = set()

    def __call__(self, uri):
        name = uri.replace("\\", "/").rsplit("/", 1)[-1]
        for d in self.dirs:
            for cand in (name, name.upper()):
                p = self.up.resolve(str(d / cand))
                if p is not None:
                    if self.gate and not self.gate(p):
                        self.missing.add(f"{name} (not PORTABLE)")
                        return None
                    return p
        self.missing.add(name)
        return None


def _image_uri(g, tex_info):
    if not tex_info:
        return None
    tex = g["textures"][tex_info["index"]]
    src = tex.get("extensions", {}).get("MSFT_texture_dds", {}).get("source", tex.get("source"))
    return None if src is None else g["images"][src].get("uri")


class MaterialPlan:
    """How one glTF material becomes OBJ8 state and a texture set."""

    def __init__(self, g, idx, find, overrides=()):
        m = g["materials"][idx] if idx >= 0 else {}
        self.override = None            # (pattern, glTF alphaMode before it): gate `overrides`
        for ov in overrides:
            if fnmatch.fnmatchcase(m.get("name", ""), ov["material"]):
                self.override = (ov["material"], m.get("alphaMode", "OPAQUE"), ov.get("blend", "opaque"))
                m = {"name": m.get("name"), "alphaMode": {"opaque": "OPAQUE", "mask": "MASK",
                                                          "blend": "BLEND"}[ov.get("blend", "opaque")],
                     "pbrMetallicRoughness": {"baseColorFactor": list(ov["color"])}}
                break
        self.name = m.get("name", "(default)")
        pbr = m.get("pbrMetallicRoughness", {})
        exts = m.get("extensions", {})
        mode = m.get("alphaMode", "OPAQUE")
        self.blend = {"OPAQUE": "opaque", "MASK": "mask", "BLEND": "blend"}[mode]
        self.cutoff = float(m.get("alphaCutoff", 0.5))
        self.two_sided = bool(m.get("doubleSided", False))
        decal = exts.get("ASOBO_material_geometry_decal")
        self.decal = decal is not None
        self.order = int(exts.get("ASOBO_material_draw_order", {}).get("drawOrderOffset", 0))
        self.color = list(pbr.get("baseColorFactor", [1.0, 1.0, 1.0, 1.0]))
        efac = list(m.get("emissiveFactor", [0.0, 0.0, 0.0]))
        self.emissive = "emissiveTexture" in m or any(v > 0 for v in efac)
        self.notes = []
        alb_src = (find(_image_uri(g, pbr.get("baseColorTexture"))) if pbr.get("baseColorTexture") else None)
        if pbr.get("baseColorTexture") and alb_src is None:
            self.notes.append("base colour texture missing; drawn flat")

        self.flat = alb_src is None
        self.textures = {}
        if not self.flat:
            uses_alpha = self.blend != "opaque"
            scale = float(decal.get("baseColorBlendFactor", 1.0)) if decal else 1.0
            # OBJ8 has no tint: baseColorFactor is baked into the albedo (glass alpha lives there,
            # e.g. A380X_WINDSHIELD alpha 0.1 [measured]).
            tint = tuple(round(float(c), 4) for c in self.color)
            if not uses_alpha:
                tint = tint[:3] + (1.0,)
            self.textures["ALB"] = TexRef(alb_src, "ALB", uses_alpha, scale if uses_alpha else 1.0, tint=tint)
            n_src = find(_image_uri(g, m.get("normalTexture"))) if m.get("normalTexture") else None
            c_src = (find(_image_uri(g, pbr.get("metallicRoughnessTexture")))
                     if pbr.get("metallicRoughnessTexture") else None)
            e_src = find(_image_uri(g, m.get("emissiveTexture"))) if m.get("emissiveTexture") else None
            if n_src:
                self.textures["NRM"] = TexRef(n_src, "NRM")
            if c_src:
                mr = (round(float(pbr.get("metallicFactor", 1.0)), 2), round(float(pbr.get("roughnessFactor", 1.0)), 2))
                self.textures["MAT"] = TexRef(c_src, "MAT", metal_rough=mr)
            if e_src:
                f = tuple(round(min(1.0, x), 3) for x in efac) if any(efac) else (1.0, 1.0, 1.0)
                self.textures["LIT"] = TexRef(e_src, "LIT", factor=f)
            elif self.emissive:
                self.notes.append("emissive factor without an emissive texture: no LIT yet")
        elif self.emissive:
            self.notes.append("untextured emissive material: no LIT yet")

    def key(self):
        if self.flat:
            return ("FLAT",)
        return tuple(self.textures[k].out_name if k in self.textures else None
                     for k in ("ALB", "NRM", "MAT", "LIT"))


def _parents(g):
    return {c: i for i, n in enumerate(g.get("nodes", [])) for c in n.get("children", [])}


def _chain(parent, i):
    out = []
    while i is not None:
        out.append(i)
        i = parent.get(i)
    return out[::-1]          # root first


def _quat_matrix(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def _quat_mul(a, b):
    """Hamilton product of glTF quaternions (x, y, z, w)."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return np.array([aw * bx + ax * bw + ay * bz - az * by,
                     aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw,
                     aw * bw - ax * bx - ay * by - az * bz])


def rotation_keys(rest_q, key_qs, Pr):
    """Rotation of each key relative to the rest pose as one world axis and a signed angle per key.

    Works on quaternions, not matrices: a matrix's axis comes from its antisymmetric part, which is
    noise at 180° (sim run 5: KNOB_EFIS_SD's 180° key gave an axis at right angles to its shaft, so
    the knob tipped over). The reference axis is that of the key turned furthest from rest. Angles are
    unwrapped in time order so consecutive keys differ by at most 180°: glTF's slerp takes the short
    path between consecutive quaternions [sourced: glTF 2.0.1 Appendix C.4]; acos folded every key into
    0-180° (158 of 2,171 rotation tables jumped). Returns (axis, [angle in degrees], worst off-axis
    angle in degrees); axis None when nothing turns."""
    rest_inv = np.array([-rest_q[0], -rest_q[1], -rest_q[2], rest_q[3]]) / np.dot(rest_q, rest_q)
    deltas = [_quat_mul(q / np.linalg.norm(q), rest_inv) for q in key_qs]      # = Rq · Rr^T
    vec = [d[:3] for d in deltas]
    ref = max(range(len(deltas)), key=lambda i: np.linalg.norm(vec[i]))
    n = np.linalg.norm(vec[ref])
    if n < 1e-6:
        return None, [0.0] * len(deltas), 0.0
    a = vec[ref] / n
    angles, off = [], 0.0
    for d, v in zip(deltas, vec):
        along = float(np.dot(v, a))
        across = float(np.linalg.norm(v - along * a))
        off = max(off, math.degrees(2 * math.asin(min(1.0, across))))
        ang = math.degrees(2 * math.atan2(along, d[3]))
        if angles:
            while ang - angles[-1] > 180.0:
                ang -= 360.0
            while ang - angles[-1] < -180.0:
                ang += 360.0
        elif ang > 180.0:
            ang -= 360.0
        elif ang <= -180.0:
            ang += 360.0
        angles.append(ang)
    # The delta is in the parent frame; an axial vector maps with det(Pr) when Pr mirrors.
    axis = np.linalg.det(Pr) * (Pr @ a)
    return axis / np.linalg.norm(axis), angles, off


def anim_ops(reader, scene, binding, notes, offset=np.zeros(3)):
    """{node index: [AnimTrans|AnimRotate]} for one AnimBinding, in X-Plane axes."""
    chans = reader.animation(binding.anim)
    if chans is None:
        notes.append(f"animation {binding.anim} not found")
        return {}
    g = reader.gltf
    parent = _parents(g)
    t_all = np.concatenate([c[0] for ch in chans.values() for c in ch.values()])
    t0, t1 = float(t_all.min()), float(t_all.max())

    def val(t):
        return binding.v0 if t1 <= t0 else binding.v0 + (t - t0) / (t1 - t0) * (binding.v1 - binding.v0)

    out = {}
    for ni, paths in chans.items():
        node = g["nodes"][ni]
        P = scene.world.get(parent.get(ni), np.eye(4))
        P3 = P[:3, :3]
        ops = []
        if "translation" in paths:
            times, vals, _ = paths["translation"]
            rest = np.array(node.get("translation", [0.0, 0.0, 0.0]))
            keys = [(val(float(t)), tuple((P3 @ (v - rest)) * AXES)) for t, v in zip(times, vals)]
            if any(np.linalg.norm(k[1]) > 1e-7 for k in keys):
                ops.append(AnimTrans(binding.dataref, keys))
        if "rotation" in paths:
            times, vals, _ = paths["rotation"]
            U, _, Vt = np.linalg.svd(P3)
            Pr = U @ Vt                                    # parent rotation without scale
            axis, angles, off = rotation_keys(np.array(node.get("rotation", [0.0, 0.0, 0.0, 1.0]), float),
                                              vals, Pr)
            if axis is not None and max(abs(a) for a in angles) > 1e-4:
                if off > 5.0:
                    notes.append(f"{binding.anim}: node {node.get('name')} rotates about more than one axis "
                                 f"(up to {off:.0f}° off the main axis); keys projected onto the main axis")
                keys = [(val(float(t)), ang) for t, ang in zip(times, angles)]
                pivot = tuple(scene.world[ni][:3, 3] * AXES + offset)
                ops.append(AnimRotate(binding.dataref, tuple(axis * AXES), pivot, keys))
        if "scale" in paths:
            sv = paths["scale"][1]
            if np.ptp(sv, axis=0).max() > 1e-4:
                notes.append(f"{binding.anim}: scale animation on {node.get('name')} has no OBJ8 equivalent")
        if ops:
            out[ni] = ops
    return out


def lod_ranges(part, extremes, rules):
    """[(near, far)] per converted LOD from MSFS minSize (see module docstring)."""
    lo, hi = extremes
    radius = float(np.linalg.norm(hi - lo) / 2)
    tanh = math.tan(math.radians(rules.vfov) / 2)
    ranges, near = [], 0.0
    for i, lod in enumerate(part.lods):
        ms = lod.min_size or 0.0
        far = rules.max_distance if ms <= 0 or i == len(part.lods) - 1 else 100 * radius / (ms * tanh)
        far = min(far, rules.max_distance)
        if far <= near:
            continue
        ranges.append((i, near, far))
        near = far
        if far >= rules.max_distance:
            break
    return ranges, radius


def convert_part(up, part, out_objects, rules, log=print, textures=True, force=False, gate=None,
                 bindings=None, offset=None):
    """Convert one part (all its LODs). Returns its coverage record."""
    rec = {"part": part.name, "xml": part.xml_rel, "lods": [], "lods_total": len(part.lods),
           "objects": [], "skipped": defaultdict(lambda: {"primitives": 0, "triangles": 0}),
           "notes": [], "materials": {}, "triangles_in": 0, "triangles_out": 0,
           "moving_triangles": 0, "animated_triangles": 0, "emissive_materials": [],
           "bindings": {"anims": 0, "lights": 0, "clicks": 0}}
    lods = part.lods if rules.lod_mode == "all" else part.lods[:1]
    offset = np.zeros(3, dtype=np.float32) if offset is None else np.asarray(offset, dtype=np.float32)
    groups = defaultdict(list)       # material key -> [Batch]
    plans_by_key = {}
    flat_colors, flat_index = [], {}
    click_batches = []
    screen_batches = []
    lo = np.full(3, np.inf)
    hi = np.full(3, -np.inf)
    for li, lod in enumerate(lods):
        reader = Reader(lod.path)
        scene = reader.scene()
        g = reader.gltf
        if scene.unknown_extensions:
            rec.setdefault("extensions", set()).update(scene.unknown_extensions)
        find = TextureFinder(up, lod.rel, gate)
        plans = {}
        parent = _parents(g)
        name_to_idx = {n.get("name"): i for i, n in enumerate(g.get("nodes", []))}
        ops_by_node = {}
        lights, clicks, click_lamps = {}, {}, {}
        if bindings is not None and li == 0:
            anim_names = {a.get("name") for a in g.get("animations", [])}
            for key, ab in bindings.anims.items():
                # Push buttons name the animation after the node; ASOBO_GT_Anim names it directly.
                if ab.anim in anim_names:
                    for ni, ops in anim_ops(reader, scene, ab, rec["notes"], offset).items():
                        ops_by_node.setdefault(ni, []).extend(ops)
            for n, d in bindings.visibility.items():
                if n in name_to_idx:
                    ops_by_node.setdefault(name_to_idx[n], []).append(AnimHide(d))
            lights = {name_to_idx[n]: d for n, d in bindings.lights.items() if n in name_to_idx}
            clicks = {name_to_idx[n]: c for n, c in bindings.clicks.items() if n in name_to_idx}
            # A control's lamp legends (<NODE_ID>_SEQn, the templates' default SEQn_NODE_ID) are part of
            # its face. Most are its children; the RMP knobs' and two keyboard keys' are root nodes
            # (73 of 768). All lie on or within 1 mm of their control's box [measured, 2026-10-11].
            for ni, c in clicks.items():
                for k in range(1, 10):
                    lamp = name_to_idx.get(f"{g['nodes'][ni].get('name')}_SEQ{k}")
                    if lamp is not None and lamp not in clicks:
                        click_lamps[lamp] = ni
            missing = ([b.anim for b in bindings.anims.values() if b.anim not in anim_names]
                       + [n for n in bindings.lights if n not in name_to_idx])
            rec["bindings_missing_nodes"] = sorted(set(missing))
        moving = scene.animated_nodes
        for prim in reader.primitives(scene):
            if isinstance(prim, tuple):
                kind, node, reason = prim
                if kind == "skip":
                    rec["skipped"][reason]["primitives"] += 1
                elif li == 0:
                    rec["notes"].append(f"{scene.node_name(node)}: {reason}")
                continue
            lo = np.minimum(lo, prim.positions.min(axis=0))
            hi = np.maximum(hi, prim.positions.max(axis=0))
            ntri = len(prim.indices) // 3
            if li == 0:
                rec["triangles_in"] += ntri
            mat = g["materials"][prim.material] if prim.material >= 0 else {}
            reason = rules.skip_reason(prim.node_name, mat)
            if reason:
                if li == 0:
                    rec["skipped"][reason]["primitives"] += 1
                    rec["skipped"][reason]["triangles"] += ntri
                continue
            sc = rules.screen(mat.get("name", "")) if li == 0 else None
            if sc is not None:
                # Display screen: its own object, its own UVs (FBW's screens span UV 0-1 [measured]),
                # bound to a cockpit device when the overlay names one, else drawn switched off.
                pos = prim.positions * AXES + offset
                tri = prim.indices.reshape(-1, 3)
                if prim.mirrored:
                    tri = tri[:, ::-1]          # see the winding note below
                uv = prim.uvs.copy()
                uv[:, 1] = 1.0 - uv[:, 1]
                dev = sc.get("device")
                device = (dev, sc.get("bus", 0), sc.get("rheostat", 0), sc.get("auto_adjust", 1)) if dev else None
                screen_batches.append(Batch(f"{prim.node_name} [{mat.get('name')}]", pos, prim.normals * AXES, uv,
                                            tri.reshape(-1).astype(np.int64), anims=[op for a in _chain(parent, prim.node)
                                                                                     for op in ops_by_node.get(a, [])],
                                            screen=True, device=device))
                continue
            if prim.material not in plans:
                plans[prim.material] = MaterialPlan(g, prim.material, find, rules.overrides)
            plan = plans[prim.material]
            chain = _chain(parent, prim.node)
            anims = [op for a in chain for op in ops_by_node.get(a, [])]
            if li == 0:
                if plan.emissive and plan.name not in rec["emissive_materials"]:
                    rec["emissive_materials"].append(plan.name)
                if any(a in moving for a in chain) or "skin" in g["nodes"][prim.node]:
                    rec["moving_triangles"] += ntri
                if anims:
                    rec["animated_triangles"] += ntri

            pos = prim.positions * AXES + offset       # placement baked in (placement.py)
            nrm = prim.normals * AXES
            tri = prim.indices.reshape(-1, 3)
            # Winding: FBW's MSFS glTF already has X-Plane's front faces. Measured 2026-10-11: in
            # A380_COCKPIT_LOD00.gltf, (v1-v0)x(v2-v0) points against the vertex normal for 479,657 of
            # 479,814 triangles, as in every Laminar object (A330 FMS, annunciators, int1, int3,
            # fuselage, wings; C172 fuselage: 100%). The glTF spec says CCW fronts; MSFS's exporter does
            # not follow it. Reversing every triangle (runs 3-8) turned all one-sided surfaces inside
            # out: screens, pushbutton faces and decals were culled from the front (sim shots
            # 2026-10-11). Only a mirrored world matrix (negative determinant) flips the winding.
            if prim.mirrored:
                tri = tri[:, ::-1]
            if plan.flat:
                if (li, prim.material) not in flat_index:
                    flat_index[(li, prim.material)] = len(flat_colors)
                    flat_colors.append(plan.color)
                uv = None
            else:
                uv = prim.uvs.copy()
                uv[:, 1] = 1.0 - uv[:, 1]     # glTF v down -> OBJ8 t up
            blend = plan.blend
            if plan.flat and plan.blend == "blend" and plan.color[3] >= 0.999:
                blend = "opaque"
            light = lights.get(prim.node)
            if light is None and "LIT" in plan.textures:
                # backlit panel textures: Laminar's panel backlight brightness (templates.PANEL_NITS)
                light = ((rules.default_light_interior, PANEL_NITS) if part.interior and rules.default_light_interior
                         else (rules.default_light_exterior, None) if rules.default_light_exterior else None)
            b = Batch(f"{prim.node_name} [{plan.name}]", pos, nrm, uv, tri.reshape(-1).astype(np.int64),
                      blend, plan.cutoff, plan.decal, plan.two_sided, plan.order, li, anims, light)
            b.flat_slot = flat_index.get((li, prim.material))
            # Translucent geometry goes to its own object, attached as glass (assemble.py): "only objects
            # tagged as glass will be drawn as properly translucent" (Plane Maker Manual.html:3330
            # [sourced]). Runs 4-8 drew it inside opaque objects, and the PFD/ND showed the ground.
            kind = (("DECAL",) if plan.decal else ("GLASS",)) if blend == "blend" else ()
            groups[plan.key() + kind].append(b)
            plans_by_key.setdefault(plan.key(), plan)
            if li == 0:
                mrec = rec["materials"].setdefault(plan.name, {"triangles": 0, "notes": plan.notes})
                if plan.override:
                    mrec["override"] = list(plan.override)
                mrec["triangles"] += ntri
                if prim.node in lights:
                    rec["bindings"]["lights"] += 1
                # A control's click zone is every mesh under its node and its lamp legends, each owned
                # by the nearest control up its chain. FBW's pushbutton node is only the frame and rim;
                # its face is the lamp legends (PUSH_OVHD_ELEC_BAT1 -> _SEQ1/_SEQ2) [measured]. Copying
                # the node's own mesh left a hole over the face: clicks landed only on the rim (nacelle-sim's
                # run 9; X-Plane's click-spot overlay showed rims only, sim shot 2026-10-11). Gate: clicks.
                owner = next((a if a in clicks else click_lamps[a] for a in reversed(chain)
                              if a in clicks or a in click_lamps), None)
                if owner is not None:
                    c = clicks[owner]
                    cb = Batch(f"{prim.node_name} [click {g['nodes'][owner].get('name')}]", pos, nrm,
                               np.zeros((len(pos), 2), np.float32),
                               tri.reshape(-1).astype(np.int64), anims=anims, hidden=True,
                               manip=c.manip(), two_sided=True)
                    click_batches.append(cb)
                    rec["bindings"]["clicks"] += 1
        rec["bindings"]["anims"] += sum(len(v) for v in ops_by_node.values()) if li == 0 else 0
        if find.missing:
            rec["notes"].append(f"LOD{li}: textures not found: {sorted(find.missing)}")

    ranges, radius = lod_ranges(part, (lo, hi), rules) if len(lods) > 1 else ([(0, 0.0, None)], None)
    keep = {i for i, _, _ in ranges}
    remap = {i: k for k, (i, _, _) in enumerate(ranges)}
    obj_lods = [(n, f) for _, n, f in ranges] if len(lods) > 1 else []
    rec["lods"] = [{"lod": lods[i].rel, "near": n, "far": f} for i, n, f in ranges]
    if radius is not None:
        rec["bounding_radius"] = round(radius, 1)
    for i in range(len(lods)):
        if i not in keep:
            rec["notes"].append(f"LOD {lods[i].rel} not reachable within the distance cap; not written")

    out_objects = Path(out_objects)
    out_objects.mkdir(parents=True, exist_ok=True)
    used_stems = set()
    for key, batches in sorted(groups.items(), key=lambda kv: str(kv[0])):
        batches = [b for b in batches if b.lod in keep]
        for b in batches:
            b.lod = remap[b.lod]
        if not batches:
            continue
        kind = key[-1] if key[-1] in ("GLASS", "DECAL") else None
        tkey = key[:-1] if kind else key
        if tkey == ("FLAT",):
            atlas = f"{part.name}_FLAT_ALB.png"
            slots = flat_palette(flat_colors, out_objects / atlas, alpha=any(c[3] < 0.999 for c in flat_colors))
            for b in batches:
                b.uvs = np.tile(np.float32(slots[b.flat_slot]), (len(b.positions), 1))
            tset = TextureSet(atlas)
            stem = f"{part.name}_FLAT"
        else:
            alb, nrm_name, mat_name, lit_name = tkey
            plan = plans_by_key[tkey]
            if textures:
                for ref in plan.textures.values():
                    convert(ref, out_objects, max_size=rules.max_size[ref.kind], normal_green=rules.normal_green,
                            force=force)
            tset = TextureSet(alb, nrm_name, mat_name, lit_name)
            stem = f"{part.name}_{alb[:-len('_ALB.png')]}"
        if kind:
            stem += f"_{kind}"
        n = 2
        base_stem = stem
        while stem in used_stems:          # same albedo with another normal/material/LIT set
            stem, n = f"{base_stem}_{n}", n + 1
        used_stems.add(stem)
        # Laminar's glass objects carry BLEND_GLASS (translucent albedo, specular kept); its translucent
        # decal sheets do not (Livery_decals, C90B_ext_decals, F4D_Ext_Decals) [measured].
        obj = Obj8(tset, batches, obj_lods, globals=["BLEND_GLASS"] if kind == "GLASS" else [], comment=(
            f"FXPC conversion of FlyByWire A380X {part.name} ({', '.join(l.rel.rsplit('/', 1)[-1] for l in lods)}).\n"
            "Original 3D model (c) FlyByWire Simulations, CC BY-NC 4.0; modified (converted to OBJ8)."))
        stats = obj.write(out_objects / f"{stem}.obj")
        rec["objects"].append({"file": f"{stem}.obj", **stats, "textures": [t for t in
                               (tset.albedo, tset.normal, tset.material, tset.lit) if t],
                               **({"role": kind.lower()} if kind else {})})
        rec["triangles_out"] += sum(len(b.indices) // 3 for b in batches if b.lod == 0)
        log(f"  {stem}.obj: {stats['triangles']:,} triangles in {len(obj_lods) or 1} LOD(s), {stats['batches']} batches")
    if screen_batches:
        off = "fxpc_screen_off.png"
        flat_palette([[0.0, 0.0, 0.0, 1.0]], out_objects / off)
        obj = Obj8(TextureSet(off), screen_batches, [], globals=["GLOBAL_cockpit_lit"], comment=(
            f"FXPC display screens for {part.name} (overlays/models.toml [[screen]]): each screen is bound\n"
            "to a cockpit device (ATTR_cockpit_device, XPLMDisplay.h:734-740) or drawn switched off."))
        stem = f"{part.name}_SCREENS"
        stats = obj.write(out_objects / f"{stem}.obj")
        rec["triangles_out"] += stats["triangles"]
        rec["objects"].append({"file": f"{stem}.obj", **stats, "textures": [off], "role": "cockpit"})
        log(f"  {stem}.obj: {stats['batches']} screens, "
            f"{sum(1 for b in screen_batches if b.device)} bound to devices")
    if click_batches:
        click = "fxpc_click.png"
        flat_palette([[0.5, 0.5, 0.5, 1.0]], out_objects / click)
        obj = Obj8(TextureSet(click), click_batches, [], comment=(
            f"FXPC click zones for {part.name}: hidden copies of clickable meshes (ATTR_draw_disable),\n"
            "as in Laminar's A330_cockpit.obj. Attach as a cockpit object."))
        stem = f"{part.name}_CLICK"
        stats = obj.write(out_objects / f"{stem}.obj")
        rec["objects"].append({"file": f"{stem}.obj", **stats, "textures": [click], "role": "click"})
        log(f"  {stem}.obj: {stats['batches']} click zones")
    rec["skipped"] = dict(rec["skipped"])
    rec["extensions"] = sorted(rec.get("extensions", set()))
    return rec


def write_report(records, out_dir, behaviour=None):
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "models.json").write_text(json.dumps(records, indent=1, default=str))
    lines = ["# Model coverage", "",
             "| Part | LODs (near–far m) | tris in (LOD0) | tris out (LOD0) | skipped | moving in MSFS | animated here | objects |",
             "|---|---|---:|---:|---:|---:|---:|---:|"]
    for r in records:
        sk = sum(v["triangles"] for v in r["skipped"].values())
        lods = ", ".join(f"{l['near']:.0f}–{(l['far'] or 0):.0f}" if l["far"] else "single" for l in r["lods"])
        lines.append(f"| {r['part']} | {lods} | {r['triangles_in']:,} | {r['triangles_out']:,} | {sk:,} "
                     f"| {r['moving_triangles']:,} | {r['animated_triangles']:,} | {len(r['objects'])} |")
    for r in records:
        lines += ["", f"## {r['part']}", ""]
        if r.get("bounding_radius"):
            lines.append(f"- bounding sphere radius {r['bounding_radius']} m (all LODs, incl. helpers)")
        b = r["bindings"]
        if any(b.values()):
            lines.append(f"- behaviour applied: {b['anims']} animation ops, {b['lights']} lamp meshes, "
                         f"{b['clicks']} click zones")
        if r.get("bindings_missing_nodes"):
            lines.append(f"- bound nodes not in the model ({len(r['bindings_missing_nodes'])}): "
                         + ", ".join(r["bindings_missing_nodes"][:20]))
        for reason, v in r["skipped"].items():
            lines.append(f"- skipped: {reason}: {v['primitives']} primitives, {v['triangles']:,} triangles")
        for name, m in r["materials"].items():
            for n in m["notes"]:
                lines.append(f"- material {name}: {n}")
        seen = set()
        for n in r["notes"]:
            if n not in seen:
                seen.add(n)
                lines.append(f"- {n}")
    if behaviour:
        lines += ["", "# Behaviour coverage", ""] + behaviour
    (out_dir / "models.md").write_text("\n".join(lines) + "\n")
