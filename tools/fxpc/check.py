"""Static readiness gate (docs/60 §10): everything Claude can verify without running X-Plane.

`./fxpc check` runs these checks and prints one PASS/FAIL line each. The sim test (Yosh) starts only
when all of them pass.

  obj8-lint      every OBJ8: header, POINT_COUNTS = VT/IDX records, indices in range, TRIS ranges in
                 range and multiples of 3, balanced ANIM blocks per LOD, ATTR_LOD rules (first command,
                 starts at 0, consecutive, near < far), key tables ascending, finite numbers, directives
                 from the known vocabulary (OBJ8 spec + Laminar's shipped objects), textures exist
  names          every dataref/command an object uses exists: sim/* in X-Plane's DataRefs.txt /
                 Commands.txt, fxpc/* created by the generated XLua script
  glue-lua       the XLua script runs under LuaJIT with an XLua API stub: load, aircraft_load,
                 after_physics, every command's begin and end phase; all derived values finite
  scenario-M2    PUSH_OVHD_ELEC_COMMERCIAL2: pressing the command flips the L:var, the animation
                 dataref follows and the OFF lamp (SEQ2) goes 1 -> 0 (FBW_Push_Toggle semantics)
  assembly       an .acf exists in the output and attaches every generated object
  scenario-gear  with the gear down (deploy_ratio = 1), our gear OBJ8 animations evaluated with the
                 glue's derived values put the lowest wheel at the ground height placement.py aimed
                 for (within 5 cm) — an end-to-end test of glue, keyframes, pivots and axes
  lod-policy     no aircraft object has more than one ATTR_LOD (Laminar practice; sim run 3)
  coverage       models report exists; LOD0 triangles out >= 99% of in for every part
  extensions     every glTF extension in the converted models is handled in code or acknowledged in
                 overlays/models.toml [extensions.acknowledged] with what is lost
"""
import json
import math
import re
import subprocess
from pathlib import Path

import numpy as np

KNOWN = {
    "I", "800", "OBJ", "A", "TEXTURE", "TEXTURE_LIT", "TEXTURE_NORMAL", "TEXTURE_MAP", "NORMAL_METALNESS",
    "GLOBAL_specular", "GLOBAL_cockpit_lit", "POINT_COUNTS", "VT", "IDX", "IDX10", "TRIS",
    "ATTR_LOD", "ATTR_blend", "ATTR_no_blend", "ATTR_cull", "ATTR_no_cull", "ATTR_poly_os",
    "ATTR_draw_disable", "ATTR_draw_enable", "ATTR_light_level", "ATTR_light_level_reset",
    "ATTR_manip_command", "ATTR_manip_none", "ANIM_begin", "ANIM_end", "ANIM_trans", "ANIM_rotate",
    "ANIM_trans_begin", "ANIM_trans_key", "ANIM_trans_end", "ANIM_rotate_begin", "ANIM_rotate_key",
    "ANIM_rotate_end", "ANIM_hide", "ANIM_show", "LIGHT_PARAM",
}
NUM = re.compile(r"^-?\d+(\.\d+)?(e-?\d+)?$")


_SIZES = {}


def _png_size(path):
    """Width/height from the PNG header (cached)."""
    if path not in _SIZES:
        with open(path, "rb") as f:
            head = f.read(24)
        _SIZES[path] = (int.from_bytes(head[16:20], "big"), int.from_bytes(head[20:24], "big"))
    return _SIZES[path]


