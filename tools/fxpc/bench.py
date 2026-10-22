"""./fxpc bench: the native cockpit displays outside X-Plane (bridge/src/bin/display_bench/).

    ./fxpc bench [--port 8380] [--open]                 live page at http://127.0.0.1:8380/
    ./fxpc bench render DISPLAY OUT.svg|OUT.png [ARGS]  one frame; ARGS as the page's "copy command":
        --set K=V (manual input), --time S, or --systems [--state S] then, in order,
        --action NAME | --run S | --sim DATAREF=V | --lvar NAME=V
    ./fxpc bench golden --save NAME | --compare NAME   the frames in bridge/bench/golden.toml ->
        out/bench/golden/NAME/ (compare: render again and list every frame that differs by a byte)

The page draws each display with the plugin's own drawing code (SVG backend) from manual inputs or
from FBW's systems running natively (presets: bridge/bench/bench.toml), overlays the FCOM figures in
fcom/figs/ (local only), and saves click notes to out/bench/notes/ (JSON + the frame as SVG).
Builds only the bench binary (incremental cargo); systems mode reads out/work/systems.toml.
"""
import filecmp
import os
import shutil
import subprocess
import tomllib
import webbrowser
from pathlib import Path

from . import systems as sysmod

REPO = Path(__file__).resolve().parents[2]
GOLDEN = REPO / "bridge" / "bench" / "golden.toml"


def _render(exe, common, display, svg, rest):
    r = subprocess.run([str(exe), "render", display, str(svg), *common, *rest], text=True, capture_output=True)
    if r.returncode != 0:
        raise SystemExit(f"{display}: " + (r.stderr.strip() or f"render failed ({r.returncode})"))


def golden(exe, common, out, argv):
    """Renders every golden frame; --save keeps them as NAME, --compare diffs them against NAME."""
    if len(argv) != 2 or argv[0] not in ("--save", "--compare"):
        raise SystemExit("usage: ./fxpc bench golden --save NAME | --compare NAME")
    mode, name = argv
    frames = tomllib.loads(GOLDEN.read_text())["golden"]
    base = Path(out) / "bench" / "golden"
    dst = base / name if mode == "--save" else base / f".compare-{name}"
    if mode == "--compare" and not (base / name).is_dir():
        raise SystemExit(f"no golden set {name} in {base} (run --save {name} first)")
    shutil.rmtree(dst, ignore_errors=True)
    dst.mkdir(parents=True)
    for f in frames:
        _render(exe, common, f["display"], dst / f"{f['name']}.svg", f.get("args", []))
    if mode == "--save":
        print(f"bench golden: {len(frames)} frames saved -> {dst}")
        return 0
    # Frames added to golden.toml after NAME was saved are new, not different.
    new = [f["name"] for f in frames if not (base / name / f"{f['name']}.svg").exists()]
    differ = [f["name"] for f in frames if f["name"] not in new
              and not filecmp.cmp(base / name / f"{f['name']}.svg", dst / f"{f['name']}.svg", shallow=False)]
    for n in new:
        print(f"  NEW      {n}  (not in {name})")
    for n in differ:
        print(f"  DIFFERS  {n}  ({base / name / n}.svg vs {dst / n}.svg)")
    old = len(frames) - len(new)
    print(f"bench golden: {old - len(differ)} of {old} frames identical to {name}" + (f"; {len(new)} new" if new else ""))
    return 1 if differ else 0


def run(up, out, xplane, args):
    out = Path(out)
    exe = sysmod.build_bench(up, out)
    config = out / "work" / "systems.toml"
    if not config.exists():
        config, _ = sysmod.write_config(up, out)
    common = ["--config", str(config), "--notes", str(out / "bench" / "notes")]
    font = Path(xplane) / "Resources" / "fonts" / "B612Mono-Regular.ttf"   # the face the plugin loads
    if font.exists():
        common += ["--font", str(font)]
    figs = REPO / "fcom" / "figs"
    if figs.is_dir():
        common += ["--refs", str(figs)]
    if args.render and args.render[0] == "golden":
        return golden(exe, common, out, args.render[1:])
    if args.render:
        if args.render[0] != "render" or len(args.render) < 3:
            raise SystemExit("usage: ./fxpc bench render DISPLAY OUT.svg|OUT.png [ARGS]")
        display, dst, rest = args.render[1], Path(args.render[2]), args.render[3:]
        dst.parent.mkdir(parents=True, exist_ok=True)
        svg = dst.with_suffix(".svg")
        _render(exe, common, display, svg, rest)
        if dst.suffix == ".png":
            # librsvg through ImageMagick; text uses the installed B612 Mono (fontconfig)
            subprocess.run(["magick", "-background", "black", str(svg), str(dst)], check=True)
        print(f"bench: {display} -> {dst}")
        return 0
    url = f"http://127.0.0.1:{args.port}/"
    if args.open:
        webbrowser.open(url)
    os.execv(str(exe), [str(exe), "serve", "--port", str(args.port), *common])
