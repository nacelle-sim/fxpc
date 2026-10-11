"""Where the converted aircraft sits in the base .acf (docs/60 stage 5), baked into the geometry.

Sim run 3 (2026-10-08) showed the A380 floating with its gear up and click zones off their buttons.
Causes: the glTF rest pose has the gear retracted [measured: body gear lowest point -1.94 m at rest,
-4.76 m extended]; the old alignment compared raw OBJ vertices of Laminar's animated gear (stored
relative to animation pivots, so meaningless); and per-object .acf offsets may not apply to cockpit
objects the way they do to the others [inferred]. So the offset is now computed from data and added
to every vertex, pivot, light and the eye point; the .acf attaches every object at 0.

  ground  = base .acf main gear contact: _gear_y - _leg_len - _tire_radius + half of
            _strut_max_wgt_def as static compression [assumption], feet [inferred units]
  A380    = gear posed fully extended (the gear ASOBO_GT_Anim codes evaluated at gear position 100,
            compression 0): lowest point and the mean z of the contact patch (lowest 0.25 m)
  offset  = (0, ground_y - A380 lowest point, base main-gear z - A380 main-gear contact z)
"""
import copy
import re
import subprocess
from pathlib import Path

import numpy as np

from .msfs_gltf import Reader
from .rpn import LUA_PRELUDE, translate

FT = 0.3048
AXES = np.array([-1.0, 1.0, -1.0])


def base_gear(acf_path):
    text = Path(acf_path).read_text(errors="replace")
    gear = {}
    for m in re.finditer(r"^P _gear/(\d+)/(_gear_x|_gear_y|_gear_z|_leg_len|_tire_radius|_strut_max_wgt_def) (\S+)",
                         text, re.M):
        gear.setdefault(int(m.group(1)), {})[m.group(2)] = float(m.group(3))
    mains = [g for g in gear.values() if abs(g.get("_gear_x", 0)) > 1.0 and g.get("_leg_len", 0) > 0]
    if not mains:
        return None
    ground_ft = np.mean([g["_gear_y"] - g["_leg_len"] - g["_tire_radius"] + 0.5 * g.get("_strut_max_wgt_def", 0)
                         for g in mains])
    z_ft = np.mean([g["_gear_z"] for g in mains])
    return {"ground_y_m": ground_ft * FT, "main_z_m": z_ft * FT, "mains": len(mains)}


def anim_fraction(code, length=100.0):
    """Evaluate an ASOBO_GT_Anim ANIM_CODE with the gear down and uncompressed, via LuaJIT."""
    def var(kind, name, unit=""):
        if kind == "L" and re.search(r"GEAR_(LEFT|RIGHT|CENTER)_POSITION", name):
            return "100"
        if kind == "A" and "CONTACT POINT COMPRESSION" in name.upper():
            return "0"
        return None
    _, expr = translate(code, var)
    out = subprocess.run(["luajit", "-e", LUA_PRELUDE + f"print({expr})"], capture_output=True, text=True,
                         check=True).stdout
    return float(out) / length


def posed_scene(reader, fracs):
    """Scene with each animation in `fracs` (name -> 0..1 of its key range) applied to node TRS."""
    g2 = copy.deepcopy(reader.gltf)
    for name, frac in fracs.items():
        ch = reader.animation(name)
        if not ch:
            continue
        tmax = max(float(c[0].max()) for paths in ch.values() for c in paths.values())
        t = frac * tmax
        for ni, paths in ch.items():
            for path, (times, vals, _) in paths.items():
                k = np.searchsorted(times, t)
                if k <= 0:
                    v = vals[0]
                elif k >= len(times):
                    v = vals[-1]
                else:
                    w = (t - times[k - 1]) / max(times[k] - times[k - 1], 1e-9)
                    v = vals[k - 1] * (1 - w) + vals[k] * w
                    if path == "rotation":
                        v = v / np.linalg.norm(v)
                g2["nodes"][ni][path] = np.asarray(v, dtype=float).tolist()
    orig = reader.gltf
    reader.gltf = g2
    try:
        scene = reader.scene()
    finally:
        reader.gltf = orig
    return scene, g2


def extended_gear(parts, gear_uses, skip_reason):
    """Lowest point and contact-patch z (X-Plane axes, m) of the main gear posed extended."""
    fracs = {u.params["ANIM_NAME"]: anim_fraction(u.params["ANIM_CODE"], float(u.params.get("ANIM_LENGTH", 100)))
             for u in gear_uses if u.params.get("ANIM_NAME") and u.params.get("ANIM_CODE")}
    pts = []
    for part in parts:
        if not part.name.startswith(("A380_GEAR_BODY", "A380_GEAR_WING")):
            continue
        r = Reader(part.lods[0].path)
        scene, g2 = posed_scene(r, fracs)
        orig = r.gltf
        r.gltf = g2
        try:
            for prim in r.primitives(scene):
                if isinstance(prim, tuple):
                    continue
                mat = g2["materials"][prim.material] if prim.material >= 0 else {}
                if skip_reason(prim.node_name, mat):
                    continue
                pts.append(prim.positions * AXES)
        finally:
            r.gltf = orig
    if not pts:
        return None, fracs
    p = np.concatenate(pts)
    low = p[:, 1].min()
    patch = p[p[:, 1] < low + 0.25]
    return {"lowest_y": float(low), "contact_z": float(patch[:, 2].mean())}, fracs


def compute(base_acf, parts, gear_uses, skip_reason, log=print):
    bg = base_gear(base_acf)
    gear, fracs = extended_gear(parts, gear_uses, skip_reason)
    if bg is None or gear is None:
        log("placement: base gear or A380 gear not found; offset 0")
        return np.zeros(3), {}
    off = np.array([0.0, bg["ground_y_m"] - gear["lowest_y"], bg["main_z_m"] - gear["contact_z"]])
    info = {"offset_m": off.round(3).tolist(), "base": bg, "a380_gear_extended": gear,
            "gear_fractions": {k: round(v, 3) for k, v in fracs.items()}}
    log(f"placement: offset {off.round(2).tolist()} m (base ground {bg['ground_y_m']:.2f} m, main gear z "
        f"{bg['main_z_m']:.2f} m; A380 extended wheels {gear['lowest_y']:.2f} m at z {gear['contact_z']:.2f} m)")
    return off, info
