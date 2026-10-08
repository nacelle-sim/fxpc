"""Model conversion: MSFS glTF parts -> OBJ8 objects + texture sets (docs/60 stages 4a, 4e).

Axes [measured on A380_WINGS/A380_FUSELAGE]: glTF +X = aircraft left (WINGTIP area of *_LH nodes at
x = +39.6 m), +Y up, +Z forward (nose gear doors at z = +31.6 m). X-Plane: +X right, +Y up, -Z forward
(Laminar A330: rudder hinge at z = +57.8 m) [measured]. So xp = (-x, y, -z): a 180° turn about Y,
which keeps handedness; triangles are reversed only because glTF fronts are counter-clockwise and
OBJ8 fronts are clockwise [sourced: glTF 2.0 spec; OBJ8 spec].

Everything is posed at the glTF rest pose. Animated and skinned geometry is counted in the report
until the behaviour rules (docs/60 §3) drive it.
"""
import fnmatch
import json
from collections import defaultdict
from pathlib import Path

import numpy as np

from .msfs_gltf import Reader
from .obj8 import Batch, Obj8, TextureSet
from .textures import TexRef, convert, flat_palette

AXES = np.array([-1.0, 1.0, -1.0], dtype=np.float32)


class Rules:
    def __init__(self, data):
        self.data = data
        self.skips = data.get("skip", [])
        tex = data.get("textures", {})
        self.max_size = int(tex.get("max_size", 4096))
        self.normal_green = tex.get("normal_green", "keep")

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

    def __init__(self, g, idx, find):
        m = g["materials"][idx] if idx >= 0 else {}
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
        self.emissive = "emissiveTexture" in m or any(v > 0 for v in m.get("emissiveFactor", [0, 0, 0]))
        self.notes = []
        alb_src = (find(_image_uri(g, pbr.get("baseColorTexture"))) if pbr.get("baseColorTexture") else None)
        if pbr.get("baseColorTexture") and alb_src is None:
            self.notes.append("base colour texture missing; drawn flat")
        if self.color[:3] != [1.0, 1.0, 1.0] and alb_src is not None:
            self.notes.append(f"baseColorFactor {self.color} ignored (OBJ8 has no tint)")
        self.flat = alb_src is None
        self.textures = {}
        if not self.flat:
            uses_alpha = self.blend != "opaque"
            scale = float(decal.get("baseColorBlendFactor", 1.0)) if decal else 1.0
            self.textures["ALB"] = TexRef(alb_src, "ALB", uses_alpha, scale if uses_alpha else 1.0)
            n_src = find(_image_uri(g, m.get("normalTexture"))) if m.get("normalTexture") else None
            c_src = (find(_image_uri(g, pbr.get("metallicRoughnessTexture")))
                     if pbr.get("metallicRoughnessTexture") else None)
            if n_src:
                self.textures["NRM"] = TexRef(n_src, "NRM")
            if c_src:
                self.textures["MAT"] = TexRef(c_src, "MAT")

    def key(self):
        if self.flat:
            return ("FLAT",)
        return tuple(self.textures[k].out_name if k in self.textures else None for k in ("ALB", "NRM", "MAT"))


def _moving_nodes(g, animated):
    parent = {}
    for i, n in enumerate(g.get("nodes", [])):
        for c in n.get("children", []):
            parent[c] = i
    moving = set()
    for i in range(len(g.get("nodes", []))):
        j = i
        while j is not None:
            if j in animated:
                moving.add(i)
                break
            j = parent.get(j)
    return moving


