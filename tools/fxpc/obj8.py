"""OBJ8 writer (docs/60 stage 4a).

Follows the OBJ8 spec (https://developer.x-plane.com/article/obj8-file-format-specification/):
  - "The front of the triangle is the face where the vertices appear in clockwise sequence." [sourced]
  - texture t runs bottom -> top [sourced]
  - one TEXTURE / TEXTURE_MAP set per file; ATTR_* state is sticky (docs/archive/04) [measured]
Header layout copied from Laminar's A330 objects (`A330_fuselage_A.obj`) [measured].

Batches arrive already in X-Plane axes, with clockwise winding and X-Plane UVs.
"""
from dataclasses import dataclass, field

import numpy as np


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


@dataclass
class TextureSet:
    albedo: str
    normal: str | None = None
    material: str | None = None
    lit: str | None = None


@dataclass
class Obj8:
    textures: TextureSet
    batches: list = field(default_factory=list)
    comment: str = ""

    def sorted_batches(self):
        rank = {"opaque": 0, "mask": 1, "blend": 2}
        return sorted(self.batches, key=lambda b: (rank[b.blend], b.decal, b.order, b.name))

    def write(self, path):
        batches = self.sorted_batches()
        vbase = 0
        verts, idx, draws = [], [], []
        ibase = 0
        for b in batches:
            verts.append(np.hstack([b.positions, b.normals, b.uvs]).astype(np.float64))
            idx.append(b.indices.astype(np.int64) + vbase)
            draws.append((b, ibase, len(b.indices)))
            vbase += len(b.positions)
            ibase += len(b.indices)
        v = np.concatenate(verts) if verts else np.zeros((0, 8))
        ix = np.concatenate(idx) if idx else np.zeros(0, np.int64)

        t = self.textures
        head = ["I", "800", "OBJ", ""]
        if self.comment:
            head += [f"# {line}" for line in self.comment.splitlines()] + [""]
        head.append(f"TEXTURE\t{t.albedo}")
        if t.lit:
            head.append(f"TEXTURE_LIT\t{t.lit}")
        if t.normal and t.material:
            head += [f"TEXTURE_MAP normal\t{t.normal}", f"TEXTURE_MAP material_gloss\t{t.material}",
                     "NORMAL_METALNESS"]
        elif t.normal:
            head.append(f"TEXTURE_NORMAL\t{t.normal}")
        head += ["GLOBAL_specular\t1", f"POINT_COUNTS\t{len(v)}\t0\t0\t{len(ix)}", ""]

        with open(path, "w", encoding="ascii", newline="\n") as f:
            f.write("\n".join(head) + "\n")
            # VT x y z nx ny nz s t
            np.savetxt(f, v, fmt=["VT\t%.5f", "%.5f", "%.5f", "%.4f", "%.4f", "%.4f", "%.6f", "%.6f"],
                       delimiter="\t")
            full = len(ix) // 10 * 10
            f.write("".join("IDX10\t" + "\t".join(map(str, row)) + "\n"
                            for row in ix[:full].reshape(-1, 10).tolist()))
            f.write("".join(f"IDX\t{k}\n" for k in ix[full:].tolist()))
            f.write("\n")
            # X-Plane's default state is blended, back-face culled, no polygon offset.
            blend, cull, poly_os = ("blend", None), True, False
            for b, start, count in draws:
                want = ("mask", round(b.cutoff, 3)) if b.blend == "mask" else ("blend", None)
                if want != blend:
                    f.write(f"ATTR_no_blend\t{want[1]:.3f}\n" if want[0] == "mask" else "ATTR_blend\n")
                    blend = want
                if (not b.two_sided) != cull:
                    cull = not b.two_sided
                    f.write("ATTR_cull\n" if cull else "ATTR_no_cull\n")
                if b.decal != poly_os:
                    poly_os = b.decal
                    f.write(f"ATTR_poly_os\t{2 if poly_os else 0}\n")
                f.write(f"# {b.name}\nTRIS\t{start}\t{count}\n")
        return {"vertices": len(v), "indices": len(ix), "triangles": len(ix) // 3, "batches": len(draws)}
