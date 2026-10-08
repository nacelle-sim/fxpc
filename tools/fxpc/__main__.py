"""fxpc: the FXPC conversion factory (docs/60).

    fxpc build    --upstream PATH [--parts GLOB] [--out out]   ingest + classify + models + preview
    fxpc ingest   --upstream PATH                              stage 1: manifest of pinned upstream
    fxpc classify --upstream PATH                              stage 2: docs/10 classes per file
    fxpc models   --upstream PATH [--parts GLOB]               stages 4a/4e: OBJ8 + textures
    fxpc preview  [--parts GLOB]                               stage 6 (static): render the output

Outputs (all under --out, gitignored): work/ (manifest, classes), FXPC_A380X/objects/, reports/.
"""
import argparse
import fnmatch
import json
import os
import shutil
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

from . import ingest as stage12
from .models import Rules, convert_part, write_report
from .parts import discover
from .preview import render
from .upstream import Upstream

REPO = Path(__file__).resolve().parents[2]
OVERLAYS = REPO / "overlays"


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
    sel = _select(parts, args.parts)
    if not sel:
        raise SystemExit(f"no parts match {args.parts!r}; known: {', '.join(p.name for p in parts)}")
    objects = out / "FXPC_A380X" / "objects"
    records = []

    def gate(path):
        return stage12.allowed(classes, up.rel(path))

    for part in sel:
        lod = part.lods[0]
        gl = up.rel(lod.path)
        bins = [up.rel(b) for b in Path(lod.path).parent.glob(Path(lod.path).stem + ".bin*")]
        blocked = [f for f in [gl, *bins] if not stage12.allowed(classes, f)]
        if blocked:
            print(f"{part.name}: BLOCKED by licence gate: {blocked}")
            records.append({"part": part.name, "blocked": blocked})
            continue
        t0 = time.time()
        print(f"{part.name}: {lod.rel}")
        rec = convert_part(up, part, objects, rules, textures=not args.no_textures, force=args.force,
                           gate=gate)
        rec["seconds"] = round(time.time() - t0, 1)
        records.append(rec)

    write_report([r for r in records if "blocked" not in r], out / "reports")
    _write_build_manifest(up, out, records)
    return records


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


def cmd_build(args):
    m = cmd_ingest(args)
    classes = cmd_classify(args, m)
    cmd_models(args, classes)
    if not args.no_preview:
        cmd_preview(args)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="fxpc", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("build", "ingest", "classify", "models", "preview"):
        sp = sub.add_parser(name)
        sp.add_argument("--upstream", help="FBW aircraft checkout (default: $FBW_UPSTREAM or ./fbw-aircraft)")
        sp.add_argument("--out", default=str(REPO / "out"))
        if name in ("build", "models", "preview"):
            sp.add_argument("--parts", help="comma-separated part globs, e.g. 'A380_FUSELAGE,A380_WINGS'")
        if name in ("build", "models"):
            sp.add_argument("--no-textures", action="store_true")
            sp.add_argument("--force", action="store_true", help="rewrite textures that already exist")
        if name == "build":
            sp.add_argument("--no-preview", action="store_true")
    args = ap.parse_args(argv)
    {"build": cmd_build, "ingest": cmd_ingest, "classify": cmd_classify, "models": cmd_models,
     "preview": cmd_preview}[args.cmd](args)


if __name__ == "__main__":
    sys.exit(main())
