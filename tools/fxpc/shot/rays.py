"""Ray-cast through an aircraft's OBJ8 files (static pose: ANIM ignored) and list what each ray hits.

usage: python -m fxpc.shot.rays OBJECTS_DIR EYE_X,Y,Z TARGET_X,Y,Z [TARGET ...] [--grep TEXT]
OBJ coordinates (m; x right, y up, z aft). 'front' = the ray meets the side X-Plane draws (the winding
normal points against the vertex normals, as in Laminar's objects; see check.winding_share).
"""
import sys
from pathlib import Path

import numpy as np


def load(p):
    V, I, B = [], [], []
    st = {}
    cm = ""
    for line in open(p, errors="replace"):
        t = line.split()
        if not t:
            continue
        k = t[0]
        if k == "VT":
            V.append([float(x) for x in t[1:9]])
        elif k == "IDX10":
            I += [int(x) for x in t[1:]]
        elif k == "IDX":
            I.append(int(t[1]))
        elif k == "#":
            cm = " ".join(t[1:])
        elif k == "TRIS":
            B.append((int(t[1]), int(t[2]), dict(st), cm))
        elif k.startswith("ATTR_") or k.startswith("ANIM_hide") or k.startswith("ANIM_show"):
            st[k] = " ".join(t[1:])
    return np.array(V), np.array(I, dtype=int), B


def main(argv):
    grep = None
    if "--grep" in argv:
        i = argv.index("--grep")
        grep = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    d, eye = Path(argv[0]), np.array([float(x) for x in argv[1].split(",")])
    objs = {p.name: load(p) for p in sorted(d.glob("*.obj"))}
    for tg in argv[2:]:
        tgt = np.array([float(x) for x in tg.split(",")])
        dvec = tgt - eye
        L = np.linalg.norm(dvec)
        dvec /= L
        print(f"\n=== ray to {tgt} (dist {L:.3f} m)")
        hits = []
        for name, (V, I, B) in objs.items():
            if not len(V):
                continue
            for s, c, at, cm in B:
                idx = I[s:s + c].reshape(-1, 3)
                P0, P1, P2 = V[idx[:, 0], :3], V[idx[:, 1], :3], V[idx[:, 2], :3]
                e1, e2 = P1 - P0, P2 - P0
                h = np.cross(dvec, e2)
                a = (e1 * h).sum(1)
                ok = np.abs(a) > 1e-12
                f = np.where(ok, 1 / np.where(ok, a, 1), 0)
                sv = eye - P0
                u = f * (sv * h).sum(1)
                q = np.cross(sv, e1)
                v = f * (q * dvec).sum(1)
                t = f * (e2 * q).sum(1)
                m = ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0) & (t < L + 0.5)
                for j in np.nonzero(m)[0]:
                    vn = V[idx[j], 3:6].sum(0)
                    facing = (vn @ dvec) < 0          # the ray meets the side the normals point to
                    hits.append((t[j], name, cm, "front" if facing else "back", at))
        for h in sorted(hits):
            if grep and grep not in h[1] and grep not in h[2]:
                continue
            attrs = {k: v for k, v in h[4].items() if k not in ("ATTR_cull",)}
            print(f"  {h[0]:.4f}  {h[3]:5s}  {h[1]}  [{h[2]}]  {attrs}")


if __name__ == "__main__":
    main(sys.argv[1:])
