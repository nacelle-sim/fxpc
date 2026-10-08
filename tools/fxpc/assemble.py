"""Stage 5: assemble the .acf (docs/60 §2).

The .acf is a text file of `P <key> <value>` properties [measured: Laminar A330.acf]. Attached objects
are `_obja/count` plus 13 fields per object (`_obj_flags`, `_v10_att_file_stl`, offsets, …); the
pilot eye point is `acf/_pe_xyz/0..2`. Lengths are in feet [inferred: A330 values, e.g. gear z
103.8 for a 63.7 m aircraft].

Base aircraft, in order of preference:
  1. overlays/base.acf — the hand-built Plane Maker base (flight model; docs/60 "hand-tuned"). Not
     made yet.
  2. TEST SHELL: Laminar's A330 .acf from the local X-Plane install, with its objects replaced by
     ours and the A380 placed on the A330's gear. For rendering and cockpit tests only: the flight
     model, weights and systems are the A330's. Written to out/ only; never committed or shared
     (Laminar's file).
Object flags copy the A330's measured roles: exterior 24, cockpit visual 13, click object 2053 (the
A330's only clickable cockpit object) [inferred meaning; measured values].
"""
import re
import shutil
from pathlib import Path

import numpy as np

FT = 0.3048
FLAGS = {"exterior": 24, "cockpit": 13, "click": 2053}


def _vt_extent(obj, pred=None):
    pts = []
    with open(obj) as f:
        for ln in f:
            if ln.startswith("VT"):
                pts.append(ln.split()[1:4])
    a = np.array(pts, dtype=float)
    return a


def _role(name, interior_parts):
    if name.endswith("_CLICK.obj"):
        return "click"
    return "cockpit" if any(name.startswith(p + "_") for p in interior_parts) else "exterior"


def assemble(out, xplane, interior_parts, eye_xp_m, overlays, log=print):
    root = Path(out) / "FXPC_A380X"
    objects = sorted((root / "objects").glob("*.obj"))
    base = Path(overlays) / "base.acf"
    shell = False
    if not base.exists():
        base = Path(xplane) / "Aircraft/Laminar Research/Airbus A330-300/A330.acf"
        shell = True
    lines = base.read_text(errors="replace").splitlines()

    offset = np.zeros(3)                       # metres, X-Plane axes, applied to every object
    if shell:
        a330 = Path(xplane) / "Aircraft/Laminar Research/Airbus A330-300/objects/A330_main_gear.obj"
        ours = [o for o in objects if o.name.startswith(("A380_GEAR_BODY", "A380_GEAR_WING"))]
        if a330.exists() and ours:
            g330 = _vt_extent(a330)
            g380 = np.concatenate([_vt_extent(o) for o in ours])
            offset[1] = g330[:, 1].min() - g380[:, 1].min()          # wheel bottoms level
            offset[2] = g330[:, 2].mean() - g380[:, 2].mean()        # main gear centroids aligned
    off_ft = offset / FT

    keep = [ln for ln in lines if not ln.startswith("P _obja/")]
    entries = []
    for i, o in enumerate(objects):
        role = _role(o.name, interior_parts)
        fields = {"_obj_flags": FLAGS[role], "_v10_att_body": -1, "_v10_att_file_stl": o.name,
                  "_v10_att_gear": -1, "_v10_att_phi_ref": "0.000000000", "_v10_att_psi_ref": "0.000000000",
                  "_v10_att_the_ref": "0.000000000", "_v10_att_wing": -1,
                  "_v10_att_x_acf_prt_ref": f"{off_ft[0]:.9f}", "_v10_att_y_acf_prt_ref": f"{off_ft[1]:.9f}",
                  "_v10_att_z_acf_prt_ref": f"{off_ft[2]:.9f}", "_v10_is_internal": 0,
                  "_v10_steers_with_gear": 0}
        entries += [f"P _obja/{i}/{k} {v}" for k, v in fields.items()]
    entries.append(f"P _obja/count {len(objects)}")
    eye_ft = (np.asarray(eye_xp_m) + offset) / FT
    sets = {"acf/_pe_xyz/0": eye_ft[0], "acf/_pe_xyz/1": eye_ft[1], "acf/_pe_xyz/2": eye_ft[2],
            "acf/_pe_xyz_copilot/0": -eye_ft[0], "acf/_pe_xyz_copilot/1": eye_ft[1],
            "acf/_pe_xyz_copilot/2": eye_ft[2],
            "acf/_name": "FXPC A380X" + (" (TEST SHELL: A330 flight model)" if shell else ""),
            "acf/_studio": "FXPC (conversion of FlyByWire Simulations A380X)",
            "acf/_descrip": "Unofficial FBW A380X conversion; CC BY-NC 4.0 models; not for distribution",
            "acf/_ICAO": "A388"}
    if shell:
        # acf/_autopilot_logic 12 is unique to the A330 among Laminar aircraft; 0 is what the
        # Citation X uses [measured]. Run 2 showed it is not what triggers the MCDU check, but the
        # shell has no Airbus autopilot to offer either, so it stays 0 [inferred].
        sets["acf/_autopilot_logic"] = 0
        # acf/_airbus_FBW 3 is A330-only (every other Laminar aircraft has 0) [measured]. The shell
        # is for rendering and cockpit tests, so it flies with conventional controls (0), which also
        # removes the last Airbus-only switch that could ask for the FMGS [inferred].
        sets["acf/_airbus_FBW"] = 0
    out_lines = []
    inserted = False
    for ln in keep:
        m = re.match(r"P (\S+) ", ln)
        if m and m.group(1) in sets:
            v = sets.pop(m.group(1))
            ln = f"P {m.group(1)} {v:.9f}" if isinstance(v, float) else f"P {m.group(1)} {v}"
        if ln.strip() == "PROPERTIES_END" and not inserted:
            out_lines += entries
            inserted = True
        out_lines.append(ln)
    if not inserted:
        raise ValueError(f"no PROPERTIES_END in {base}")
    if shell:
        # Drop the A330's embedded 2D/3D panels (after PROPERTIES_END): its Airbus instruments
        # (e.g. rad_DCDU) make X-Plane require the FMGS and its MCDU devices. Sim run 2 showed
        # _autopilot_logic 0 alone does not help [measured]. Empty panel sections are the form
        # Laminar ships in A330_AI.acf [measured].
        end = out_lines.index("PROPERTIES_END")
        out_lines = out_lines[:end + 1] + ["PANEL_2D_BEGIN", "PANEL_2D_END", "PANEL_3D_BEGIN", "PANEL_3D_END"]
    if shell:   # the A330's own airfoils (Laminar files; local test only)
        shutil.copytree(base.parent / "airfoils", root / "airfoils", dirs_exist_ok=True)
    name = "FXPC_A380X_testshell.acf" if shell else "FXPC_A380X.acf"
    for old in root.glob("*.acf"):
        old.unlink()
    (root / name).write_text("\n".join(out_lines) + "\n")
    log(f"assemble: {name} from {'A330 TEST SHELL' if shell else base}; {len(objects)} objects; "
        f"object offset {np.round(offset, 2).tolist()} m; eye {np.round(eye_ft, 2).tolist()} ft")
    return {"acf": name, "shell": shell, "offset_m": offset.tolist(), "objects": len(objects)}