def convert_part(up, part, out_objects, rules, log=print, textures=True, force=False, gate=None):
    """Convert one part's first LOD. Returns its coverage record."""
    lod = part.lods[0]
    rec = {"part": part.name, "xml": part.xml_rel, "lod": lod.rel, "lods_total": len(part.lods),
           "objects": [], "skipped": defaultdict(lambda: {"primitives": 0, "triangles": 0}),
           "notes": [], "materials": {}, "triangles_in": 0, "triangles_out": 0,
           "moving_triangles": 0, "emissive_materials": []}
    reader = Reader(lod.path)
    scene = reader.scene()
    g = reader.gltf
    if scene.unknown_extensions:
        rec["notes"].append(f"unhandled glTF extensions: {scene.unknown_extensions}")
    find = TextureFinder(up, lod.rel, gate)
    plans = {}
    moving = _moving_nodes(g, scene.animated_nodes)
    groups = defaultdict(list)       # material key -> [Batch]
    flat_colors = []                 # material index -> colour, for the FLAT atlas
    flat_index = {}

    for prim in reader.primitives(scene):
        if isinstance(prim, tuple):
            kind, node, reason = prim
            if kind == "skip":
                rec["skipped"][reason]["primitives"] += 1
            else:
                rec["notes"].append(f"{scene.node_name(node)}: {reason}")
            continue
        ntri = len(prim.indices) // 3
        rec["triangles_in"] += ntri
        mat = g["materials"][prim.material] if prim.material >= 0 else {}
        reason = rules.skip_reason(prim.node_name, mat)
        if reason:
            rec["skipped"][reason]["primitives"] += 1
            rec["skipped"][reason]["triangles"] += ntri
            continue
        if prim.material not in plans:
            plans[prim.material] = MaterialPlan(g, prim.material, find)
        plan = plans[prim.material]
        if plan.emissive and plan.name not in rec["emissive_materials"]:
            rec["emissive_materials"].append(plan.name)
        is_moving = prim.node in moving or "skin" in g["nodes"][prim.node]
        if is_moving:
            rec["moving_triangles"] += ntri

        pos = prim.positions * AXES
        nrm = prim.normals * AXES
        tri = prim.indices.reshape(-1, 3)
        if not prim.mirrored:
            tri = tri[:, ::-1]          # glTF CCW -> OBJ8 CW
        if plan.flat:
            if prim.material not in flat_index:
                flat_index[prim.material] = len(flat_colors)
                flat_colors.append(plan.color)
            uv = None                     # filled once the atlas is laid out
        else:
            uv = prim.uvs.copy()
            uv[:, 1] = 1.0 - uv[:, 1]     # glTF v down -> OBJ8 t up
        blend = plan.blend
        if plan.flat and plan.blend == "blend" and plan.color[3] >= 0.999:
            blend = "opaque"
        b = Batch(f"{prim.node_name} [{plan.name}]", pos, nrm, uv, tri.reshape(-1).astype(np.int64),
                  blend, plan.cutoff, plan.decal, plan.two_sided, plan.order)
        b.flat_slot = flat_index.get(prim.material)
        groups[plan.key()].append(b)
        mrec = rec["materials"].setdefault(plan.name, {"triangles": 0, "notes": plan.notes})
        mrec["triangles"] += ntri

    out_objects = Path(out_objects)
    out_objects.mkdir(parents=True, exist_ok=True)
    for key, batches in sorted(groups.items(), key=lambda kv: str(kv[0])):
        if key == ("FLAT",):
            atlas = f"{part.name}_FLAT_ALB.png"
            slots = flat_palette(flat_colors, out_objects / atlas)
            for b in batches:
                b.uvs = np.tile(np.float32(slots[b.flat_slot]), (len(b.positions), 1))
            tset = TextureSet(atlas)
            stem = f"{part.name}_FLAT"
        else:
            alb, nrm_name, mat_name = key
            plan = next(p for p in plans.values() if not p.flat and p.key() == key)
            if textures:
                for ref in plan.textures.values():
                    convert(ref, out_objects, max_size=rules.max_size, normal_green=rules.normal_green,
                            force=force)
            tset = TextureSet(alb, nrm_name, mat_name)
            stem = f"{part.name}_{alb[:-len('_ALB.png')]}"
        obj = Obj8(tset, batches, comment=(
            f"FXPC conversion of FlyByWire A380X {part.name} ({lod.rel}).\n"
            "Original 3D model (c) FlyByWire Simulations, CC BY-NC 4.0; modified (converted to OBJ8)."))
        stats = obj.write(out_objects / f"{stem}.obj")
        rec["objects"].append({"file": f"{stem}.obj", **stats, "textures": [t for t in
                               (tset.albedo, tset.normal, tset.material) if t]})
        rec["triangles_out"] += stats["triangles"]
        log(f"  {stem}.obj: {stats['triangles']:,} triangles, {stats['batches']} batches")
    if find.missing:
        rec["notes"].append(f"textures not found: {sorted(find.missing)}")
    rec["skipped"] = dict(rec["skipped"])
    return rec


def write_report(records, out_dir):
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "models.json").write_text(json.dumps(records, indent=1, default=str))
    lines = ["# Model coverage", "", "| Part | LOD | tris in | tris out | skipped | moving (baked at rest) | objects |",
             "|---|---|---:|---:|---:|---:|---:|"]
    for r in records:
        sk = sum(v["triangles"] for v in r["skipped"].values())
        lines.append(f"| {r['part']} | 1 of {r['lods_total']} | {r['triangles_in']:,} | {r['triangles_out']:,} "
                     f"| {sk:,} | {r['moving_triangles']:,} | {len(r['objects'])} |")
    for r in records:
        lines += ["", f"## {r['part']}", f"Source: `{r['lod']}`", ""]
        for reason, v in r["skipped"].items():
            lines.append(f"- skipped: {reason}: {v['primitives']} primitives, {v['triangles']:,} triangles")
        if r["emissive_materials"]:
            lines.append(f"- emissive (no LIT texture yet): {', '.join(r['emissive_materials'])}")
        for name, m in r["materials"].items():
            for n in m["notes"]:
                lines.append(f"- material {name}: {n}")
        for n in r["notes"]:
            lines.append(f"- {n}")
    (out_dir / "models.md").write_text("\n".join(lines) + "\n")
