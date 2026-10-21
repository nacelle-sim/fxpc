"""fxpc: the FXPC conversion factory (docs/60).

    fxpc build    --upstream PATH [--parts GLOB] [--out out]   ingest + classify + models + preview
    fxpc ingest   --upstream PATH                              stage 1: manifest of pinned upstream
    fxpc classify --upstream PATH                              stage 2: docs/10 classes per file
    fxpc models   --upstream PATH [--parts GLOB]               stages 4a/4e: OBJ8 + textures
    fxpc systems  --upstream PATH                              stage 4c: FBW's Rust systems as an XPLM plugin
    fxpc preview  [--parts GLOB]                               stage 6 (static): render the output
    fxpc bench    [--port N] [--open] | render DISPLAY OUT ...  native displays outside X-Plane (bench.py)

Outputs (all under --out, gitignored): work/ (manifest, classes), FXPC_A380X/objects/, reports/.
"""
import argparse
import fnmatch
import json
import os
import re
import shutil
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

from . import ingest as stage12
from . import templates
from .behaviour import collect as collect_behaviour
from .glue import Glue
from .models import Rules, convert_part, write_report
from .parts import discover
from .preview import render
from .upstream import Upstream

REPO = Path(__file__).resolve().parents[2]
OVERLAYS = REPO / "overlays"
XPLANE = Path(os.environ.get("XPLANE_ROOT", "/mnt/data/X-Plane 12"))
XLUA_SRC = XPLANE / "Aircraft/Laminar Research/Airbus A330-300/plugins/xlua"   # MIT/X11 (Laminar)


def _load(name):
    with open(OVERLAYS / name, "rb") as f:
        return tomllib.load(f)


def _upstream(args):
    path = args.upstream or os.environ.get("FBW_UPSTREAM") or (REPO / "fbw-aircraft")
    return Upstream(path)


def cmd_ingest(args):
    up = _upstream(args)
    m = stage12.ingest(up, _load("classes.toml"), Path(args.out) / "work")
    print(f"ingest: {len(m['files']):,} files; aircraft {m['shas']['aircraft'][:7]}, "
          f"large-files {m['shas']['large-files'][:7]}")
    return m


def cmd_classify(args, manifest=None):
    up = _upstream(args)
    work = Path(args.out) / "work"
    if manifest is None:
        mp = work / "manifest.json"
        manifest = json.loads(mp.read_text()) if mp.exists() else cmd_ingest(args)
    classes, counts, unclassified = stage12.classify(up, _load("classes.toml"), manifest, work)
    print("classify: " + ", ".join(f"{k} {v:,}" for k, v in counts.most_common())
          + f"  (report: {work / 'classes.md'})")
    return classes


def _select(parts, pattern):
    if not pattern:
        return parts
    pats = pattern.split(",")
    return [p for p in parts if any(fnmatch.fnmatchcase(p.name, q) for q in pats)]


