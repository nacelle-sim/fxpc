"""OBJ8 writer (docs/60 stage 4a).

Follows the OBJ8 spec (https://developer.x-plane.com/article/obj8-file-format-specification/):
  - "The front of the triangle is the face where the vertices appear in clockwise sequence." [sourced]
  - texture t runs bottom -> top [sourced]
  - one TEXTURE / TEXTURE_LIT / TEXTURE_MAP set per file; ATTR_* state is sticky [sourced]
  - ATTR_LOD: first command, first near = 0, consecutive ranges, near != far; state and ANIM blocks
    are independent per LOD [sourced]
  - ANIM_trans_key / ANIM_rotate_key tables are listed from lowest to highest dataref value [sourced]
Header layout copied from Laminar's A330 objects (`A330_fuselage_A.obj`) [measured]; hidden click
zones with ATTR_manip_command follow `A330_cockpit.obj` (all 800 manipulators on ATTR_draw_disable
geometry) [measured].

Batches arrive in X-Plane axes, with clockwise winding and X-Plane UVs.
"""
from dataclasses import dataclass, field

import numpy as np


@dataclass
class AnimTrans:
    dataref: str
    keys: list               # [(value, (dx, dy, dz))], X-Plane axes, metres


@dataclass
class AnimRotate:
    dataref: str
    axis: tuple              # unit axis, X-Plane axes
    pivot: tuple             # X-Plane axes
    keys: list               # [(value, degrees)]


@dataclass
class Batch:
    """Geometry drawn with one attribute state."""
    name: str
    positions: np.ndarray    # (n, 3)
    normals: np.ndarray      # (n, 3)
    uvs: np.ndarray          # (n, 2)
    indices: np.ndarray      # (m*3,) clockwise
    blend: str = "opaque"    # "opaque" | "mask" | "blend"
    cutoff: float = 0.5      # mask only
    decal: bool = False      # polygon offset (MSFS geometry decal)
    two_sided: bool = False
    order: int = 0           # draw order within its blend class
    lod: int = 0
    anims: list = field(default_factory=list)   # outermost first
    light: tuple | None = None                  # (dataref, nits or None) for ATTR_light_level 0 1
    hidden: bool = False                        # ATTR_draw_disable
    manip: tuple | None = None                  # (directive, cursor, command(s)…, tooltip)
    screen: bool = False                        # a display screen: explicit cockpit-device state
    device: tuple | None = None                 # (device id, bus mask, rheostat, auto adjust)


@dataclass
class TextureSet:
    albedo: str
    normal: str | None = None
    material: str | None = None
    lit: str | None = None


@dataclass
class AnimHide:
    """Hidden while the dataref is <= 0.5 (OBJ8 ANIM_hide <v1> <v2> <dataref> [sourced: OBJ8 spec])."""
    dataref: str


def _f(x):
    s = f"{x:.6f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def _anim_lines(a):
    if isinstance(a, AnimHide):
        return [f"ANIM_hide\t-999999\t0.5\t{a.dataref}"]
    if isinstance(a, AnimTrans):
        keys = sorted(a.keys, key=lambda k: k[0])
        out = [f"ANIM_trans_begin\t{a.dataref}"]
        out += [f"ANIM_trans_key\t{_f(v)}\t{_f(d[0])}\t{_f(d[1])}\t{_f(d[2])}" for v, d in keys]
        return out + ["ANIM_trans_end"]
    keys = sorted(a.keys, key=lambda k: k[0])
    px, py, pz = a.pivot
    # Static pivot moves use the 6-value form seen in Laminar's A330 objects [measured].
    out = [f"ANIM_trans\t{_f(px)}\t{_f(py)}\t{_f(pz)}\t{_f(px)}\t{_f(py)}\t{_f(pz)}",
           f"ANIM_rotate_begin\t{_f(a.axis[0])}\t{_f(a.axis[1])}\t{_f(a.axis[2])}\t{a.dataref}"]
    out += [f"ANIM_rotate_key\t{_f(v)}\t{_f(d)}" for v, d in keys]
    out += ["ANIM_rotate_end",
            f"ANIM_trans\t{_f(-px)}\t{_f(-py)}\t{_f(-pz)}\t{_f(-px)}\t{_f(-py)}\t{_f(-pz)}"]
    return out


