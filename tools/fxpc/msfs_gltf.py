"""Read an MSFS-exported glTF into a neutral scene model (docs/60 stage 3, "normalise").

MSFS packs vertex data off-spec (docs/archive/01, "Vertex data packing", measured over all 3,558
cockpit primitives):
  POSITION   VEC3 float32                      as declared, metres
  NORMAL     VEC4 int8, not `normalized`       xyz / 127, w is padding
  TANGENT    VEC4 int8                         xyz / 127, w handedness (not used yet)
  TEXCOORD_n VEC2 int16                        the bits are float16
  COLOR_0    VEC4 uint16                       the bits are float16 (not used: OBJ8 has no colour)
Vertex data is interleaved; reads honour byteStride and never read past the last element.

Large buffers may be split on disk into `<name>.part01`, `.part02`, … (cockpit LOD00); `bin_dir`
points at the work folder where `fxpc ingest` joined them.
"""
import json
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

_COMP = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
_NCOMP = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}

# Extensions we understand or that do not change geometry or shading in a way OBJ8 can express.
KNOWN_EXTENSIONS = {
    "MSFT_texture_dds", "ASOBO_unique_id", "ASOBO_asset_optimized", "ASOBO_normal_map_convention",
    "ASOBO_material_draw_order", "ASOBO_material_geometry_decal", "ASOBO_material_invisible",
    "ASOBO_tags", "ASOBO_property_animation", "ASOBO_macro_light",
}


@dataclass
class Primitive:
    node: int
    node_name: str
    material: int
    positions: np.ndarray      # (n, 3) float32, world space (glTF axes)
    normals: np.ndarray        # (n, 3) float32, world space, unit
    uvs: np.ndarray            # (n, 2) float32, glTF convention (v down)
    indices: np.ndarray        # (m*3,) uint32; MSFS fronts are clockwise, unlike the glTF spec [measured]
    mirrored: bool = False     # world matrix has negative determinant: winding is flipped


@dataclass
class Scene:
    path: Path
    gltf: dict
    world: dict                         # node index -> 4x4 world matrix
    animated_nodes: set = field(default_factory=set)
    unknown_extensions: list = field(default_factory=list)

    @property
    def materials(self):
        return self.gltf.get("materials", [])

    def node_name(self, i):
        return self.gltf["nodes"][i].get("name", f"node{i}")


def _trs_matrix(node):
    if "matrix" in node:
        return np.array(node["matrix"], dtype=np.float64).reshape(4, 4).T  # column-major
    tx, ty, tz = node.get("translation", (0.0, 0.0, 0.0))
    qx, qy, qz, qw = node.get("rotation", (0.0, 0.0, 0.0, 1.0))
    sx, sy, sz = node.get("scale", (1.0, 1.0, 1.0))
    r = np.array([
        [1 - 2 * (qy * qy + qz * qz), 2 * (qx * qy - qz * qw), 2 * (qx * qz + qy * qw)],
        [2 * (qx * qy + qz * qw), 1 - 2 * (qx * qx + qz * qz), 2 * (qy * qz - qx * qw)],
        [2 * (qx * qz - qy * qw), 2 * (qy * qz + qx * qw), 1 - 2 * (qx * qx + qy * qy)],
    ])
    m = np.eye(4)
    m[:3, :3] = r * np.array([sx, sy, sz])
    m[:3, 3] = (tx, ty, tz)
    return m


def _load_buffers(gltf, gltf_path, bin_dir):
    out = []
    for buf in gltf["buffers"]:
        name = Path(buf["uri"].replace("\\", "/")).name
        candidates = [gltf_path.parent / name]
        if bin_dir is not None:
            candidates.insert(0, Path(bin_dir) / name)
        for c in candidates:
            if c.exists():
                data = c.read_bytes()
                break
        else:
            parts = sorted(gltf_path.parent.glob(name + ".part*"))
            if not parts:
                raise FileNotFoundError(f"buffer {name} for {gltf_path}")
            data = b"".join(p.read_bytes() for p in parts)  # plain byte split (docs/archive/01)
        if len(data) != buf["byteLength"]:
            raise ValueError(f"{name}: {len(data)} bytes, glTF declares {buf['byteLength']}")
        out.append(data)
    return out