def cmd_models(args, classes=None):
    up = _upstream(args)
    out = Path(args.out)
    if classes is None:
        cp = out / "work" / "classes.json"
        classes = json.loads(cp.read_text())["files"] if cp.exists() else cmd_classify(args)
    rules = Rules(_load("models.toml"))
    parts, problems = discover(up)
    for p in problems:
        print(f"parts: {p}")
    sel = _select(parts, args.parts or ",".join(rules.data.get("build", {}).get("parts", [])))
    if not sel:
        raise SystemExit(f"no parts match {args.parts!r}; known: {', '.join(p.name for p in parts)}")
    objects = out / "FXPC_A380X" / "objects"
    records = []
    behaviour_records = []
    from . import systems as sysmod
    sys_cfg = out / "work" / "systems.toml"
    flt_init = sysmod.flt_init(up, _load("systems.toml"))
    flt_raw = sysmod.flt_raw(up, _load("systems.toml"))
    owned = sysmod.owned_lvars(out)
    if not owned:
        print("glue: systems not built (./fxpc systems); every L:var is created by the glue")
    glue = Glue(_load("mapping.toml"), owned=owned, flt_init=flt_init, flt_raw=flt_raw)
    behaviour_lines = []
    only = set(args.only_nodes.split(",")) if getattr(args, "only_nodes", None) else None

    def gate(path):
        return stage12.allowed(classes, up.rel(path))

    # Behaviour for every part (template rules enabled per part type in overlays/models.toml).
    allow = rules.data.get("behaviour", {})
    uses_by_part, problems_by_part = {}, {}
    for part in parts:
        pr = []
        uses_by_part[part.name] = collect_behaviour(up, part.xml_rel, templates.RULES.keys(), pr)
        problems_by_part[part.name] = pr

    # Placement: where the aircraft sits in the base .acf, baked into all geometry.
    from .assemble import base_acf_path
    from .placement import compute as compute_placement
    # The gear legs' extension animations (l_b_gear, r_w_gear, c_gear, …) set where the wheels are.
    gear_uses = [u for part in parts if not part.interior for u in uses_by_part[part.name]
                 if u.template == "ASOBO_GT_Anim"
                 and re.fullmatch(r"[lrc](_[bw])?_gear", u.params.get("ANIM_NAME", ""))]
    offset, pinfo = compute_placement(base_acf_path(XPLANE, OVERLAYS), parts, gear_uses, rules.skip_reason)
    (out / "work").mkdir(parents=True, exist_ok=True)
    (out / "work" / "placement.json").write_text(json.dumps({"offset_m": [float(x) for x in offset], **pinfo},
                                                            indent=1, default=str))

    for part in sel:
        lod = part.lods[0]
        gl = up.rel(lod.path)
        bins = [up.rel(b) for b in Path(lod.path).parent.glob(Path(lod.path).stem + ".bin*")]
        blocked = [f for f in [gl, *bins] if not stage12.allowed(classes, f)]
        if blocked:
            print(f"{part.name}: BLOCKED by licence gate: {blocked}")
            records.append({"part": part.name, "blocked": blocked})
            continue
        bindings = None
        if not args.no_behaviour:
            kind = "interior" if part.interior else "exterior"
            bindings = templates.apply(uses_by_part[part.name], glue, only, allow.get(kind, {}))
            behaviour_records += [{"part": part.name, "template": u.template, "node": u.node_id,
                                   "anim": u.params.get("ANIM_NAME"), "status": st, "detail": d}
                                  for u, st, d in bindings.uses]
            if any(status == "converted" for _, status, _ in bindings.uses):
                behaviour_lines += _behaviour_summary(part.name, bindings, problems_by_part[part.name])
        t0 = time.time()
        print(f"{part.name}: {', '.join(l.rel.rsplit('/', 1)[-1] for l in part.lods)}")
        rec = convert_part(up, part, objects, rules, textures=not args.no_textures, force=args.force,
                           gate=gate, bindings=bindings, offset=offset)
        rec["seconds"] = round(time.time() - t0, 1)
        records.append(rec)
        # Objects this part no longer writes (e.g. renamed by the glass split, 2026-10-11) would still be
        # attached by assemble.py, which takes every .obj in the folder.
        made = {o["file"] for o in rec.get("objects", [])}
        for old in objects.glob(f"{part.name}_*.obj"):
            if old.name not in made and not any(old.name.startswith(f"{q.name}_") and q.name != part.name
                                                 and len(q.name) > len(part.name) for q in parts):
                print(f"  removed stale {old.name}")
                old.unlink()

    if any(not p.interior for p in sel):
        from .lights import build as build_lights
        build_lights(up, parts, objects, offset=offset)

    if glue.lvars or glue.commands:
        root = out / "FXPC_A380X" / "plugins" / "xlua"
        stats = glue.write(root / "scripts" / "fxpc" / "fxpc.lua")
        _bundle_xlua(root)
        print(f"glue: {stats['lvars']} L:var datarefs ({stats['found']} owned by the systems plugin), "
              f"{stats['derived']} derived, {stats['commands']} commands, up to {stats['flt_init']} flight-file "
              f"initial values -> {root / 'scripts/fxpc/fxpc.lua'}")
    write_report([r for r in records if "blocked" not in r], out / "reports", behaviour_lines)
    (out / "reports" / "behaviour.json").write_text(json.dumps(behaviour_records, indent=0))
    panels = rules.data.get("panels", {})
    if panels:
        from collections import Counter
        lines = ["# Panel coverage (overlays/models.toml [panels])", ""]
        for name, spec in panels.items():
            mine = [r for r in behaviour_records if r["node"] and
                    any(fnmatch.fnmatchcase(r["node"], q) for q in spec["nodes"])]
            st = Counter(r["status"] for r in mine)
            lines += [f"## {name}", "", f"{len(mine)} uses: " + ", ".join(f"{k} {v}" for k, v in st.most_common()), ""]
            lines += [f"- {r['status']}: {r['template']} {r['node']}" + (f" ({r['detail']})" if r["detail"] else "")
                      for r in mine if r["status"] != "converted" or r["detail"]]
            lines.append("")
        (out / "reports" / "panels.md").write_text("\n".join(lines))
    _write_build_manifest(up, out, records)
    return records


