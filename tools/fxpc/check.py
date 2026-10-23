"""Static readiness gate (docs/60 §10): everything Claude can verify without running X-Plane.

`./fxpc check` runs these checks and prints one PASS/FAIL line each. The sim test (nacelle-sim) starts only
when all of them pass.

  obj8-lint      every OBJ8: header, POINT_COUNTS = VT/IDX records, indices in range, TRIS ranges in
                 range and multiples of 3, balanced ANIM blocks per LOD, ATTR_LOD rules (first command,
                 starts at 0, consecutive, near < far), key tables ascending, rotation keys no more than
                 180° apart (glTF's short path), finite numbers, directives
                 from the known vocabulary (OBJ8 spec + Laminar's shipped objects), textures exist
  winding        every drawn object has X-Plane's front faces: (v1-v0)x(v2-v0) against the vertex normal,
                 as on 100% of the triangles of every Laminar object measured; runs 3-8 had every
                 triangle reversed, so one-sided screens, pushbutton faces and decals were never seen
  clicks         every control that travels (ANIM_trans) has a click zone over its whole visible face:
                 rays along the travel that hit its node or <node>_SEQn legends also hit its click zone
                 (run 9: the zones lacked the legends, so clicks landed only on the rim); every click
                 batch states its own ATTR_manip, as each block of Laminar's A330_cockpit.obj does
  overrides     no material override turns a translucent glTF material (BLEND) opaque: sim shots
                 2026-10-11, "SCREEN_*" made the screens' backlight layer an opaque sheet over them
  systems        the FBW systems plugin is installed and well-formed (exports the XPlugin entry points,
                 imports nothing but XPLM, libc and the unwinder); every dataref its mapping reads exists;
                 every scenario in tools/fxpc/scenarios passes with FBW's Rust systems run natively by
                 the probe (e.g. M4: ground power -> EXT PWR -> DC buses powered)
  plugin-host    the real fxpc_systems.xpl, loaded by a stand-in XPLM host (tools/fxpc/xplm_host.c):
                 start, enable, every scenario replayed through its datarefs, disable, stop; no panic,
                 every mapped dataref found, all datarefs and the flight loop unregistered at the end;
                 the Log.txt trace reports every L:var the scenario writes
  names          every dataref/command an object uses exists: sim/* in X-Plane's DataRefs.txt /
                 Commands.txt, fxpc/* created by the generated XLua script or published by the systems
                 plugin
  glue-lua       the XLua script runs under LuaJIT with an XLua API stub: load, aircraft_load,
                 after_physics, every command's begin and end phase; all derived values finite. The
                 datarefs the systems plugin owns hold the systems' state at the end of the M4 scenario
                 (systems in the loop for this check, scenario-M2 and scenario-gear)
  scenario-M2    PUSH_OVHD_ELEC_COMMERCIAL2: pressing the command flips the L:var, the animation
                 dataref follows and the OFF lamp (SEQ2) goes 1 -> 0 (FBW_Push_Toggle semantics)
  assembly       an .acf exists in the output and attaches every generated object
  panel-<NAME>   for each panel in overlays/models.toml [panels]: every template use on its nodes is
                 converted, and pressing each of its click commands in the glue moves the control
                 (a dataref animating that click zone changes), with the systems in the M4 state
  display-test   the M1 display proving script (displays/proving/fxpc_display_test) uses only XPLM names
                 that XLua 2.0.0-b3 declares (include/*.lua), and runs under a LuaJIT stub: start, enable
                 (two devices created, the EFB URL set), three PFD frames, the page callbacks, disable, stop
  scenario-gear  with the gear down (deploy_ratio = 1), our gear OBJ8 animations evaluated with the
                 glue's derived values put the lowest wheel at the ground height placement.py aimed
                 for (within 5 cm) — an end-to-end test of glue, keyframes, pivots and axes
  exterior-rest  with X-Plane at rest (doors closed, surfaces neutral, X-Plane array datarefs 0) and the
                 systems in the M4 state, no exterior object other than the gear moves more than 0.5 m from
                 its glTF rest pose: catches an animation keyed the wrong way round
  lod-policy     no aircraft object has more than one ATTR_LOD (Laminar practice; sim run 3)
  texture-budget the textures the objects reference total at most [textures] texel_budget texels
                 (Laminar's A330: ~1.5 G; sim run 5 thrashed X-Plane's texture pager at 3.09 G)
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
    "GLOBAL_specular", "GLOBAL_cockpit_lit", "BLEND_GLASS", "POINT_COUNTS", "VT", "IDX", "IDX10", "TRIS",
    "ATTR_LOD", "ATTR_blend", "ATTR_no_blend", "ATTR_cull", "ATTR_no_cull", "ATTR_poly_os",
    "ATTR_draw_disable", "ATTR_draw_enable", "ATTR_light_level", "ATTR_light_level_reset",
    "ATTR_manip_command", "ATTR_manip_command_knob", "ATTR_manip_command_switch_up_down",
    "ATTR_manip_command_switch_left_right", "ATTR_manip_none", "ANIM_begin", "ANIM_end", "ANIM_trans", "ANIM_rotate",
    "ANIM_trans_begin", "ANIM_trans_key", "ANIM_trans_end", "ANIM_rotate_begin", "ANIM_rotate_key",
    "ANIM_rotate_end", "ANIM_hide", "ANIM_show", "LIGHT_PARAM", "GLOBAL_cockpit_lit",
    "ATTR_cockpit_device", "ATTR_no_cockpit",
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


def winding_share(path):
    """(share, reversed): the share of triangles whose winding normal (v1-v0)x(v2-v0) points against
    the vertex normals (X-Plane's front faces: 100% of the triangles of Laminar's A330 and C172
    objects, measured 2026-10-11), and the batches where most triangles point the other way (a
    conversion error flips whole primitives; FBW's smoothed normals flip a few triangles inside one).
    None for objects with nothing drawn (hidden click zones)."""
    vt, idx, tris, hidden, name = [], [], [], False, ""
    for ln in open(path, errors="replace"):
        ln = ln.lstrip()                 # Laminar indents records inside ANIM blocks
        if ln.startswith("VT\t") or ln.startswith("VT "):
            vt.append(ln.split()[1:7])
        elif ln.startswith("IDX10"):
            idx += ln.split()[1:]
        elif ln.startswith("IDX"):
            idx.append(ln.split()[1])
        elif ln.startswith("# "):
            name = ln[2:].strip()
        elif ln.startswith("ATTR_draw_disable"):
            hidden = True
        elif ln.startswith("ATTR_draw_enable"):
            hidden = False
        elif ln.startswith("TRIS") and not hidden:
            a, n = ln.split()[1:3]
            tris.append((int(a), int(n), name))
    if not tris or not vt:
        return None
    v = np.array(vt, dtype=float)
    ix = np.array(idx, dtype=np.int64)
    p, nrm = v[:, :3], v[:, 3:6]
    good = total = 0
    reversed_ = []
    for a, n, nm in tris:
        t = ix[a:a + n].reshape(-1, 3)
        w = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        d = (w * nrm[t].sum(axis=1)).sum(axis=1)
        d = d[np.abs(d) > 1e-12]
        good += int((d < 0).sum())
        total += len(d)
        if len(d) >= 2 and (d > 0).mean() > 0.5:
            reversed_.append(nm)
    return (good / total if total else 1.0), reversed_


def _batches(path, keep=None):
    """{comment name: [triangles (n, 3, 3) at the raw pose, travel axis or None, manipulator stated]}
    for the batches of an OBJ8 (models.py writes '# <node> [<material or click owner>]' before each
    TRIS). The travel axis is the innermost ANIM_trans key span; 'stated' is whether an ATTR_manip line
    comes between the previous TRIS and this one."""
    lines = Path(path).read_text(errors="replace").splitlines()
    V = np.array([l.split()[1:4] for l in lines if l.startswith("VT")], float)
    I = np.array([t for l in lines if l.startswith("IDX") for t in l.split()[1:]], int)
    out, axes, keys, name, stated = {}, [None], [], "", False
    for ln in lines:
        t = ln.split()
        if not t:
            continue
        k = t[0]
        if k == "ANIM_begin":
            axes.append(axes[-1])
        elif k == "ANIM_end":
            axes.pop()
        elif k == "ANIM_trans_begin":
            keys = []
        elif k == "ANIM_trans_key":
            keys.append(np.array(t[2:5], float))
        elif k == "ANIM_trans_end" and len(keys) > 1 and np.linalg.norm(keys[-1] - keys[0]) > 1e-6:
            axes[-1] = (keys[-1] - keys[0]) / np.linalg.norm(keys[-1] - keys[0])
        elif k.startswith("ATTR_manip"):
            stated = True
        elif k == "#":
            name = ln[2:].strip()
        elif k == "TRIS":
            if keep is None or name.split(" [")[0] in keep:
                tri = V[I[int(t[1]):int(t[1]) + int(t[2])]].reshape(-1, 3, 3)
                b = out.setdefault(name, [np.zeros((0, 3, 3)), axes[-1], stated])
                b[0] = np.concatenate([b[0], tri])
            stated = False
    return out


def _ray_hits(T, O, d):
    """Which rays O[i] + t d (t > 0) hit a triangle of T (n, 3, 3), either face (Moller-Trumbore)."""
    if not len(T):
        return np.zeros(len(O), bool)
    e1, e2 = T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]
    h = np.cross(d, e2)
    a = (e1 * h).sum(1)
    ok = np.abs(a) > 1e-14
    f = np.where(ok, 1 / np.where(ok, a, 1), 0)
    s = O[:, None, :] - T[None, :, 0]
    u = f * (s * h).sum(2)
    q = np.cross(s, e1)
    v = f * (q @ d)
    t = f * (q * e2[None]).sum(2)
    return (ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0)).any(1)


def click_holes(click_obj, visible_objs, n=9):
    """Controls whose click zone has holes where the control is seen: rays along each control's travel
    (ANIM_trans), on an n x n grid over the central 80% of its visible meshes (its node and its
    <node>_SEQn lamp legends), that hit those meshes but miss the click zone. Sim run 9 (nacelle-sim): FBW's
    pushbutton node is only frame and rim; the face is the _SEQn legends, which the click zone lacked,
    so clicks landed only on the rim. Returns ({control: share of its face that misses}, controls
    checked, batches without their own ATTR_manip)."""
    zones, unstated = {}, 0
    for name, (tri, axis, stated) in _batches(click_obj).items():
        node, _, rest = name.partition(" [click")
        owner = rest.strip(" ]") or node          # '[click OWNER]'; older output '[click]'
        z = zones.setdefault(owner, [np.zeros((0, 3, 3)), axis])
        z[0] = np.concatenate([z[0], tri])
        z[1] = z[1] if z[1] is not None else axis
        unstated += not stated
    want = set(zones) | {f"{c}_SEQ{k}" for c in zones for k in range(1, 10)}
    seen = {}
    for o in visible_objs:
        for name, (tri, _, _) in _batches(o, want).items():
            node = name.split(" [")[0]
            c = node if node in zones else node.rsplit("_SEQ", 1)[0]
            seen[c] = np.concatenate([seen.get(c, np.zeros((0, 3, 3))), tri])
    holes, checked = {}, 0
    for c, (ztri, axis) in zones.items():
        vis = seen.get(c)
        if axis is None or vis is None or not len(vis):
            continue
        u = np.cross(axis, [1.0, 0, 0] if abs(axis[0]) < 0.9 else [0, 1.0, 0])
        u /= np.linalg.norm(u)
        w = np.cross(axis, u)
        P = vis.reshape(-1, 3)
        grid = np.linspace(-0.4, 0.4, n)
        cu, cw = ((P @ u).min() + (P @ u).max()) / 2, ((P @ w).min() + (P @ w).max()) / 2
        su, sw = np.ptp(P @ u), np.ptp(P @ w)
        front = (P @ axis).min() - 0.05
        O = np.array([u * (cu + a * su) + w * (cw + b * sw) + axis * front for a in grid for b in grid])
        hv = _ray_hits(vis, O, axis)
        if not hv.any():
            continue
        checked += 1
        miss = (hv & ~_ray_hits(ztri, O, axis)).sum() / hv.sum()
        if miss > 0.1:
            holes[c] = float(miss)
    return holes, checked, unstated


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
    key_vals, key_angles = [], []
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
            key_vals, key_angles = [], []
        elif k in ("ANIM_trans_key", "ANIM_rotate_key"):
            v = float(t[1])
            if key_vals and v < key_vals[-1]:
                errs.append(f"{no}: key values not ascending")
            key_vals.append(v)
            if k == "ANIM_rotate_key":
                # glTF interpolates rotations along the short path, so a jump over 180° between
                # neighbouring keys turns the part the wrong way round (sim run 5 knobs)
                if key_angles and abs(float(t[2]) - key_angles[-1]) > 180.0 + 1e-3:
                    errs.append(f"{no}: rotation keys jump {float(t[2]) - key_angles[-1]:+.0f}°")
                key_angles.append(float(t[2]))
            if not all(math.isfinite(float(x)) for x in t[1:]):
                errs.append(f"{no}: non-finite key")
        elif k == "ATTR_light_level":
            refs["datarefs"].add(t[3])
        elif k == "ANIM_hide" or k == "ANIM_show":
            refs["datarefs"].add(t[3])
        elif k == "ATTR_manip_command":
            refs["commands"].add(t[2])
        elif k.startswith("ATTR_manip_command_"):
            refs["commands"].update(t[2:4])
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


def _xp_types(xplane):
    """DataRefs.txt name -> XPLM type bits (XPLMDataAccess.h:141-162)."""
    bits = {"int": 1, "float": 2, "double": 4}
    out = {}
    d = Path(xplane) / "Resources/plugins/DataRefs.txt"
    for ln in d.read_text(errors="replace").splitlines()[1:] if d.exists() else []:
        t = ln.split()
        if len(t) >= 2:
            base, arr = t[1].split("[")[0], "[" in t[1]
            out[t[0]] = (8 if base == "float" else 16) if arr else bits.get(base, 2)
    return out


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
local drefs, cmds, found, simfound, xpcmds = {}, {}, {}, {}, {}
SYS = SYS or {}
function create_dataref(name, typ) drefs[name] = true; return 0 end
SIM_ARRAYS = SIM_ARRAYS or {}
function find_dataref(name)
  if name:sub(1, 5) == "fxpc/" then found[name] = true; return SYS[name] or 0 end
  simfound[name] = true
  if SIM_ARRAYS[name] then return setmetatable({}, {__index = function() return 1 end}) end
  return 1   -- a scalar sim dataref reads as a number in XLua
end
function create_command(name, desc, fn) cmds[name] = fn; return name end
function find_command(name) xpcmds[name] = true; return { once = function() end } end
SIM_PERIOD = 0.05
"""


def _lua_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


_ARRAYS = None


def _sim_arrays():
    """Names of X-Plane's array datarefs (DataRefs.txt type with [n])."""
    global _ARRAYS
    if _ARRAYS is None:
        d = Path(XPLANE_FOR_STUB) / "Resources/plugins/DataRefs.txt"
        _ARRAYS = {ln.split()[0] for ln in d.read_text(errors="replace").splitlines()[1:]
                   if len(ln.split()) > 1 and "[" in ln.split()[1]} if d.exists() else set()
    return _ARRAYS


XPLANE_FOR_STUB = "/mnt/data/X-Plane 12"


def run_glue(script, scenario_lua="", sys_values=None):
    pre = "SYS = {" + ", ".join(f"[{_lua_str(k)}] = {v!r}" for k, v in (sys_values or {}).items()) + "}\n"
    used = set(re.findall(r'find_dataref\("([^"]+)"\)', Path(script).read_text()))
    pre += "SIM_ARRAYS = {" + ", ".join(f"[{_lua_str(n)}] = true" for n in sorted(used & _sim_arrays())) + "}\n"
    harness = pre + STUB + f'dofile("{script}")\n' + r"""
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
for name in pairs(found) do print("FXPC_FOUND", name) end
for name in pairs(simfound) do print("FXPC_SIMFOUND", name) end
for name in pairs(xpcmds) do print("FXPC_XPCMD", name) end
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


def click_datarefs(obj):
    """Click object -> {command: datarefs animating its zone} (all enclosing ANIM levels)."""
    stack, out = [[]], {}
    for ln in Path(obj).read_text().splitlines():
        t = ln.split()
        if not t:
            continue
        if t[0] == "ANIM_begin":
            stack.append([])
        elif t[0] == "ANIM_end":
            stack.pop()
        elif t[0] in ("ANIM_trans_begin", "ANIM_rotate_begin"):
            stack[-1].append(t[-1])
        elif t[0] == "ATTR_manip_command":
            out.setdefault(t[2], set()).update(d for lvl in stack for d in lvl)
        elif t[0].startswith("ATTR_manip_command_"):
            for c in t[2:4]:
                out.setdefault(c, set()).update(d for lvl in stack for d in lvl)
    return out


PANEL_LUA = r"""
local function snap(gs) local t = {} for i, g in ipairs(gs) do t[i] = _G[g] or 0 end return t end
local function differs(a, b) for i = 1, #a do if a[i] ~= b[i] then return true end end return false end
for _, item in ipairs(PANEL) do
  local c, gs = item[1], item[2]
  local fn = cmds[c]
  if fn == nil then print("FXPC_PANEL", c, "missing", "missing")
  else
    after_physics(); local b = snap(gs)
    fn(0, 0); after_physics(); local m = snap(gs)
    fn(2, 0.1); after_physics(); local a = snap(gs)
    print("FXPC_PANEL", c, tostring(differs(b, m)), tostring(differs(b, a)))
    if differs(b, a) then fn(0, 0); fn(2, 0.1); after_physics() end
  end
end
"""


def check_panels(out, script, sys_values):
    """panel-<NAME> results: [(name, ok, detail)]."""
    import fnmatch
    import tomllib
    out = Path(out)
    panels = tomllib.loads((Path(__file__).resolve().parents[2] / "overlays/models.toml").read_text()).get("panels", {})
    bj = out / "reports/behaviour.json"
    click = out / "FXPC_A380X/objects/A380_COCKPIT_CLICK.obj"
    if not panels:
        return []
    if not (bj.exists() and click.exists() and script.exists()):
        return [(f"panel-{n}", False, "behaviour report, click object or glue missing") for n in panels]
    recs = json.loads(bj.read_text())
    zones = click_datarefs(click)
    text = script.read_text()
    glob_of = {name: var for var, name in re.findall(r'^(\w+) = (?:create|find)_dataref\("([^"]+)"', text, re.M)}
    results = []
    for name, spec in panels.items():
        match = lambda n: bool(n) and any(fnmatch.fnmatchcase(n, q) for q in spec["nodes"])
        mine = [r for r in recs if match(r["node"])]
        bad = [f"{r['node']} ({r['status']}: {r['detail']})" for r in mine if r["status"] not in ("converted", "n/a")]
        cmds = {c: sorted(d) for c, d in zones.items() if match(c.rsplit("/", 1)[-1])}
        items = []
        for c, drefs in sorted(cmds.items()):
            gs = [glob_of[d] for d in drefs if d in glob_of]
            items.append("{" + _lua_str(c) + ", {" + ", ".join(_lua_str(g) for g in gs) + "}}")
        lua = "PANEL = {" + ", ".join(items) + "}\n" + PANEL_LUA
        rc, so, se = run_glue(script, lua, sys_values)
        rows = [l.split() for l in so.splitlines() if l.startswith("FXPC_PANEL")]
        still = [r[1] for r in rows if r[2] != "true"]
        latched = sum(1 for r in rows if r[3] == "true")
        ok = rc == 0 and bool(mine) and not bad and len(rows) == len(cmds) and not still
        moved = len(rows) - len(still)
        detail = ((f"{len(mine)} uses converted" if not bad else f"not converted: {bad[:4]}")
                  + f"; {moved}/{len(cmds)} controls move when clicked ({latched} latch, {moved - latched} momentary)"
                  + (f"; do not move: {still[:5]}" if still else "")
                  + (f"; error: {se.strip()[:200]}" if rc else ""))
        results.append((f"panel-{name}", ok, detail))
    return results


DISPLAY_TEST = Path(__file__).resolve().parents[2] / "displays/proving/fxpc_display_test/fxpc_display_test.lua"
XLUA2_INCLUDE = Path(__file__).resolve().parents[2] / "toolchain/xlua-2.0.0-b3/unpacked/xlua2/xlua2/include"

DISPLAY_STUB = r"""
local stub_log, devices, url, calls = {}, {}, nil, 0
function require(m) end
function XPLMDebugString(s) stub_log[#stub_log + 1] = s end
XLuaPluginVersion = "stub"
XPLMCharSet_t = { xplm_CharSetUnicode = 1 }
XPLMJustification_t = { xplm_JustLeft = 0, xplm_JustCenter = 1, xplm_JustRight = 2 }
XPLMWindowContentType = { xplm_WindowContentTypePanelGraphics = 1, xplm_WindowContentTypeBrowser = 2 }
function XPLMCreateFont(c) return {} end
function XPLMFontAddFace(f, p) end
function XPLMDestroyFont(f) end
function XPLMMakeColor(r, g, b, a) assert(r and g and b and a); return 0 end
local function verts(v, n) assert(type(v) == "table" and #v == n, "vertex count"); for _, p in ipairs(v) do assert(p.x and p.y) end; calls = calls + 1 end
function XPLMPolygon(c, v, n) verts(v, n) end
function XPLMLinesWithWidth(c, w, v, n) assert(n % 2 == 0); verts(v, n) end
function XPLMLineLoopWithWidth(c, w, v, n) verts(v, n) end
function XPLMFontDrawString(f, c, size, x, y, s, j) assert(type(s) == "string" and j); calls = calls + 1 end
function XPLMFindDataRef(n) return n end
function XPLMGetDataf(d) return 1 end
function XPLMGetNthAircraftModel(i) return { outFileName = "x.acf", outPath = "/a/x.acf" } end
function XPLMCreateAvionicsEx(t)
  assert(t.deviceID and t.screenWidth and t.screenHeight and t.contentType)
  devices[#devices + 1] = t; return t
end
function XPLMDestroyAvionics(h) end
function XPLMIsAvionicsBound(h) assert(h); return false end
function XPLMSetAvionicsPopupVisible(h, v) assert(h and v ~= nil) end
function XPLMAvionicsSetURL(h, u) url = u end
"""

DISPLAY_RUN = r"""
assert(XPluginStart() == true)
assert(XPluginEnable() == true)
assert(#devices == 2, "devices created: " .. #devices)
for _, d in ipairs(devices) do
  if d.drawCallback then for i = 1, 3 do d.drawCallback(nil) end end
  if d.brightnessCallback then
    assert(d.brightnessCallback(0.5, 0.5, -1, nil) == 1.0)   -- not bound
    assert(d.brightnessCallback(0.5, 0.5, 1, nil) == 1.0)    -- bound, no bus
  end
  if d.browserLoadFinishedFunc then d.browserLoadFinishedFunc(d, "u", nil); d.browserLoadErrorFunc(d, "u", "e", nil) end
end
XPluginDisable(); XPluginStop()
print("DISPLAY_OK", #devices, calls, url)
for _, l in ipairs(stub_log) do io.write("DISPLAY_LOG ", l) end
"""


def check_display_test():
    if not DISPLAY_TEST.exists():
        return False, "displays/proving/fxpc_display_test missing"
    src = DISPLAY_TEST.read_text()
    problems = []
    if not src.startswith("--[[ XLua 2.0 ]]"):
        problems.append("first line is not the XLua 2.0 marker")
    if XLUA2_INCLUDE.is_dir():
        declared = set(re.findall(r"\b(XPLM\w+)", "\n".join(f.read_text() for f in XLUA2_INCLUDE.glob("*.lua"))))
        used = set(re.findall(r"\b(XPLM\w+)", re.sub(r"--[^\n]*", "", src)))
        unknown = sorted(used - declared)
        if unknown:
            problems.append(f"names XLua 2.0.0-b3 does not declare: {unknown}")
    else:
        problems.append(f"XLua 2 stubs not found at {XLUA2_INCLUDE}")
    p = subprocess.run(["luajit", "-"], input=DISPLAY_STUB + src + DISPLAY_RUN, capture_output=True, text=True,
                       timeout=60)
    ok_line = [l for l in p.stdout.splitlines() if l.startswith("DISPLAY_OK")]
    if p.returncode or not ok_line:
        problems.append(f"stub run failed: {p.stderr.strip()[:300]}")
    detail = (f"{ok_line[0].split()[1]} devices, {ok_line[0].split()[2]} draw calls in 3 frames, EFB url set"
              if ok_line else "")
    return not problems, "; ".join(problems) or detail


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


def animated_bbox(path, values, animate=True):
    """(min, max) corner of an OBJ8 after evaluating its ANIM blocks with `values` (default 0), or of
    the raw geometry when animate=False."""
    lines = Path(path).read_text().splitlines()
    V = np.array([l.split()[1:4] for l in lines if l.startswith("VT")], float)
    I = np.array([t for l in lines if l.startswith("IDX") for t in l.split()[1:]], int)
    stack, cur = [np.eye(4)], None
    lo, hi = np.full(3, np.inf), np.full(3, -np.inf)
    for ln in lines:
        t = ln.split()
        if not t or t[0].startswith("#"):
            continue
        k = t[0]
        if not animate and k.startswith("ANIM_"):
            continue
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
            M = np.eye(4)
            if kind == "ANIM_trans_begin":
                M[:3, 3] = _interp(keys, v)
            else:
                M = _rot(list(map(float, axis)), float(_interp([(a, [b]) for a, b in keys], v)[0]))
            stack[-1] = stack[-1] @ M
        elif k == "TRIS":
            s0, c = int(t[1]), int(t[2])
            P = V[I[s0:s0 + c]] @ stack[-1][:3, :3].T + stack[-1][:3, 3]
            lo, hi = np.minimum(lo, P.min(0)), np.maximum(hi, P.max(0))
    return lo, hi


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
-- every command ran before this (glue-lua), so set what M2 assumes: ANN LT switch at BRT (1), as in
-- FBW's flight files (0 TEST lights every lamp)
lv_A32NX_OVHD_INTLT_ANN = 1
lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON = 0; after_physics()
local a0, l0 = lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, dv_PUSH_OVHD_ELEC_COMMERCIAL2_seq2
cmds["fxpc/cockpit/PUSH_OVHD_ELEC_COMMERCIAL2"](0, 0); cmds["fxpc/cockpit/PUSH_OVHD_ELEC_COMMERCIAL2"](2, 0.1)
after_physics()
local a1, l1 = lv_A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON, dv_PUSH_OVHD_ELEC_COMMERCIAL2_seq2
print("FXPC_M2", a0, l0, a1, l1)
"""


# The glue's self-report (fxpc/glue/*), read after the harness's frames (systems: running, Apron).
GLUE_REPORT = r"""
print("FXPC_GLUE\t" .. tostring(glue_flt_init) .. "\t" .. (type(glue_error) == "string" and glue_error or "-")
      .. "\t" .. tostring(glue_lamps_lit))
"""

SCENARIOS = Path(__file__).resolve().parent / "scenarios"
GLUE_STATE_SCENARIO = "m4_elec_ext_power"   # the systems' state the Lua checks run in



def _config_refs(conf):
    """Every dataref the systems config reads: A:vars, sim-driven L:vars and ARINC words, display inputs."""
    for sec in ("avars", "lvar_from_sim", "arinc_from_sim"):
        for v in conf.get(sec, {}).values():
            if "ref" in v:
                yield v["ref"]
    for d in conf.get("display_refs", []):
        yield re.sub(r"\[\d+\]$", "", d)       # NAME[i]: one element of an array dataref

def check_systems(out, xplane, xp_drefs):
    """Plugin shape, mapping names, native scenarios. Returns (ok, detail, published names, values)."""
    import tomllib
    out = Path(out)
    plug = out / "FXPC_A380X/plugins/fxpc_systems"
    so, cfg = plug / "lin_x64/fxpc_systems.xpl", plug / "systems.toml"
    probe = out / "work/systems/target/release/fxpc_systems_probe"
    varsj = out / "work/systems_vars.json"
    if not (so.exists() and cfg.exists() and probe.exists() and varsj.exists()):
        return False, "plugin, config, probe or variable list missing (./fxpc systems && ./fxpc assemble)", set(), {}
    problems = []
    nm = lambda *a: subprocess.run(["nm", "-D", *a, str(so)], capture_output=True, text=True).stdout
    exported = set(re.findall(r" T (XPlugin\w+)", nm("--defined-only")))
    need = {"XPluginStart", "XPluginStop", "XPluginEnable", "XPluginDisable", "XPluginReceiveMessage"}
    if need - exported:
        problems.append(f"missing entry points {sorted(need - exported)}")
    undef = re.findall(r"^\s+[Uw] (\S+)", nm("--undefined-only"), re.M)
    foreign = sorted(u for u in undef if not (u.startswith(("XPLM", "_Unwind_", "_ITM_", "__gmon"))
                                              or "@GLIBC" in u or "@GCC" in u))
    if foreign:
        problems.append(f"imports outside XPLM/libc: {foreign[:5]}")
    conf = tomllib.loads(cfg.read_text())
    refs = set(_config_refs(conf))
    # Besides X-Plane's own, the systems may read datarefs the generated XLua glue creates (cockpit switches).
    glue = out / "FXPC_A380X/plugins/xlua/scripts/fxpc/fxpc.lua"
    glue_drefs = set(re.findall(r'create_dataref\("([^"]+)"', glue.read_text())) if glue.exists() else set()
    missing = sorted(r for r in refs if r not in xp_drefs and r not in glue_drefs)
    if missing:
        problems.append(f"mapping reads unknown datarefs {missing[:5]}")
    passed, finals = [], {}
    for sc in sorted(SCENARIOS.glob("*.toml")):
        res = out / "work" / f"scenario_{sc.stem}.json"
        r = subprocess.run([str(probe), "scenario", str(cfg), str(sc), str(res)], capture_output=True, text=True,
                           timeout=120)
        data = json.loads(res.read_text()) if res.exists() else {}
        if r.returncode or not data.get("pass"):
            bad = [c for st in data.get("steps", []) for c in st["checks"] if not c["pass"]]
            problems.append(f"scenario {sc.stem} failed: {bad[:3] or r.stderr.strip()[:200]}")
        else:
            passed.append(sc.stem)
        if sc.stem == GLUE_STATE_SCENARIO:
            finals = data.get("final", {})
    d = json.loads(varsj.read_text())
    published = {f"fxpc/lvar/{v['name']}" for v in d["lvars"]} | {
        "fxpc/systems/running", "fxpc/systems/tick_ms", "fxpc/systems/start_state"}
    values = {f"fxpc/lvar/{k}": (v if v is not None else 0.0) for k, v in finals.items()}
    values.update({"fxpc/systems/running": 1, "fxpc/systems/start_state": 2})   # Apron, as the scenario
    nan = sum(1 for v in finals.values() if v is None)
    detail = (f"plugin exports {len(exported & need)}/5 entry points, imports only XPLM; {len(refs)} mapped "
              f"datarefs exist; scenarios passed: {', '.join(passed) or 'none'}; {len(d['lvars'])} L:vars published"
              + (f" ({nan} non-finite in FBW's own output, read as 0)" if nan else ""))
    return not problems, "; ".join(problems) or detail, published, values


HOST_SRC = Path(__file__).resolve().parent / "xplm_host.c"


def check_plugin_host(out, xplane):
    """Replay every scenario through the real plugin in the stand-in host."""
    import tomllib
    out = Path(out)
    so = out / "FXPC_A380X/plugins/fxpc_systems/lin_x64/fxpc_systems.xpl"
    cfg = out / "FXPC_A380X/plugins/fxpc_systems/systems.toml"
    host = out / "work/host/xplm_host"
    if not so.exists():
        return False, "plugin not installed"
    if not host.exists() or host.stat().st_mtime < HOST_SRC.stat().st_mtime:
        host.parent.mkdir(parents=True, exist_ok=True)
        r = subprocess.run(["gcc", "-O1", "-rdynamic", "-o", str(host), str(HOST_SRC), "-ldl", "-lm"],
                           capture_output=True, text=True)
        if r.returncode:
            return False, f"host does not compile: {r.stderr[:200]}"
    types = _xp_types(xplane)
    conf = tomllib.loads(cfg.read_text())
    refs = sorted(set(_config_refs(conf)))
    declare = []
    for r in refs + ["sim/time/paused", "sim/time/total_flight_time_sec", "sim/flightmodel/engine/ENGN_running"]:
        declare += ["simt", r, str(types.get(r, 2)), "0"]
    passed, problems, outputs, device_mins = [], [], {}, {}
    for sc in sorted(SCENARIOS.glob("*.toml")):
        data = tomllib.loads(sc.read_text())
        device_mins[sc.stem] = data.get("devices", {})
        script = list(declare)
        for k, v in data.get("sim", {}).items():
            script += ["sim", k, repr(float(v))]
        for st in data["step"]:
            for k, v in st.get("sim", {}).items():
                script += ["sim", k, repr(float(v))]
            for k, v in st.get("set", {}).items():
                script += ["set", f"fxpc/lvar/{k}", repr(float(v))]
            script += ["frames", str(round(st.get("run_s", 0) / 0.05))]
            for k, v in sorted(st.get("expect", {}).items()):
                script += ["expect", f"fxpc/lvar/{k}", repr(float(v))]
        # The probe's REST environment, which the host also defaults to, sets the parked aircraft.
        r = subprocess.run([str(host), str(so), *script], capture_output=True, text=True, timeout=120)
        text = r.stdout
        outputs[sc.stem] = text
        notfound = re.findall(r"dataref not found[^:]*: (\S+)", text)
        bad = [l for l in text.splitlines() if "FAIL" in l or "PANIC" in l or "panic" in l]
        # The in-sim trace ([trace] in systems.toml) must report the scenario's own cockpit writes:
        # that is what Log.txt will show when nacelle-sim clicks the same buttons.
        wrote = {k for st in data["step"] for k, v in st.get("set", {}).items()}
        traced = set(re.findall(r"trace t=[\d.]+ s: another plugin wrote (\S+)", text))
        if conf.get("trace", {}).get("max_lines", 0) and ("trace on:" not in text or not wrote <= traced):
            bad.append(f"trace missed writes: {sorted(wrote - traced)[:3]}")
        if r.returncode or "HOST_RESULT PASS" not in text or notfound or bad:
            problems.append(f"{sc.stem}: {bad[:3] or notfound[:3] or text.strip()[-200:]}")
        else:
            passed.append(sc.stem)
    # Late weather (sim run safety): airborne with no atmosphere yet, the plugin must wait, then
    # start in Cruise when pressure arrives, without the NaN panic FBW's code has at 0 Pa in flight.
    script = list(declare) + [
        "sim", "sim/weather/aircraft/barometer_current_pas", "0", "sim", "sim/flightmodel/failures/onground_any", "0",
        "frames", "20", "expect", "fxpc/systems/running", "0",
        "sim", "sim/weather/aircraft/barometer_current_pas", "101325", "frames", "40",
        "expect", "fxpc/systems/running", "1", "expect", "fxpc/systems/start_state", "6"]
    r = subprocess.run([str(host), str(so), *script], capture_output=True, text=True, timeout=120)
    outputs["late-weather"] = r.stdout
    bad = [l for l in r.stdout.splitlines() if "FAIL" in l or "PANIC" in l]
    if r.returncode or "HOST_RESULT PASS" not in r.stdout:
        problems.append(f"late-weather: {bad[:3] or r.stdout.strip()[-200:]}")
    else:
        passed.append("late-weather")
    summary = [l for l in text.splitlines() if l.startswith("HOST:") and "frames" in l]
    # Native displays (docs/60 §4d): every device the screens object binds that the plugin owns
    # (fxpc_*, not the XLua display test's fxpc_test_*) is created and drawn in every scenario, and every
    # fxpc_ device the plugin creates is bound to a screen. A scenario's `[devices.<id>]` table gives
    # minimum counts for that device's own calls in it (draws, polygons, lines, texts, masks), e.g. the
    # captain PFD's attitude sphere (a mask) once IR 1 is aligned.
    screens = out / "FXPC_A380X/objects/A380_COCKPIT_SCREENS.obj"
    bound = sorted({m for m in re.findall(r"ATTR_cockpit_device\s+(\S+)", screens.read_text() if screens.exists() else "")
                    if m.startswith("fxpc_") and not m.startswith("fxpc_test_")})
    drawn = {}
    for name, out_text in outputs.items():
        for m in re.finditer(r"HOST: device (\S+) (\d+)x(\d+): (\d+) draws, (\d+) polygons, (\d+) line calls, "
                             r"(\d+) texts, (\d+) masks", out_text):
            drawn.setdefault(m.group(1), {})[name] = dict(zip(("draws", "polygons", "lines", "texts", "masks"),
                                                              map(int, m.group(4, 5, 6, 7, 8))))
    for dev in bound:
        runs = drawn.get(dev, {})
        if len(runs) < len(outputs) or any(r["draws"] == 0 for r in runs.values()):
            problems.append(f"device {dev}: created and drawn in {len(runs)} of {len(outputs)} runs")
    unbound = sorted(d for d in drawn if d.startswith("fxpc_") and not d.startswith("fxpc_test_") and d not in bound)
    if unbound:
        problems.append(f"devices created but bound to no screen (overlays/models.toml [[screen]]): {unbound}")
    for sc, mins in device_mins.items():
        for dev, need in mins.items():
            got = drawn.get(dev, {}).get(sc, {})
            short = [f"{k} {got.get(k, 0)} < {v}" for k, v in need.items() if got.get(k, 0) < v]
            if short:
                problems.append(f"{dev} in {sc}: {', '.join(short)}")
    def scene(d):   # the scenario that sets minimums for the device, else the one with the most polygons
        runs = drawn.get(d, {})
        named = [sc for sc, mins in device_mins.items() if d in mins and sc in runs]
        return named[0] if named else max(runs, key=lambda sc: runs[sc]["polygons"], default=None)
    devs = "; ".join(f"{d}: {sum(v['draws'] for v in drawn.get(d, {}).values())} draws, "
                     f"{drawn.get(d, {}).get(scene(d), {}).get('polygons', 0)} polygons in {scene(d)}" for d in bound)
    return not problems, ("; ".join(problems) if problems else
                          f"scenarios through the real plugin: {', '.join(passed)}; "
                          + (summary[-1][6:] if summary else "") + (f"; devices {devs}" if devs else ""))


def run(out, xplane, log=print):
    global XPLANE_FOR_STUB
    XPLANE_FOR_STUB = xplane
    root = Path(out) / "FXPC_A380X"
    objects = sorted((root / "objects").glob("*.obj"))
    results = []

    def result(name, ok, detail):
        results.append((name, ok, detail))
        log(f"{'PASS' if ok else 'FAIL'}  {name}: {detail}")

    # systems (first: the Lua checks run in the systems' state)
    xp_d, xp_c = _xp_names(xplane)
    sys_ok, sys_detail, sys_published, sys_values = check_systems(out, xplane, xp_d)
    result("systems", sys_ok, sys_detail)
    result("plugin-host", *check_plugin_host(out, xplane))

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

    # winding (sim shots 2026-10-11: every triangle was reversed since run 3)
    bad, low = [], 1.0
    for o in objects:
        w = winding_share(o)
        if w is None:
            continue
        low = min(low, w[0])
        bad += [f"{o.name}: {nm}" for nm in w[1]]
    result("winding", bool(objects) and not bad,
           f"{len(objects)} objects; no batch with most triangles reversed; lowest object share of "
           f"front faces {low:.0%} (FBW's smoothed normals)" if not bad else
           f"{len(bad)} batches mostly reversed: {bad[:4]}")

    # clicks (nacelle-sim's run 9: pushbutton clicks only landed on the rim, left of the button)
    click_objs = [o for o in objects if o.name.endswith("_CLICK.obj")]
    holes, checked, unstated = {}, 0, 0
    for co in click_objs:
        prefix = co.name[:-len("CLICK.obj")]
        h, n, u = click_holes(co, [o for o in objects if o.name.startswith(prefix) and o != co])
        holes.update(h)
        checked += n
        unstated += u
    worst = sorted(holes.items(), key=lambda kv: -kv[1])
    result("clicks", bool(click_objs) and checked > 0 and not holes and not unstated,
           f"{checked} travelling controls: each click zone covers the control's visible face (node and "
           f"_SEQn legends) along its travel; every click batch states its manipulator"
           if not holes and not unstated and checked else
           f"{len(holes)} of {checked} controls have click-zone holes over their face "
           f"{[f'{c} {m:.0%}' for c, m in worst[:4]]}; {unstated} click batches without their own ATTR_manip")

    # overrides
    rep_o = Path(out) / "reports/models.json"
    forced = sorted({f"{name} (by {m['override'][0]})" for r in (json.loads(rep_o.read_text()) if rep_o.exists() else [])
                     for name, m in r.get("materials", {}).items()
                     if m.get("override") and m["override"][1] == "BLEND" and m["override"][2] == "opaque"})
    n_ov = sum(1 for r in (json.loads(rep_o.read_text()) if rep_o.exists() else [])
               for m in r.get("materials", {}).values() if m.get("override"))
    result("overrides", rep_o.exists() and not forced,
           f"{n_ov} overridden materials, none translucent in glTF made opaque" if not forced else
           f"translucent glTF materials made opaque: {forced[:4]}")

    # glue-lua
    script = root / "plugins/xlua/scripts/fxpc/fxpc.lua"
    glue_drefs, glue_cmds, glue_found, glue_simfound, glue_xpcmds = set(), set(), set(), set(), set()
    if script.exists():
        rc, so, se = run_glue(script, M2 + GLUE_REPORT, sys_values)
        ok_line = [l for l in so.splitlines() if l.startswith("FXPC_OK")]
        bad = [l.split()[1] for l in so.splitlines() if l.startswith("FXPC_BAD")]
        # XLua runs a script in a namespace whose parent is the master _G (init.lua create_namespace):
        # writes through _G miss the script's dataref properties (sim run 6), and the stub cannot see it.
        code = re.sub(r"--[^\n]*", "", re.sub(r'"(?:[^"\\\n]|\\.)*"', '""', script.read_text()))
        if re.search(r"\b_G\b", code):
            bad.append("uses _G (XLua namespace: writes there miss the script's datarefs)")
        # XLua turns a global table into a namespace proxy that pairs/ipairs/# cannot walk (run 7).
        gtabs = set(re.findall(r"^([A-Za-z_]\w*) = \{", code, re.M))
        walked = sorted(t for t in gtabs if re.search(rf"(?:\bi?pairs\(\s*{t}\s*\)|#{t}\b)", code))
        if walked:
            bad.append(f"walks global tables {walked} (XLua namespace proxies them; make them local)")
        rep = [l.split("\t") for l in so.splitlines() if l.startswith("FXPC_GLUE")]
        if rep:
            flt, err, lamps = rep[0][1:4]
            if flt != "2":
                bad.append(f"flight-file values not applied (flt_init {flt})")
            if err != "-":
                bad.append(f"Lua error caught in after_physics: {err[:120]}")
            if not float(lamps or 0) > 0:
                bad.append("no lamp lit in the M4 state (lamps_lit 0)")
        else:
            bad.append("no glue self-report")
        glue_drefs = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_DREF")}
        glue_cmds = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_CMD")}
        glue_found = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_FOUND")}
        glue_simfound = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_SIMFOUND")}
        glue_xpcmds = {l.split(None, 1)[1] for l in so.splitlines() if l.startswith("FXPC_XPCMD")}
        ok = rc == 0 and ok_line and not bad
        result("glue-lua", ok, (f"{ok_line[0].split()[1]} datarefs, {ok_line[0].split()[2]} commands ran"
                                if ok_line else "did not finish") + (f"; error: {se.strip()[:200]}" if rc else "")
               + (f"; flight-file values applied, {rep[0][3]} lamps lit in the M4 state" if rep and not bad else "")
               + (f"; problems: {bad[:5]}" if bad else ""))
        m2 = [l.split()[1:] for l in so.splitlines() if l.startswith("FXPC_M2")]
        if m2:
            a0, l0, a1, l1 = map(float, m2[0])
            result("scenario-M2", (a0, l0, a1, l1) == (0.0, 1.0, 1.0, 0.0),
                   f"L:var {a0:g}->{a1:g}, OFF lamp {l0:g}->{l1:g} (expected 0->1, 1->0)")
        else:
            result("scenario-M2", False, "scenario did not run")
    else:
        result("glue-lua", not all_refs["commands"], "no XLua script generated")

    # panel-<NAME>
    for name, ok, detail in check_panels(out, script, sys_values):
        result(name, ok, detail)

    # display-test
    result("display-test", *check_display_test())

    # scenario-gear
    pl = Path(out) / "work" / "placement.json"
    gear_objs = [o for o in objects if o.name.startswith(("A380_GEAR_BODY", "A380_GEAR_WING"))]
    if script.exists() and pl.exists() and gear_objs:
        rc, so, se = run_glue(script, DUMP, sys_values)
        names = dict(re.findall(r'^(\w+) = (?:create|find)_dataref\("([^"]+)"', script.read_text(), re.M))
        vals = {names[l.split()[1]]: float(l.split()[2]) for l in so.splitlines()
                if l.startswith("FXPC_VAL") and l.split()[1] in names}
        target = json.loads(pl.read_text())["base"]["ground_y_m"]
        low = min(animated_min_y(o, vals) for o in gear_objs)
        result("scenario-gear", abs(low - target) < 0.05,
               f"gear down: lowest wheel {low:.3f} m, ground {target:.3f} m (difference {low - target:+.3f} m)")
    else:
        result("scenario-gear", False, "no glue, placement or gear objects")

    # exterior-rest
    ext = [o for o in objects if not o.name.startswith(("A380_COCKPIT", "A380_GEAR", "A380_LIGHTS"))
           and "ANIM_" in o.read_text(errors="replace")]
    if script.exists() and ext:
        saved = STUB
        globals()["STUB"] = STUB.replace("__index = function() return 1 end", "__index = function() return 0 end") \
            .replace("return 1   -- a scalar", "return 0   -- a scalar")
        try:
            rc, so, se = run_glue(script, DUMP, sys_values)
        finally:
            globals()["STUB"] = saved
        names = dict(re.findall(r'^(\w+) = (?:create|find)_dataref\("([^"]+)"', script.read_text(), re.M))
        vals = {names[l.split()[1]]: float(l.split()[2]) for l in so.splitlines()
                if l.startswith("FXPC_VAL") and l.split()[1] in names}
        vals.update(sys_values)
        moved = []
        for o in ext:
            a, r = animated_bbox(o, vals), animated_bbox(o, {}, animate=False)
            d = float(np.abs(np.concatenate([a[0] - r[0], a[1] - r[1]])).max())
            if d > 0.5:
                moved.append(f"{o.name} {d:.2f} m")
        result("exterior-rest", not moved and rc == 0,
               f"{len(ext)} animated exterior objects at rest within 0.5 m of their glTF pose"
               if not moved else f"moved at rest: {moved[:5]}")
    else:
        result("exterior-rest", True, "no animated exterior objects")

    # lod-policy
    multi = [o.name for o in objects if o.read_text(errors="replace").count("\nATTR_LOD") > 1]
    result("lod-policy", not multi, f"{len(multi)} objects with several LODs" + (f": {multi[:3]}" if multi else ""))

    # texture-budget (sim run 5: 3.09 G loaded texels; X-Plane scaled all textures 2-4x and reloaded them
    # every ~10 s). Counts each texture an object references once, at its top level.
    import tomllib
    budget = float(tomllib.loads((Path(__file__).resolve().parents[2] / "overlays/models.toml").read_text())
                   .get("textures", {}).get("texel_budget", 0))
    names = {ln.split()[-1] for o in objects for ln in o.read_text(errors="replace").splitlines()
             if ln.startswith("TEXTURE")}
    texels, biggest = 0, []
    for n in names:
        tp = objects[0].parent / n if objects else Path(n)
        if not tp.exists():
            continue                     # obj8-lint reports missing textures
        if tp.suffix.lower() == ".dds":
            head = tp.read_bytes()[:20]
            w, h = int.from_bytes(head[16:20], "little"), int.from_bytes(head[12:16], "little")
        else:
            w, h = _png_size(tp)
        texels += w * h
        biggest.append((w * h, n))
    biggest.sort(reverse=True)
    result("texture-budget", not budget or texels <= budget,
           f"{len(names)} textures, {texels / 1e9:.2f} G texels loaded (budget {budget / 1e9:.2f} G, Laminar A330 ~1.5 G)"
           + ("" if not budget or texels <= budget else f"; largest {[b[1] for b in biggest[:3]]}"))

    # names
    strip = lambda d: re.sub(r"\[\d+\]$", "", d)
    missing_d = sorted(d for d in all_refs["datarefs"]
                       if not (strip(d) in xp_d or d in glue_drefs or d in sys_published))
    found_unpublished = sorted(f for f in glue_found if f not in sys_published)
    missing_d += [f"(glue finds) {f}" for f in found_unpublished]
    missing_d += [f"(glue finds) {f}" for f in sorted(glue_simfound) if f not in xp_d]
    missing_c_glue = [f"(glue fires) {c}" for c in sorted(glue_xpcmds) if c not in xp_c]
    missing_c = sorted(c for c in all_refs["commands"] if not (c in xp_c or c in glue_cmds)) + missing_c_glue
    lt = Path(xplane) / "Resources/bitmaps/world/lites/lights.txt"
    xp_lights = set(re.findall(r"^\s*LIGHT_PARAM_DEF\s+(\S+)", lt.read_text(errors="replace"), re.M)) if lt.exists() else set()
    missing_c += sorted(f"light:{n}" for n in all_refs["lights"] if n not in xp_lights)
    # A created name with spaces or parentheses is RPN that leaked into a name (sim run 5:
    # "fxpc/lvar/A380X_RMP_1_HF_CALL_1 (L:A32NX_OVHD_INTLT_ANN", a template suffix dropped).
    missing_d += [f"(malformed) {d}" for d in sorted(glue_drefs) if re.search(r"[\s()]", d)]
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
        # Draw order (sim run 7): translucent glass drawn before the screens hid them, so every object
        # with glTF BLEND geometry (models.json "translucent") must come after every other object.
        order = [Path(f).name for _, f in sorted((int(i), f) for i, f in
                 re.findall(r"^P _obja/(\d+)/_v10_att_file_stl (\S+)$", text, re.M))]
        rep_j = Path(out) / "reports/models.json"
        transl = {o["file"] for r in json.loads(rep_j.read_text()) for o in r.get("objects", [])
                  if o.get("translucent")} if rep_j.exists() else set()
        first_t = next((i for i, f in enumerate(order) if f in transl), len(order))
        late_opaque = [f for f in order[first_t:] if f not in transl]
        # Glass (runs 4-8: the PFD/ND showed the ground through the panel): "only objects tagged as
        # glass will be drawn as properly translucent" (Plane Maker Manual.html:3330 [sourced]); the
        # glass lighting mode is bit 1 of _obj_flags on every glass object Laminar ships [measured].
        flags = {Path(f).name: int(v) for i, v in re.findall(r"^P _obja/(\d+)/_obj_flags (\S+)$", text, re.M)
                 for j, f in re.findall(r"^P _obja/(\d+)/_v10_att_file_stl (\S+)$", text, re.M) if i == j}
        not_glass = sorted(f for f in transl if not flags.get(f, 0) & 2)
        result("assembly", not missing and not no_afl and mcdu and not late_opaque and not not_glass,
               f"{acfs[0].name} attaches {len(attached)} objects, {len(afls)} airfoils resolve"
               + (f"; not attached: {missing[:5]}" if missing else "")
               + (f"; missing airfoils: {no_afl}" if no_afl else "")
               + ("; Airbus FMGS logic without an MCDU device (X-Plane will refuse to load)" if not mcdu else "")
               + (f"; {len(transl)} translucent objects drawn last" if not late_opaque else
                  f"; drawn after translucent objects: {late_opaque[:3]}")
               + (f"; translucent but not attached as glass: {not_glass[:3]} ({len(not_glass)})" if not_glass
                  else "; all attached as glass"))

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