def lint_obj8(path):
    errs = []
    lines = Path(path).read_text().splitlines()
    if lines[:3] != ["I", "800", "OBJ"]:
        errs.append("header is not I/800/OBJ")
    counts = None
    nvt = nidx = 0
    anim_depth = 0
    lods = []
    first_cmd_seen = False
    key_vals = []
    refs = {"datarefs": set(), "commands": set(), "textures": set(), "lights": set()}
    tris = []
    for no, ln in enumerate(lines, 1):
        s = ln.strip()
        if not s or s[0] == "#":
            continue
        t = s.split()
        k = t[0]
        if k not in KNOWN:
            errs.append(f"{no}: unknown directive {k}")
            continue
        if k == "POINT_COUNTS":
            counts = list(map(int, t[1:5]))
        elif k == "VT":
            nvt += 1
            if len(t) != 9 or not all(NUM.match(x) for x in t[1:]):
                errs.append(f"{no}: malformed VT")
        elif k in ("IDX", "IDX10"):
            vals = list(map(int, t[1:]))
            nidx += len(vals)
            if counts and any(v < 0 or v >= counts[0] for v in vals):
                errs.append(f"{no}: index out of range")
        elif k.startswith("TEXTURE"):
            refs["textures"].add(t[-1])
        elif k == "TRIS":
            tris.append((no, int(t[1]), int(t[2])))
        if k in ("TRIS", "ATTR_LOD") or k.startswith(("ANIM_", "ATTR_")):
            if k == "ATTR_LOD":
                near, far = float(t[1]), float(t[2])
                if not first_cmd_seen and lods == [] and near != 0:
                    errs.append(f"{no}: first ATTR_LOD must start at 0")
                if first_cmd_seen and not lods:
                    errs.append(f"{no}: ATTR_LOD must be the first command")
                if lods and abs(lods[-1][1] - near) > 1e-6:
                    errs.append(f"{no}: LOD ranges not consecutive")
                if near >= far:
                    errs.append(f"{no}: LOD near >= far")
                if anim_depth:
                    errs.append(f"{no}: ANIM blocks not balanced at LOD boundary")
                lods.append((near, far))
            first_cmd_seen = True
        if k == "ANIM_begin":
            anim_depth += 1
        elif k == "ANIM_end":
            anim_depth -= 1
            if anim_depth < 0:
                errs.append(f"{no}: ANIM_end without ANIM_begin")
                anim_depth = 0
        elif k in ("ANIM_trans_begin", "ANIM_rotate_begin"):
            refs["datarefs"].add(t[-1])
            key_vals = []
        elif k in ("ANIM_trans_key", "ANIM_rotate_key"):
            v = float(t[1])
            if key_vals and v < key_vals[-1]:
                errs.append(f"{no}: key values not ascending")
            key_vals.append(v)
            if not all(math.isfinite(float(x)) for x in t[1:]):
                errs.append(f"{no}: non-finite key")
        elif k == "ATTR_light_level":
            refs["datarefs"].add(t[3])
        elif k == "ANIM_hide" or k == "ANIM_show":
            refs["datarefs"].add(t[3])
        elif k == "ATTR_manip_command":
            refs["commands"].add(t[2])
        elif k == "LIGHT_PARAM":
            refs["lights"].add(t[1])
            if len(t) != 14:
                errs.append(f"{no}: LIGHT_PARAM {t[1]} has {len(t) - 5} parameters, airplane lights take 9")
    if anim_depth:
        errs.append("ANIM blocks not balanced at end of file")
    if counts is None:
        errs.append("no POINT_COUNTS")
    else:
        if counts[0] != nvt:
            errs.append(f"POINT_COUNTS says {counts[0]} vertices, file has {nvt}")
        if counts[3] != nidx:
            errs.append(f"POINT_COUNTS says {counts[3]} indices, file has {nidx}")
        for no, start, count in tris:
            if count % 3 or start < 0 or start + count > counts[3]:
                errs.append(f"{no}: TRIS {start} {count} out of range or not a multiple of 3")
    for tex in refs["textures"]:
        tp = Path(path).parent / tex
        if not tp.exists():
            errs.append(f"missing texture {tex}")
            continue
        w, h = _png_size(tp)
        if w & (w - 1) or h & (h - 1):
            errs.append(f"texture {tex} is {w}x{h}: X-Plane wants powers of two")
    return errs, refs


def _xp_names(xplane):
    drefs, cmds = set(), set()
    d = Path(xplane) / "Resources/plugins/DataRefs.txt"
    c = Path(xplane) / "Resources/plugins/Commands.txt"
    if d.exists():
        for ln in d.read_text(errors="replace").splitlines()[1:]:
            if ln.strip():
                drefs.add(ln.split()[0])
    if c.exists():
        for ln in c.read_text(errors="replace").splitlines():
            if ln.strip():
                cmds.add(ln.split()[0])
    return drefs, cmds


STUB = r"""
local drefs, cmds = {}, {}
function create_dataref(name, typ) drefs[name] = true; return 0 end
function find_dataref(name) return setmetatable({}, {__index = function() return 1 end}) end
function create_command(name, desc, fn) cmds[name] = fn; return name end
function find_command(name) return { once = function() end } end
SIM_PERIOD = 0.05
"""


