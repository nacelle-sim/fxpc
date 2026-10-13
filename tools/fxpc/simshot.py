"""`./fxpc shot`: Claude's own sim check (nacelle-sim, 2026-10-11: "run it yourself").

Installs a hard-linked copy of an output aircraft as `Aircraft/<name>_SIMSHOT` (never nacelle-sim's folders),
adds the `fxpc_shot` plugin (tools/fxpc/shot/fxpc_shot.c, inert unless FXPC_SHOT is set), starts
X-Plane windowed with `--load_acf`, lets the script move the camera, set datarefs and take
screenshots, and collects them as `out/simshots/<stamp>/<n>_<label>.png` with the FXPC lines of
Log.txt. X-Plane's command-line flags: strings of the 12.4.4-b4 binary [measured].
"""
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

SRC = Path(__file__).resolve().parent / "shot" / "fxpc_shot.c"


def build_plugin(out, sdk):
    dst = Path(out) / "work/shot/fxpc_shot.xpl"
    dst.parent.mkdir(parents=True, exist_ok=True)
    if not dst.exists() or dst.stat().st_mtime < SRC.stat().st_mtime:
        defs = [f"-DXPLM{v}" for v in (200, 210, 300, 301, 400, 410)]
        subprocess.run(["gcc", "-O2", "-Wall", "-shared", "-fPIC", "-fvisibility=hidden", "-DLIN=1", *defs,
                        f"-I{Path(sdk) / 'CHeaders/XPLM'}", "-o", str(dst), str(SRC), "-lm"], check=True)
    return dst


def install(out, xplane, folder, plugin):
    src = Path(out) / folder
    dst = Path(xplane) / "Aircraft" / f"{folder}_SIMSHOT"
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst, copy_function=os.link)
    p = dst / "plugins/fxpc_shot/lin_x64"
    p.mkdir(parents=True, exist_ok=True)
    shutil.copy2(plugin, p / "fxpc_shot.xpl")
    return dst


def flight_json(acf_rel, path, airport="UT43", runway="14", hours=13.0):
    """A new flight in X-Plane's flight-initialization JSON (developer.x-plane.com/article/
    flight-initialization-api/ [sourced]); passed with the undocumented --new_flight_json flag. Default:
    UT43, a single grass strip in rural Utah, so little scenery loads (nacelle-sim, 2026-10-11)."""
    import json
    Path(path).write_text(json.dumps({
        "runway_start": {"airport_id": airport, "runway": runway},
        "aircraft": {"path": str(acf_rel)},
        "engine_status": {"all_engines": {"running": False}},
        "local_time": {"day_of_year": 160, "time_in_24_hours": hours},
        "weather": {"definition": "vfr_few_clouds", "vertical_speed_in_thermal_in_feet_per_minute": 0,
                    "wave_height_in_meters": 0, "wave_direction_in_degrees": 0, "terrain_state": "dry",
                    "variation_across_region_percentage": 0, "evolution_over_time_enum": "static"}}, indent=1))
    return Path(path)


def _desktop(path):
    """KDE Wayland screen grab, taken only when a launch times out (it shows nacelle-sim's whole desktop)."""
    subprocess.run(["spectacle", "-b", "-n", "-f", "-o", str(path)], timeout=30,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def run(out, xplane, sdk, folder, script, timeout=420, window="1600x1000"):
    xplane = Path(xplane)
    acf_dir = install(out, xplane, folder, build_plugin(out, sdk))
    acf = next(acf_dir.glob("*.acf"))
    stamp = time.strftime("%Y%m%d-%H%M%S")
    dest = Path(out) / "simshots" / stamp
    dest.mkdir(parents=True, exist_ok=True)
    flight = flight_json(acf.relative_to(xplane), dest / "flight.json")
    shots = xplane / "Output/screenshots"
    shots.mkdir(parents=True, exist_ok=True)
    before = {p.name for p in shots.glob("*.png")}
    env = dict(os.environ, FXPC_SHOT=str(Path(script).resolve()))
    cmd = [str(xplane / "X-Plane-x86_64"), f"--load_acf={acf.relative_to(xplane)}", "--no_sound",
           f"--window={window}", "--no_modal_alerts", "--no_crash_reporter", f"--new_flight_json={flight}"]
    print("shot:", " ".join(cmd))
    t0 = time.time()
    proc = subprocess.Popen(cmd, cwd=xplane, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        while proc.poll() is None:
            if time.time() - t0 > timeout:
                raise subprocess.TimeoutExpired(cmd, timeout)
            time.sleep(5)
    except subprocess.TimeoutExpired:
        _desktop(dest / "desktop_at_timeout.png")      # what a stuck launch waits for (a menu, a dialog)
        proc.terminate()
        try:
            proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            proc.kill()
        print(f"shot: X-Plane still running after {timeout} s; stopped")
    log = (xplane / "Log.txt").read_text(errors="replace")
    shutil.copy2(xplane / "Log.txt", dest / "Log.txt")
    labels = re.findall(r"FXPC shot: SHOT (\S+)", log)
    new = sorted((p for p in shots.glob("*.png") if p.name not in before), key=lambda p: p.stat().st_mtime)
    for i, p in enumerate(new):
        label = labels[i] if i < len(labels) else f"extra{i}"
        shutil.move(str(p), dest / f"{i:02d}_{label}.png")
    keep = [ln for ln in log.splitlines()
            if re.search(r"FXPC|fxpc|E/|W/OBJ|W/TEX|E/TEX|I/ACF|Lua|LUA", ln)
            and not re.search(r"LiveTraffic|IVAO|CSL|NIMBUS|opensam", ln)]
    (dest / "fxpc_lines.txt").write_text("\n".join(keep) + "\n")
    shutil.rmtree(acf_dir, ignore_errors=True)        # keep nacelle-sim's aircraft list clean
    print(f"shot: {len(new)} screenshots, {len(labels)} labels -> {dest} ({time.time() - t0:.0f} s)")
    return dest