def _behaviour_summary(part, b, problems):
    from collections import Counter
    st = Counter((u.template, status) for u, status, _ in b.uses)
    rows = sorted({t for t, _ in st}, key=lambda t: -sum(v for (tt, _), v in st.items() if tt == t))
    lines = [f"## {part}", "", "| Template | uses | converted | skipped | no rule |", "|---|---:|---:|---:|---:|"]
    for t in rows[:40]:
        lines.append(f"| {t} | {sum(v for (tt, _), v in st.items() if tt == t)} | {st[(t, 'converted')]} "
                     f"| {st[(t, 'skipped')]} | {st[(t, 'no rule')] + st[(t, 'not enabled')]} |")
    skipped = [(u, d) for u, status, d in b.uses if status == "skipped"]
    if skipped:
        lines += ["", "Skipped uses:"] + [f"- {u.template} {u.node_id}: {d}" for u, d in skipped[:50]]
    if problems:
        from collections import Counter as C
        lines += ["", "Behaviour parse problems:"] + [f"- {k} ({v}×)" for k, v in C(problems).most_common(20)]
    return lines + [""]


def _bundle_xlua(root):
    """Copy Laminar's XLua plugin (MIT/X11) from the local X-Plane install next to our script."""
    if not XLUA_SRC.is_dir():
        print(f"glue: XLua not found at {XLUA_SRC}; copy it into {root} by hand")
        return
    for item in ("init.lua", "StackTracePlus.lua", "lin_x64", "mac_x64", "win_x64"):
        src = XLUA_SRC / item
        if src.is_dir():
            shutil.copytree(src, root / item, dirs_exist_ok=True)
        elif src.exists():
            shutil.copy2(src, root / item)


def _write_build_manifest(up, out, records):
    root = out / "FXPC_A380X"
    root.mkdir(parents=True, exist_ok=True)
    for f in ("NOTICE.md", "CREDITS.md"):
        if (REPO / f).exists():
            shutil.copy2(REPO / f, root / f)
    manifest = {"built": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                "upstream": up.shas(),
                "parts": [{"part": r["part"], "objects": [o["file"] for o in r.get("objects", [])],
                           "blocked": r.get("blocked")} for r in records]}
    (root / "fxpc_build.json").write_text(json.dumps(manifest, indent=1))