@dataclass
class Obj8:
    textures: TextureSet | None
    batches: list = field(default_factory=list)
    lods: list = field(default_factory=list)     # [(near, far)]; empty = no ATTR_LOD
    comment: str = ""
    globals: list = field(default_factory=list)  # header lines such as GLOBAL_cockpit_lit

    def sorted_batches(self):
        rank = {"opaque": 0, "mask": 1, "blend": 2}
        return sorted(self.batches, key=lambda b: (b.lod, rank[b.blend], b.decal, b.order, b.name))

    def write(self, path):
        batches = self.sorted_batches()
        vbase = ibase = 0
        verts, idx, draws = [], [], []
        for b in batches:
            verts.append(np.hstack([b.positions, b.normals, b.uvs]).astype(np.float64))
            idx.append(b.indices.astype(np.int64) + vbase)
            draws.append((b, ibase, len(b.indices)))
            vbase += len(b.positions)
            ibase += len(b.indices)
        v = np.concatenate(verts) if verts else np.zeros((0, 8))
        ix = np.concatenate(idx) if idx else np.zeros(0, np.int64)

        head = ["I", "800", "OBJ", ""]
        if self.comment:
            head += [f"# {line}" for line in self.comment.splitlines()] + [""]
        tail = [g for g in self.globals if g == "BLEND_GLASS"]     # after the textures, as in Laminar's
        head += [g for g in self.globals if g not in tail]        # A330_glass_interior.obj [measured]
        t = self.textures
        # Laminar's A330: every object with a LIT texture or light levels starts with GLOBAL_cockpit_lit
        # (all its lit objects, interior and exterior [measured]); ours lacked it, and no lamp glowed in
        # sim run 7 although the trace showed lamp values at 1 (the OBJ8 spec calls it implied since
        # X-Plane 11, so this follows Laminar rather than the spec) [inferred].
        if ((t is not None and t.lit) or any(b.light for b in batches)) and "GLOBAL_cockpit_lit" not in head:
            head.append("GLOBAL_cockpit_lit")
        if t is not None:
            head.append(f"TEXTURE\t{t.albedo}")
            if t.lit:
                head.append(f"TEXTURE_LIT\t{t.lit}")
            if t.normal and t.material:
                head += [f"TEXTURE_MAP normal\t{t.normal}", f"TEXTURE_MAP material_gloss\t{t.material}",
                         "NORMAL_METALNESS"]
            elif t.normal:
                head.append(f"TEXTURE_NORMAL\t{t.normal}")
            # Laminar's A330: GLOBAL_specular 1 goes with a normal map (41 of 52 objects); 9 of the 11
            # without one have none [measured]. Without a map it made screens and flat colours chrome
            # (sim run 5: display screens, the nomat variant).
            if t.normal:
                head.append("GLOBAL_specular\t1")
        head += tail + [f"POINT_COUNTS\t{len(v)}\t0\t0\t{len(ix)}", ""]

        with open(path, "w", encoding="ascii", newline="\n") as f:
            f.write("\n".join(head) + "\n")
            np.savetxt(f, v, fmt=["VT\t%.5f", "%.5f", "%.5f", "%.4f", "%.4f", "%.4f", "%.6f", "%.6f"],
                       delimiter="\t")
            full = len(ix) // 10 * 10
            f.write("".join("IDX10\t" + "\t".join(map(str, row)) + "\n"
                            for row in ix[:full].reshape(-1, 10).tolist()))
            f.write("".join(f"IDX\t{k}\n" for k in ix[full:].tolist()))
            f.write("\n")
            by_lod = {}
            for d in draws:
                by_lod.setdefault(d[0].lod, []).append(d)
            lod_ids = range(len(self.lods)) if self.lods else [0]
            for li in lod_ids:
                if self.lods:
                    near, far = self.lods[li]
                    f.write(f"ATTR_LOD\t{_f(near)}\t{_f(far)}\n")
                self._write_state(f, by_lod.get(li, []))
        # translucent: glTF BLEND geometry. assemble.py draws such objects after all others (run 7).
        return {"vertices": len(v), "indices": len(ix), "triangles": len(ix) // 3, "batches": len(draws),
                "translucent": any(b.blend == "blend" for b in batches)}

    @staticmethod
    def _write_state(f, draws):
        # X-Plane's default state (also at the start of each LOD): blended, culled, no offset,
        # drawn, no manipulator, default LIT brightness.
        blend, cull, poly_os, hidden, light, manip = ("blend", None), True, False, False, None, None
        for b, start, count in draws:
            out = []
            want = ("mask", round(b.cutoff, 3)) if b.blend == "mask" else ("blend", None)
            if want != blend:
                out.append(f"ATTR_no_blend\t{want[1]:.3f}" if want[0] == "mask" else "ATTR_blend")
                blend = want
            if (not b.two_sided) != cull:
                cull = not b.two_sided
                out.append("ATTR_cull" if cull else "ATTR_no_cull")
            if b.decal != poly_os:
                poly_os = b.decal
                out.append(f"ATTR_poly_os\t{2 if poly_os else 0}")
            if b.hidden != hidden:
                hidden = b.hidden
                out.append("ATTR_draw_disable" if hidden else "ATTR_draw_enable")
            if b.light != light:
                light = b.light
                if light:
                    dref, nits = light
                    out.append(f"ATTR_light_level\t0\t1\t{dref}" + (f"\t{nits:g}" if nits else ""))
                else:
                    out.append("ATTR_light_level_reset")
            # Every click zone states its manipulator: each animated block in Laminar's A330_cockpit.obj
            # does, and none relies on one set before it [measured]. A control's zone spans several
            # batches (models.py: every mesh under its node).
            if b.manip or b.manip != manip:
                manip = b.manip
                out.append("\t".join(manip) if manip else "ATTR_manip_none")
            if b.screen:
                # Every screen states its device binding: ATTR_cockpit_device is sticky until
                # ATTR_no_cockpit (Laminar's Alia-250 Cockpit_screens.obj:8381-8395 [measured]), and
                # one explicit line per screen lets a variant bind a single screen by editing one line.
                d = b.device
                out.append(f"ATTR_cockpit_device\t{d[0]}\t{d[1]}\t{d[2]}\t{d[3]}" if d else "ATTR_no_cockpit")
            body = [f"# {b.name}", f"TRIS\t{start}\t{count}"]
            if b.anims:
                lines = ["ANIM_begin"]
                for a in b.anims:
                    lines += _anim_lines(a)
                body = lines + out + body + ["ANIM_end"]
            else:
                body = out + body
            f.write("\n".join(body) + "\n")