class Reader:
    def __init__(self, gltf_path, bin_dir=None):
        self.path = Path(gltf_path)
        self.gltf = json.loads(self.path.read_text(encoding="utf-8"))
        self.buffers = _load_buffers(self.gltf, self.path, bin_dir)

    def accessor(self, idx, semantic=None):
        """Decode one accessor to a float32/uint32 array, applying the MSFS packing rules."""
        acc = self.gltf["accessors"][idx]
        bv = self.gltf["bufferViews"][acc["bufferView"]]
        dtype = np.dtype(_COMP[acc["componentType"]]).newbyteorder("<")
        n = _NCOMP[acc["type"]]
        count = acc["count"]
        elem = dtype.itemsize * n
        stride = bv.get("byteStride") or elem
        start = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
        buf = self.buffers[bv.get("buffer", 0)]
        if count and start + (count - 1) * stride + elem > len(buf):
            raise ValueError(f"accessor {idx} runs past its buffer")
        rows = np.ndarray((count,), dtype=np.dtype((np.void, elem)), buffer=buf, offset=start,
                          strides=(stride,)).copy()
        raw = rows.view(dtype).reshape(count, n) if n > 1 else rows.view(dtype)
        ct = acc["componentType"]
        if semantic in ("NORMAL", "TANGENT") and ct == 5120:
            v = raw[:, :3].astype(np.float32) / 127.0
            return v
        if semantic and semantic.startswith(("TEXCOORD", "COLOR")) and ct in (5122, 5123):
            return raw.view(np.float16).astype(np.float32).reshape(count, n)
        if semantic is None and ct in (5121, 5123, 5125):
            return raw.astype(np.uint32)
        if acc.get("normalized"):
            info = np.iinfo(dtype)
            return np.maximum(raw.astype(np.float32) / info.max, -1.0)
        return raw.astype(np.float32)

    def animation(self, name):
        """{node index: {path: (times, values)}} for the glTF animation called `name`, or None."""
        for anim in self.gltf.get("animations", []):
            if anim.get("name") != name:
                continue
            out = {}
            for ch in anim.get("channels", []):
                tgt = ch.get("target", {})
                if "node" not in tgt:
                    continue
                smp = anim["samplers"][ch["sampler"]]
                times = self.accessor(smp["input"]).reshape(-1)
                vals = self.accessor(smp["output"])
                out.setdefault(tgt["node"], {})[tgt["path"]] = (times, vals, smp.get("interpolation", "LINEAR"))
            return out
        return None

    def scene(self):
        g = self.gltf
        nodes = g.get("nodes", [])
        world = {}
        roots = g["scenes"][g.get("scene", 0)]["nodes"]
        stack = [(r, np.eye(4)) for r in roots]
        while stack:
            i, parent = stack.pop()
            m = parent @ _trs_matrix(nodes[i])
            world[i] = m
            stack.extend((c, m) for c in nodes[i].get("children", []))
        animated = set()
        for anim in g.get("animations", []):
            for ch in anim.get("channels", []):
                if "node" in ch.get("target", {}):
                    animated.add(ch["target"]["node"])
        used = set(g.get("extensionsUsed", []))
        return Scene(self.path, g, world, animated, sorted(used - KNOWN_EXTENSIONS))

    def skin_weights(self, attrs):
        """JOINTS_0/WEIGHTS_0 as (n,4) int / (n,4) float.

        Off-spec case [measured: A380_WINGS 5 primitives, A380_FUSELAGE 4]: WEIGHTS_0 is a SCALAR
        float32, i.e. one weight per vertex. It is read as the weight of the first joint.
        """
        joints = self.accessor(attrs["JOINTS_0"], "JOINTS_0").astype(np.int64)
        w = self.accessor(attrs["WEIGHTS_0"], "WEIGHTS_0")
        if w.ndim == 1:
            w = np.stack([w, np.zeros_like(w), np.zeros_like(w), np.zeros_like(w)], axis=1)
        s = w.sum(axis=1, keepdims=True)
        return joints.reshape(-1, 4), w / np.where(s > 0, s, 1)

    def joint_matrices(self, scene, skin_idx):
        skin = self.gltf["skins"][skin_idx]
        n = len(skin["joints"])
        if "inverseBindMatrices" in skin:
            ibm = self.accessor(skin["inverseBindMatrices"]).reshape(n, 4, 4).transpose(0, 2, 1)
        else:
            ibm = np.tile(np.eye(4), (n, 1, 1))
        return np.stack([scene.world.get(j, np.eye(4)) @ ibm[k] for k, j in enumerate(skin["joints"])])

    def bind_frame(self, scene, node_idx, skin_idx, pos, joints, weights):
        """Frame in which a skinned primitive's vertices are stored.

        The glTF spec puts them in world space at bind time. Some MSFS-exported skins do not
        [measured: A380_FUSELAGE horizontal stabiliser Cube.099/.369, whose joints all satisfy
        joint_world @ inverseBind = I, yet the raw vertices lie 30 m from those joints, turned 90°;
        in the world frame of the ancestor node `Bone` they sit exactly on them]. The convention is
        not documented, so candidates (identity, then each ancestor's world matrix) are scored by the
        median distance from each vertex to its dominant joint; an ancestor must beat the spec
        reading by half. Returns (matrix, ancestor name or None).
        """
        g = self.gltf
        skin = g["skins"][skin_idx]
        jpos = np.array([scene.world.get(j, np.eye(4))[:3, 3] for j in skin["joints"]] +
                        [scene.world[node_idx][:3, 3]])
        dom = jpos[np.minimum(joints[np.arange(len(joints)), weights.argmax(axis=1)], len(jpos) - 1)]
        parent = getattr(self, "_parent", None)
        if parent is None:
            parent = self._parent = {c: k for k, n in enumerate(g["nodes"]) for c in n.get("children", [])}
        p = pos.astype(np.float64)

        def score(m):
            return float(np.median(np.linalg.norm(p @ m[:3, :3].T + m[:3, 3] - dom, axis=1)))

        best = (score(np.eye(4)), np.eye(4), None)
        spec = best[0]
        j = parent.get(node_idx)
        while j is not None:
            d = score(scene.world[j])
            if d < best[0] and d < spec * 0.5:
                best = (d, scene.world[j], g["nodes"][j].get("name", f"node{j}"))
            j = parent.get(j)
        return best[1], best[2]

    def primitives(self, scene):
        """Yield every mesh primitive in world space at the rest pose.

        Skinned meshes are posed with linear blend skinning; per the glTF spec their node transform is
        ignored. Also yields ("skip" | "note", node, reason) tuples for the coverage report.
        """
        g = self.gltf
        for i, m in scene.world.items():
            node = g["nodes"][i]
            if "mesh" not in node:
                continue
            nm = np.linalg.inv(m[:3, :3]).T
            mirrored = bool(np.linalg.det(m[:3, :3]) < 0)
            jm = self.joint_matrices(scene, node["skin"]) if "skin" in node else None
            for prim in g["meshes"][node["mesh"]]["primitives"]:
                if prim.get("mode", 4) != 4:
                    yield ("skip", i, f"primitive mode {prim.get('mode')} (not triangles)")
                    continue
                attrs = prim["attributes"]
                pos = self.accessor(attrs["POSITION"], "POSITION")
                cnt = len(pos)
                nrm = (self.accessor(attrs["NORMAL"], "NORMAL") if "NORMAL" in attrs
                       else np.tile(np.float32([0, 1, 0]), (cnt, 1)))
                uv = (self.accessor(attrs["TEXCOORD_0"], "TEXCOORD_0") if "TEXCOORD_0" in attrs
                      else np.zeros((cnt, 2), np.float32))
                idx = (self.accessor(prim["indices"]) if "indices" in prim
                       else np.arange(cnt, dtype=np.uint32))
                # MSFS packs some primitives into shared buffers; extras.ASOBO_primitive gives each
                # its slice like a D3D DrawIndexed call: indices [StartIndex, +3*PrimitiveCount),
                # local to BaseVertexIndex, VertexCount vertices [measured: A380_COCKPIT_LOD00 9 of
                # 3,558 primitives, A380_FUSELAGE 4 of 697; local index max < VertexCount in all].
                ap = prim.get("extras", {}).get("ASOBO_primitive")
                vsel = None
                if ap and "PrimitiveCount" in ap:
                    s0, n = int(ap.get("StartIndex", 0)), int(ap["PrimitiveCount"])
                    b, vc = int(ap.get("BaseVertexIndex", 0)), int(ap.get("VertexCount", cnt))
                    if not (s0 == 0 and b == 0 and 3 * n == len(idx)):
                        idx = idx[s0:s0 + 3 * n].astype(np.int64)
                        vsel = slice(b, b + vc)
                        pos, nrm, uv = pos[vsel], nrm[vsel], uv[vsel]
                        cnt = len(pos)
                if jm is not None and "JOINTS_0" in attrs:
                    joints, weights = self.skin_weights(attrs)
                    if vsel is not None:
                        joints, weights = joints[vsel], weights[vsel]
                    frame, fname = self.bind_frame(scene, i, node["skin"], pos, joints, weights)
                    if fname:
                        yield ("note", i, f"skinned vertices read in the frame of ancestor {fname} [inferred]")
                    pos = (pos.astype(np.float64) @ frame[:3, :3].T + frame[:3, 3]).astype(np.float32)
                    nrm = (nrm.astype(np.float64) @ np.linalg.inv(frame[:3, :3])).astype(np.float32)
                    # Joint index == joint count appears on 4 wing primitives [measured]; read as the
                    # mesh node's own transform [inferred] and reported.
                    jx = np.concatenate([jm, m[None]], axis=0)
                    if joints.max(initial=0) > len(jm):
                        yield ("skip", i, "skin joint index out of range")
                        continue
                    if joints.max(initial=0) == len(jm):
                        yield ("note", i, "skin joint index == joint count; used the node transform")
                    # Per-vertex blended matrix: sum_k w_k * J[joint_k]
                    vm = np.einsum("vk,vkij->vij", weights, jx[joints])
                    p4 = np.concatenate([pos.astype(np.float64), np.ones((cnt, 1))], axis=1)
                    wpos = np.einsum("vij,vj->vi", vm, p4)[:, :3].astype(np.float32)
                    wn = np.einsum("vij,vj->vi", vm[:, :3, :3], nrm.astype(np.float64))
                    dom = jx[joints[np.arange(cnt), weights.argmax(axis=1)]]
                    mirrored = bool(np.median(np.linalg.det(dom[:, :3, :3])) < 0)
                else:
                    wpos = (pos.astype(np.float64) @ m[:3, :3].T + m[:3, 3]).astype(np.float32)
                    wn = nrm.astype(np.float64) @ nm.T
                ln = np.linalg.norm(wn, axis=1, keepdims=True)
                wn = (wn / np.where(ln > 0, ln, 1)).astype(np.float32)
                yield Primitive(i, scene.node_name(i), prim.get("material", -1), wpos, wn,
                                uv.astype(np.float32), idx.astype(np.uint32), mirrored)
