"""Diagnostic variants of the built aircraft for one-session A/B tests in the sim (docs/60 §10.1).

Each variant is a sibling folder of out/FXPC_A380X with everything hard-linked except what differs,
and its own .acf name, so Yosh can load them one after another in the same X-Plane session:

  nomat    no normal or material maps (albedo, LIT and geometry only): isolates the material maps
  nrmkeep  normal maps with the green channel NOT flipped (the pre-run-4 convention)
  display  M1 proving tests "Display tech" and "EFB host" (docs/60 §4): XLua 2.0 (beta, from
           toolchain/xlua-2.0.0-b3) replaces XLua 1.5 and runs the unchanged glue plus
           displays/proving/fxpc_display_test, which draws a Panel Graphics test pattern on the captain
           PFD and a CEF page on the captain EFB (both screens bound in A380_COCKPIT_SCREENS.obj)

Used for the open run-4 questions (see-through engine cowls, mirror-like cockpit reflections).
"""
import os
import re
import shutil
from pathlib import Path

import numpy as np
from PIL import Image

KINDS = {"nomat": "no material maps", "nrmkeep": "normal green not flipped",
         "display": "Panel Graphics + CEF screen test"}

REPO = Path(__file__).resolve().parents[2]
XLUA2 = REPO / "toolchain/xlua-2.0.0-b3/unpacked/xlua2/xlua2"     # Laminar XLua 2.0.0-b3 (MIT/X11)
DISPLAY_TEST = REPO / "displays/proving/fxpc_display_test"
# screen node -> (device id, bus mask, rheostat, auto adjust); the script creates the devices
TEST_DEVICES = {"SCREEN_DU_PFDL": ("fxpc_test_pfd_capt", 0, -1, 1), "SCREEN_EFB": ("fxpc_test_efb_capt", 0, -1, 1)}


def _bind_screens(obj, devices):
    """Replace the ATTR_no_cockpit line before each named screen's TRIS with its device."""
    lines = obj.read_text().splitlines()
    bound = []
    for i, ln in enumerate(lines):
        for node, d in devices.items():
            if ln.startswith(f"# {node} [") and lines[i - 1] == "ATTR_no_cockpit":
                lines[i - 1] = "ATTR_cockpit_device\t" + "\t".join(map(str, d))
                bound.append(node)
    obj.unlink()                                # break the hard link before writing
    obj.write_text("\n".join(lines) + "\n")
    return bound


def _link_tree(src, dst):
    if dst.exists():
        shutil.rmtree(dst)
    for root, dirs, files in os.walk(src):
        rel = Path(root).relative_to(src)
        (dst / rel).mkdir(parents=True, exist_ok=True)
        for f in files:
            os.link(Path(root) / f, dst / rel / f)


def build(out, kind, log=print):
    src = Path(out) / "FXPC_A380X"
    dst = Path(out) / f"FXPC_A380X_{kind.upper()}"
    _link_tree(src, dst)
    objects = dst / "objects"
    if kind == "nomat":
        drop = re.compile(r"^(TEXTURE_MAP normal|TEXTURE_MAP material_gloss|NORMAL_METALNESS|TEXTURE_NORMAL)\b")
        for o in objects.glob("*.obj"):
            text = o.read_text().splitlines(keepends=True)
            new = [ln for ln in text if not drop.match(ln)]
            if len(new) != len(text):
                o.unlink()                      # break the hard link before writing
                o.write_text("".join(new))
    elif kind == "nrmkeep":
        for p in objects.glob("*_NRM.png"):
            a = np.asarray(Image.open(p)).copy()
            a[..., 1] = 255 - a[..., 1]
            p.unlink()
            Image.fromarray(a).save(p, compress_level=1)
    elif kind == "display":
        if not (XLUA2 / "lin_x64/xlua2.xpl").exists():
            raise SystemExit(f"XLua 2.0.0-b3 not found at {XLUA2} (github.com/X-Plane/XLua release xlua_2.0.0-b3)")
        screens = objects / "A380_COCKPIT_SCREENS.obj"
        bound = _bind_screens(screens, TEST_DEVICES)
        if sorted(bound) != sorted(TEST_DEVICES):
            raise SystemExit(f"display variant: bound {bound}, expected {sorted(TEST_DEVICES)}")
        plugins = dst / "plugins"
        old_scripts = plugins / "xlua" / "scripts"
        new_root = plugins / "xlua2"
        shutil.copytree(XLUA2, new_root, dirs_exist_ok=True,
                        ignore=shutil.ignore_patterns("example_scripts", "docs"))
        shutil.copytree(old_scripts, new_root / "scripts", dirs_exist_ok=True)
        shutil.copytree(DISPLAY_TEST, new_root / "scripts" / DISPLAY_TEST.name, dirs_exist_ok=True)
        shutil.rmtree(plugins / "xlua")
        log(f"variant display: XLua 2.0.0-b3 with {sorted(p.name for p in (new_root / 'scripts').iterdir() if p.is_dir())}; "
            f"bound {bound}")
    else:
        raise SystemExit(f"unknown variant {kind}; known: {', '.join(KINDS)}")
    for acf in dst.glob("*.acf"):
        text = re.sub(r"^P acf/_name .*$", f"P acf/_name FXPC A380X [VARIANT {kind}: {KINDS[kind]}]",
                      acf.read_text(errors="replace"), flags=re.M)
        acf.unlink()
        acf.write_text(text)
    log(f"variant {kind}: {dst}")
    return dst