def run_glue(script, scenario_lua=""):
    harness = STUB + f'dofile("{script}")\n' + r"""
if aircraft_load then aircraft_load() end
if after_physics then after_physics() end
local n = 0
for name, fn in pairs(cmds) do fn(0, 0); fn(2, 0.1); fn(0, 0); fn(2, 0.1); n = n + 1 end
after_physics()
local bad = {}
for k, v in pairs(_G) do
  if type(k) == "string" and (k:sub(1,3) == "dv_" or k:sub(1,3) == "lv_") then
    if type(v) ~= "number" or v ~= v or v == math.huge or v == -math.huge then bad[#bad+1] = k end
  end
end
local nd = 0 for _ in pairs(drefs) do nd = nd + 1 end
print("FXPC_OK", nd, n, #bad)
for _, k in ipairs(bad) do print("FXPC_BAD", k) end
for name in pairs(drefs) do print("FXPC_DREF", name) end
for name in pairs(cmds) do print("FXPC_CMD", name) end
""" + scenario_lua
    p = subprocess.run(["luajit", "-"], input=harness, capture_output=True, text=True, timeout=60)
    return p.returncode, p.stdout, p.stderr


DUMP = r"""
for k, v in pairs(_G) do
  if type(k) == "string" and (k:sub(1,3) == "dv_" or k:sub(1,3) == "lv_") and type(v) == "number" then
    print("FXPC_VAL", k, v)
  end
end
"""


def _rot(axis, deg):
    a = np.asarray(axis, float)
    a = a / np.linalg.norm(a)
    t = math.radians(deg)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    M = np.eye(4)
    M[:3, :3] = np.eye(3) + math.sin(t) * K + (1 - math.cos(t)) * K @ K   # right-hand rule [inferred]
    return M


def _interp(keys, v):
    keys = sorted(keys, key=lambda k: k[0])
    if v <= keys[0][0]:
        return np.asarray(keys[0][1], float)
    for (v0, a), (v1, b) in zip(keys, keys[1:]):
        if v <= v1:
            w = (v - v0) / (v1 - v0) if v1 > v0 else 0.0
            return np.asarray(a, float) * (1 - w) + np.asarray(b, float) * w
    return np.asarray(keys[-1][1], float)


def animated_min_y(path, values):
    """Lowest Y of an OBJ8 after evaluating its ANIM blocks with dataref `values` (default 0)."""
    lines = Path(path).read_text().splitlines()
    V = np.array([l.split()[1:4] for l in lines if l.startswith("VT")], float)
    I = np.array([t for l in lines if l.startswith("IDX") for t in l.split()[1:]], int)
    stack, cur, low = [np.eye(4)], None, np.inf
    for ln in lines:
        t = ln.split()
        if not t or t[0].startswith("#"):
            continue
        k = t[0]
        if k == "ANIM_begin":
            stack.append(stack[-1].copy())
        elif k == "ANIM_end":
            stack.pop()
        elif k == "ANIM_trans" and len(t) >= 7:
            M = np.eye(4); M[:3, 3] = list(map(float, t[1:4])); stack[-1] = stack[-1] @ M
        elif k in ("ANIM_trans_begin", "ANIM_rotate_begin"):
            cur = (k, t[1:4] if k == "ANIM_rotate_begin" else None, t[-1], [])
        elif k in ("ANIM_trans_key", "ANIM_rotate_key"):
            cur[3].append((float(t[1]), list(map(float, t[2:])) if k == "ANIM_trans_key" else float(t[2])))
        elif k in ("ANIM_trans_end", "ANIM_rotate_end"):
            kind, axis, dref, keys = cur
            v = values.get(dref, 0.0)
            if kind == "ANIM_trans_begin":
                M = np.eye(4); M[:3, 3] = _interp(keys, v)
            else:
                M = _rot(list(map(float, axis)), float(_interp([(a, [b]) for a, b in keys], v)[0]))
            stack[-1] = stack[-1] @ M
        elif k == "TRIS":
            s0, c = int(t[1]), int(t[2])
            P = V[I[s0:s0 + c]]
            P = P @ stack[-1][:3, :3].T + stack[-1][:3, 3]
            low = min(low, P[:, 1].min())
    return low


