"""./fxpc bench: the native cockpit displays outside X-Plane (bridge/src/bin/display_bench.rs).

    ./fxpc bench [--port 8380] [--open]                 live page at http://127.0.0.1:8380/
    ./fxpc bench render DISPLAY OUT.svg|OUT.png [ARGS]  one frame; ARGS as the page's "copy command":
        --set K=V (manual input), --time S, or --systems [--state S] then, in order,
        --action NAME | --run S | --sim DATAREF=V | --lvar NAME=V

The page draws each display with the plugin's own drawing code (SVG backend) from manual inputs or
from FBW's systems running natively (presets: bridge/bench/bench.toml), overlays the FCOM figures in
fcom/figs/ (local only), and saves click notes to out/bench/notes/ (JSON + the frame as SVG).
Builds only the bench binary (incremental cargo); systems mode reads out/work/systems.toml.
"""
import os
import subprocess
import webbrowser
from pathlib import Path

from . import systems as sysmod

REPO = Path(__file__).resolve().parents[2]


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
    if args.render:
        if args.render[0] != "render" or len(args.render) < 3:
            raise SystemExit("usage: ./fxpc bench render DISPLAY OUT.svg|OUT.png [ARGS]")
        display, dst, rest = args.render[1], Path(args.render[2]), args.render[3:]
        dst.parent.mkdir(parents=True, exist_ok=True)
        svg = dst.with_suffix(".svg")
        r = subprocess.run([str(exe), "render", display, str(svg), *common, *rest], text=True, capture_output=True)
        if r.returncode != 0:
            raise SystemExit(r.stderr.strip() or f"render failed ({r.returncode})")
        if dst.suffix == ".png":
            # librsvg through ImageMagick; text uses the installed B612 Mono (fontconfig)
            subprocess.run(["magick", "-background", "black", str(svg), str(dst)], check=True)
        print(f"bench: {display} -> {dst}")
        return 0
    url = f"http://127.0.0.1:{args.port}/"
    if args.open:
        webbrowser.open(url)
    os.execv(str(exe), [str(exe), "serve", "--port", str(args.port), *common])
