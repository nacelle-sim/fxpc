"""Exterior lights: MSFS [LIGHTS] lightdefs -> X-Plane LIGHT_PARAM airplane_* lights (Lights.obj).

Source: Part_Interior_Cockpit/config/systems.cfg `lightdef.N=Type:..#Index:..#LocalPosition:z,x,y
(feet from the datum)#LocalRotation:..#EffectFile:..#Node:..` [measured]. Types [sourced: MSFS 2024
SDK systems.cfg]: 1 beacon, 2 strobe, 3 navigation, 5 landing, 6 taxi (4, 10-12 interior; 13 ambient).
One MSFS light is several effect layers (…Glare, …Ambient, …Vol); one X-Plane light is emitted per
(node, type). Position: the node's world position (all exterior LOD0 models) + LocalPosition offset.

X-Plane side: `LIGHT_PARAM airplane_<type>_bb|_pm x y z R G B INDEX INTENSITY DX DY DZ WIDTH`
(Resources/bitmaps/world/lites/lights.txt) [measured]. Colours, intensities and widths are Laminar's
A330 values per type [measured, A330 objects]; directions are per type in world axes [inferred]:
nav red/green outward-forward, tail/white aft, landing/taxi forward 5° down. The sim's own light
switches drive them until the cockpit light switches are bound (glue).
"""
import math
import re
from pathlib import Path

import numpy as np

from .models import AXES
from .msfs_gltf import Reader

FT = 0.3048
WHITE = (0.94730663, 0.82278603, 0.7230553)          # A330 "white" (nav tail, generic)
A330 = {   # name: (R, G, B, intensity, width)      [measured: A330 objects]
    "nav_red": ((1, 0, 0), "3000cd", 0.043619335),
    "nav_green": ((0.020288363, 0.73791075, 0.36130685), "3000cd", 0.043619335),
    "nav_white": (WHITE, "3000cd", 0.043619335),
    "beacon": ((1, 0, 0), "40000cd", 1),
    "strobe": ((1, 1, 1), "100000cd", 0.043619335),
    "landing": ((0.76052475, 0.65837479, 0.57758057), "765000cd", 0.97629601),
    "taxi": (WHITE, "65000cd", 0.92387953),
}
FWD_DOWN = (0.0, -math.sin(math.radians(5)), -math.cos(math.radians(5)))


def parse_lightdefs(text):
    out = []
    for m in re.finditer(r"^\s*lightdef\.(\d+)\s*=\s*([^;\n]*)", text, re.M):
        d = {}
        for kv in m.group(2).split("#"):
            if ":" in kv:
                k, v = kv.split(":", 1)
                d[k.strip()] = v.strip()
        d["_id"] = int(m.group(1))
        out.append(d)
    return out


def _classify(d, x_xp):
    t, eff = int(d.get("Type", 0)), d.get("EffectFile", "")
    if any(s in eff for s in ("Glare", "Ambient", "Vol", "FX")):
        return None                                   # effect layers of a light emitted elsewhere
    left = x_xp < 0
    if t == 1:
        return "beacon", (0.0, 0.0, 0.0)
    if t == 2:
        if abs(x_xp) < 1.0:
            return "strobe", (0.0, 0.0, 1.0)
        return "strobe", (-1.0 if left else 1.0, 0.0, 0.0)
    if t == 3:
        if "Red" in eff:
            return "nav_red", (-0.57, 0.0, -0.82)
        if "Green" in eff:
            return "nav_green", (0.57, 0.0, -0.82)
        return "nav_white", (0.0, 0.0, 1.0)
    if t == 5:
        return ("taxi" if "Taxi" in eff else "landing"), FWD_DOWN
    if t == 6:
        return "taxi", FWD_DOWN
    return None


def build(up, parts, out_objects, log=print, offset=(0.0, 0.0, 0.0)):
    cfg = up.resolve("attachments/flybywire/Part_Interior_Cockpit/config/systems.cfg")
    defs = parse_lightdefs(cfg.read_text(errors="replace")) if cfg else []
    node_pos = {}
    for part in parts:
        if part.interior or part.lods[0].path is None:
            continue
        r = Reader(part.lods[0].path)
        s = r.scene()
        for i, n in enumerate(r.gltf.get("nodes", [])):
            if n.get("name", "").startswith(("LIGHT_", "LIGHT_AMBIENT")) and i in s.world:
                node_pos.setdefault(n["name"], s.world[i][:3, 3])
    lines, seen, report = [], set(), {"emitted": 0, "effect_layers": 0, "interior": 0, "no_node": []}
    landing_index = {}
    for d in defs:
        t = int(d.get("Type", 0))
        if t in (4, 10, 11, 12, 13):
            report["interior"] += 1
            continue
        node = d.get("Node")
        lp = [float(v) for v in d.get("LocalPosition", "0,0,0").split(",")]
        off_gltf = np.array([-lp[1], lp[2], lp[0]]) * FT       # MSFS z,x,y (x right) -> glTF
        if node:
            if node not in node_pos:
                report["no_node"].append(node)
                continue
            pos = (node_pos[node] + off_gltf) * AXES + np.asarray(offset)
        else:
            pos = off_gltf * AXES + np.asarray(offset)
        kind = _classify(d, pos[0])
        if kind is None:
            report["effect_layers"] += 1
            continue
        name, direction = kind
        key = (node or d["_id"], name)
        if key in seen:
            continue
        seen.add(key)
        rgb, cd, width = A330[name]
        index = 0
        if name in ("landing", "taxi"):
            index = landing_index.setdefault((name, node), sum(1 for k in landing_index if k[0] == name))
        xp_name = "airplane_" + name.split("_")[0]
        lines.append(f"# lightdef.{d['_id']} {d.get('EffectFile', '')} @ {node or 'LocalPosition'}")
        for suffix in ("bb", "pm"):
            lines.append(f"LIGHT_PARAM\t{xp_name}_{suffix}\t{pos[0]:.4f}\t{pos[1]:.4f}\t{pos[2]:.4f}\t"
                         f"{rgb[0]:.6g}\t{rgb[1]:.6g}\t{rgb[2]:.6g}\t{index}\t{cd}\t"
                         f"{direction[0]:.4g}\t{direction[1]:.4g}\t{direction[2]:.4g}\t{width:.6g}")
        report["emitted"] += 1
    if lines:
        p = Path(out_objects) / "A380_LIGHTS.obj"
        p.write_text("I\n800\nOBJ\n\n# FXPC exterior lights from FBW A380X systems.cfg [LIGHTS] (GPLv3 data).\n"
                     "POINT_COUNTS\t0\t0\t0\t0\n\n" + "\n".join(lines) + "\n")
        log(f"lights: {report['emitted']} X-Plane lights -> {p.name} ({report['effect_layers']} MSFS effect "
            f"layers merged, {report['interior']} interior lights for later, missing nodes: {report['no_node']})")
    return report
