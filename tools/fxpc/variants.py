"""Diagnostic variants of the built aircraft for one-session A/B tests in the sim (docs/60 §10.1).

Each variant is a sibling folder of out/FXPC_A380X with everything hard-linked except what differs,
and its own .acf name, so Yosh can load them one after another in the same X-Plane session:

  nomat    no normal or material maps (albedo, LIT and geometry only): isolates the material maps
  nrmkeep  normal maps with the green channel NOT flipped (the pre-run-4 convention)

Used for the open run-4 questions (see-through engine cowls, mirror-like cockpit reflections).
"""
import os
import re
import shutil
from pathlib import Path

import numpy as np
from PIL import Image

KINDS = {"nomat": "no material maps", "nrmkeep": "normal green not flipped"}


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
    else:
        raise SystemExit(f"unknown variant {kind}; known: {', '.join(KINDS)}")
    for acf in dst.glob("*.acf"):
        text = re.sub(r"^P acf/_name .*$", f"P acf/_name FXPC A380X [VARIANT {kind}: {KINDS[kind]}]",
                      acf.read_text(errors="replace"), flags=re.M)
        acf.unlink()
        acf.write_text(text)
    log(f"variant {kind}: {dst}")
    return dst