def cmd_preview(args):
    out = Path(args.out)
    objects = out / "FXPC_A380X" / "objects"
    objs = sorted(objects.glob("*.obj"))
    if args.parts:
        pats = args.parts.split(",")
        objs = [o for o in objs if any(fnmatch.fnmatchcase(o.name, q + "_*") for q in pats)]
    if not objs:
        raise SystemExit(f"no objects in {objects}")
    shas = json.loads((out / "FXPC_A380X" / "fxpc_build.json").read_text())["upstream"]
    title = (f"FXPC: FlyByWire A380X -> X-Plane 12 OBJ8 (rendered from the converted objects). "
             f"Model (c) FlyByWire Simulations, CC BY-NC 4.0, modified. Upstream {shas['aircraft'][:7]}")
    # Camera directions in X-Plane axes (+X right, +Y up, -Z forward).
    views = {"front_left_34": (-1.0, 0.45, -1.0), "rear_right_34": (1.0, 0.4, 1.2),
             "left_side": (-1.0, 0.0, 0.0)}
    for name, cam in views.items():
        png = out / "preview" / f"{name}.png"
        t0 = time.time()
        stats = render(objs, png, cam=cam, title=title)
        print(f"preview: {png} ({stats['pixels']:,} px covered, {time.time() - t0:.0f} s)")
    # Captain's view (docs/60 stage 6), from the eye point assemble gives the .acf (placement is
    # baked into the geometry, so the eye moves with it).
    cockpit = [o for o in objs if o.name.startswith("A380_COCKPIT_")]
    if cockpit:
        pl = out / "work" / "placement.json"
        placed = json.loads(pl.read_text())["offset_m"] if pl.exists() else (0.0, 0.0, 0.0)
        eye = [e + p for e, p in zip(_eye_point(_upstream(args)), placed)]
        png = out / "preview" / "cockpit_captain.png"
        t0 = time.time()
        stats = render(cockpit, png, eye=eye, title=title)
        print(f"preview: {png} ({stats['pixels']:,} px covered, {time.time() - t0:.0f} s)")


def _eye_point(up):
    """Captain eye, X-Plane axes (m): FBW cameras.cfg `eyepoint` (feet: longitudinal, lateral,
    vertical from the reference datum, which flight_model.cfg puts at 0,0,0) plus the "Pilot"
    camera's InitialXyz (m) [inferred composition; agrees within 0.2 m with the captain seat node
    SEAT_CPT_MOVE_FWD_AFT plus 0.9 m]."""
    import re as _re
    txt = up.resolve("common/config/cameras.cfg").read_text(errors="replace")
    lon, lat, vert = map(float, _re.search(r"eyepoint\s*=\s*([-\d.]+),\s*([-\d.]+),\s*([-\d.]+)", txt).groups())
    pilot = txt.split('Title ="Pilot"', 1)[1]
    cx, cy, cz = map(float, _re.search(r"InitialXyz\s*=\s*([-\d.]+),\s*([-\d.]+),\s*([-\d.]+)", pilot).groups())
    ft = 0.3048
    gltf = (-(lat * ft) - cx, vert * ft + cy, lon * ft + cz)      # glTF: +X left, +Z forward
    return (-gltf[0], gltf[1], -gltf[2])


def cmd_systems(args):
    from . import systems as sysmod
    up = _upstream(args)
    cp = Path(args.out) / "work" / "classes.json"
    classes = json.loads(cp.read_text())["files"] if cp.exists() else cmd_classify(args)
    n = sysmod.licence_gate(classes)
    t0 = time.time()
    cfg, init = sysmod.write_config(up, args.out)
    paths = sysmod.build(up, args.out)
    d = sysmod.probe_vars(paths, args.out, cfg)
    written = sum(1 for v in d["lvars"] if v["writes"])
    mapped = sum(1 for a in d["avars"] if a["ref"])
    print(f"systems: FBW a380_systems built natively ({time.time() - t0:.0f} s): {len(d['lvars'])} L:vars "
          f"({written} written by the systems), {len(d['avars'])} A:vars ({mapped} from datarefs), "
          f"flight-file initial values for {len(init)} start states; {n} PORTABLE crate files compiled; "
          f"{paths['tests']} unit tests passed -> {args.out}/work/systems_vars.json")