M2 = r"""
lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON = 0; after_physics()
local a0, l0 = lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, dv_PUSH_OVHD_ELEC_COMMERCIAL2_seq2
cmds["fxpc/cockpit/PUSH_OVHD_ELEC_COMMERCIAL2"](0, 0); cmds["fxpc/cockpit/PUSH_OVHD_ELEC_COMMERCIAL2"](2, 0.1)
after_physics()
local a1, l1 = lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, dv_PUSH_OVHD_ELEC_COMMERCIAL2_seq2
print("FXPC_M2", a0, l0, a1, l1)
"""


def run(out, xplane, log=print):
    root = Path(out) / "FXPC_A380X"
    objects = sorted((root / "objects").glob("*.obj"))
    results = []

    def result(name, ok, detail):
        results.append((name, ok, detail))
        log(f"{'PASS' if ok else 'FAIL'}  {name}: {detail}")

    # obj8-lint
    all_refs = {"datarefs": set(), "commands": set(), "lights": set()}
    errors = {}
    for o in objects:
        e, r = lint_obj8(o)
        if e:
            errors[o.name] = e
        all_refs["datarefs"] |= r["datarefs"]
        all_refs["commands"] |= r["commands"]
        all_refs["lights"] |= r["lights"]
    result("obj8-lint", bool(objects) and not errors,
           f"{len(objects)} objects, {len(errors)} with errors"
           + ("; first: " + f"{next(iter(errors))}: {errors[next(iter(errors))][:3]}" if errors else ""))

    # glue-lua
    script = root / "plugins/xlua/scripts/fxpc/fxpc.lua"
    glue_drefs, glue_cmds = set(), set()
    if script.exists():
        rc, so, se = run_glue(script, M2)
        ok_line = [l for l in so.splitlines() if l.startswith("FXPC_OK")]
        bad = [l.split()[1] for l in so.splitlines() if l.startswith("FXPC_BAD")]
        glue_drefs = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_DREF")}
        glue_cmds = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_CMD")}
        ok = rc == 0 and ok_line and not bad
        result("glue-lua", ok, (f"{ok_line[0].split()[1]} datarefs, {ok_line[0].split()[2]} commands ran"
                                if ok_line else "did not finish") + (f"; error: {se.strip()[:200]}" if rc else "")
               + (f"; non-finite: {bad[:5]}" if bad else ""))
        m2 = [l.split()[1:] for l in so.splitlines() if l.startswith("FXPC_M2")]
        if m2:
            a0, l0, a1, l1 = map(float, m2[0])
            result("scenario-M2", (a0, l0, a1, l1) == (0.0, 1.0, 1.0, 0.0),
                   f"L:var {a0:g}->{a1:g}, OFF lamp {l0:g}->{l1:g} (expected 0->1, 1->0)")
        else:
            result("scenario-M2", False, "scenario did not run")
    else:
        result("glue-lua", not all_refs["commands"], "no XLua script generated")

    # scenario-gear
    pl = Path(out) / "work" / "placement.json"
    gear_objs = [o for o in objects if o.name.startswith(("A380_GEAR_BODY", "A380_GEAR_WING"))]
    if script.exists() and pl.exists() and gear_objs:
        rc, so, se = run_glue(script, DUMP)
        names = dict(re.findall(r'^(\w+) = create_dataref\("([^"]+)"', script.read_text(), re.M))
        vals = {names[l.split()[1]]: float(l.split()[2]) for l in so.splitlines()
                if l.startswith("FXPC_VAL") and l.split()[1] in names}
        target = json.loads(pl.read_text())["base"]["ground_y_m"]
        low = min(animated_min_y(o, vals) for o in gear_objs)
        result("scenario-gear", abs(low - target) < 0.05,
               f"gear down: lowest wheel {low:.3f} m, ground {target:.3f} m (difference {low - target:+.3f} m)")
    else:
        result("scenario-gear", False, "no glue, placement or gear objects")

    # lod-policy
    multi = [o.name for o in objects if o.read_text(errors="replace").count("\nATTR_LOD") > 1]
    result("lod-policy", not multi, f"{len(multi)} objects with several LODs" + (f": {multi[:3]}" if multi else ""))

    # names
    xp_d, xp_c = _xp_names(xplane)
    strip = lambda d: re.sub(r"\[\d+\]$", "", d)
    missing_d = sorted(d for d in all_refs["datarefs"]
                       if not (strip(d) in xp_d or d in glue_drefs))
    missing_c = sorted(c for c in all_refs["commands"] if not (c in xp_c or c in glue_cmds))
    lt = Path(xplane) / "Resources/bitmaps/world/lites/lights.txt"
    xp_lights = set(re.findall(r"^\s*LIGHT_PARAM_DEF\s+(\S+)", lt.read_text(errors="replace"), re.M)) if lt.exists() else set()
    missing_c += sorted(f"light:{n}" for n in all_refs["lights"] if n not in xp_lights)
    result("names", not missing_d and not missing_c and bool(xp_d),
           f"{len(all_refs['datarefs'])} datarefs, {len(all_refs['commands'])} commands, "
           f"{len(all_refs['lights'])} light types used"
           + (f"; unresolved datarefs {missing_d[:5]}" if missing_d else "")
           + (f"; unresolved commands {missing_c[:5]}" if missing_c else "")
           + ("" if xp_d else "; X-Plane DataRefs.txt not found"))

    # assembly
    acfs = sorted(root.glob("*.acf"))
    if not acfs:
        result("assembly", False, "no .acf in the output yet")
    else:
        text = acfs[0].read_text(errors="replace")
        attached = set(re.findall(r"_v10_att_file_stl\s+(\S+)", text))
        missing = [o.name for o in objects if o.name not in {Path(a).name for a in attached}]
        afls = set(m.strip() for m in re.findall(r"_afl_file_\d+ (.+\.afl)", text))
        no_afl = sorted(a for a in afls if not ((root / "airfoils" / a).exists()
                                                or (Path(xplane) / "Airfoils" / a).exists()))
        # X-Plane's Airbus FMGS (acf/_autopilot_logic 12) refuses to load without an MCDU cockpit
        # device [measured: Log.txt 2026-10-08, "missing a pilot MCDU"].
        # Trigger [measured over sim runs 1-2]: not _autopilot_logic alone; the A330's embedded panel
        # instruments. Fail if the .acf carries Airbus panel instruments or FMGS logic and no object
        # provides an MCDU device.
        logic = re.search(r"^P acf/_autopilot_logic (\S+)", text, re.M)
        panel = text.split("PROPERTIES_END", 1)[1] if "PROPERTIES_END" in text else ""
        airbus_panel = bool(re.search(r"rad_DCDU|MCDU", panel))
        fmgs = airbus_panel or (bool(logic) and logic.group(1) == "12")
        mcdu = any("ATTR_cockpit_device\tMCDU" in o.read_text(errors="replace") for o in objects) if fmgs else True
        result("assembly", not missing and not no_afl and mcdu,
               f"{acfs[0].name} attaches {len(attached)} objects, {len(afls)} airfoils resolve"
               + (f"; not attached: {missing[:5]}" if missing else "")
               + (f"; missing airfoils: {no_afl}" if no_afl else "")
               + ("; Airbus FMGS logic without an MCDU device (X-Plane will refuse to load)" if not mcdu else ""))

    # extensions
    rep = Path(out) / "reports/models.json"
    if rep.exists():
        import tomllib
        ack = tomllib.loads((Path(__file__).resolve().parents[2] / "overlays/models.toml").read_text()) \
            .get("extensions", {}).get("acknowledged", {})
        seen = {e for r in json.loads(rep.read_text()) for e in r.get("extensions", [])}
        unack = sorted(seen - set(ack))
        result("extensions", not unack, f"{len(seen)} unhandled-by-code extensions, all acknowledged"
               if not unack else f"not handled or acknowledged: {unack}")

    # coverage
    if rep.exists():
        recs = json.loads(rep.read_text())
        low = [r["part"] for r in recs if r.get("triangles_in") and r["triangles_out"] < 0.99 * r["triangles_in"]
               and not r["skipped"]]
        result("coverage", not low, f"{len(recs)} parts in the last models run" + (f"; low: {low}" if low else ""))
    else:
        result("coverage", False, "no models report")
    return all(ok for _, ok, _ in results), results