def cmd_assemble(args):
    from .assemble import assemble
    from . import systems as sysmod
    up = _upstream(args)
    parts, _ = discover(up)
    assemble(args.out, XPLANE, [p.name for p in parts if p.interior], _eye_point(up), OVERLAYS)
    pkg = Path(args.out) / "work" / "systems"
    rel = pkg / "target" / "release"
    if (rel / "libfxpc_systems.so").exists():
        dst = sysmod.install({"plugin": rel / "libfxpc_systems.so", "pkg": pkg}, Path(args.out) / "FXPC_A380X",
                             Path(args.out) / "work" / "systems.toml", up)
        print(f"assemble: systems plugin -> {dst}")
    else:
        print("assemble: systems plugin not built (./fxpc systems)")


def cmd_variant(args):
    from .variants import build
    build(args.out, args.kind)


def cmd_check(args):
    from .check import run
    ok, _ = run(args.out, XPLANE)
    print("READY for the sim test" if ok else "NOT READY: fix the FAIL lines above")
    return 0 if ok else 1


def cmd_shot(args):
    from .simshot import run
    run(args.out, XPLANE, REPO / "xplane-sdk", args.folder, args.script, timeout=args.timeout)


def cmd_bench(args):
    from .bench import run
    return run(_upstream(args), args.out, XPLANE, args)


def cmd_build(args):
    m = cmd_ingest(args)
    classes = cmd_classify(args, m)
    cmd_systems(args)
    cmd_models(args, classes)
    cmd_assemble(args)
    if not args.no_preview:
        cmd_preview(args)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="fxpc", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("build", "ingest", "classify", "systems", "models", "preview", "assemble", "check", "variant", "shot",
                 "bench"):
        sp = sub.add_parser(name)
        sp.add_argument("--upstream", help="FBW aircraft checkout (default: $FBW_UPSTREAM or ./fbw-aircraft)")
        sp.add_argument("--out", default=str(REPO / "out"))
        if name in ("build", "models", "preview"):
            sp.add_argument("--parts", help="comma-separated part globs, e.g. 'A380_FUSELAGE,A380_WINGS'")
        if name in ("build", "models"):
            sp.add_argument("--no-textures", action="store_true")
            sp.add_argument("--force", action="store_true", help="rewrite textures that already exist")
            sp.add_argument("--no-behaviour", action="store_true", help="static models only")
            sp.add_argument("--only-nodes", help="apply behaviour rules to these NODE_IDs only (comma-separated)")
        if name == "build":
            sp.add_argument("--no-preview", action="store_true")
        if name == "shot":
            sp.add_argument("script", help="fxpc_shot script (tools/fxpc/shot/fxpc_shot.c lists the commands)")
            sp.add_argument("--folder", default="FXPC_A380X", help="output aircraft folder to test")
            sp.add_argument("--timeout", type=int, default=420)
        if name == "variant":
            sp.add_argument("kind", choices=["nomat", "display", "dds"])
        if name == "bench":
            sp.add_argument("--port", type=int, default=8380)
            sp.add_argument("--open", action="store_true", help="open the page in the default browser")
            sp.add_argument("render", nargs=argparse.REMAINDER,
                            help="render DISPLAY OUT.svg|OUT.png [ARGS]: one frame instead of the live page; "
                                 "golden --save|--compare NAME: the frames in bridge/bench/golden.toml")
    args = ap.parse_args(argv)
    rc = {"build": cmd_build, "ingest": cmd_ingest, "classify": cmd_classify, "models": cmd_models,
            "preview": cmd_preview, "assemble": cmd_assemble, "check": cmd_check, "systems": cmd_systems,
            "variant": cmd_variant, "shot": cmd_shot, "bench": cmd_bench}[args.cmd](args)
    return rc if isinstance(rc, int) else 0   # stage functions return their results, not exit codes


if __name__ == "__main__":
    sys.exit(main())
