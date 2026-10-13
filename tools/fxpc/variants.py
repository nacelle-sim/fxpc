"""Diagnostic variants of the built aircraft for one-session A/B tests in the sim (docs/60 §10.1).

Each variant is a sibling folder of out/FXPC_A380X with everything hard-linked except what differs,
and its own .acf name, so nacelle-sim can load them one after another in the same X-Plane session:

  nomat    no normal or material maps (albedo, LIT and geometry only): isolates the material maps
  dds      M1 proving test "Texture tools" (docs/60 §4): the fuselage albedos FUSE1 and FUSE2 (BC3 in
           FBW's KTX2, no FXPC processing) rewrapped losslessly into DXT5 DDS: FUSE1 in KTX2 row order,
           FUSE2 flipped vertically block by block. Whichever section looks right settles X-Plane's
           DDS orientation; both loading settles BC3/DXT5 support without re-encoding.
  display  M1 proving tests "Display tech" and "EFB host" (docs/60 §4): XLua 2.0 (beta, from
           toolchain/xlua-2.0.0-b3) replaces XLua 1.5 and runs the unchanged glue plus
           displays/proving/fxpc_display_test, which draws a Panel Graphics test pattern on the captain
           PFD and a CEF page on the captain EFB (both screens bound in A380_COCKPIT_SCREENS.obj)

The run-4 question (see-through cowls, mirror-like reflections) was settled by run 5's A/B: the
normal-map green flip was wrong, so the nrmkeep variant became the main build and was retired.
"""
import os
import re
import shutil
from pathlib import Path

import numpy as np

KINDS = {"nomat": "no material maps",
         "display": "Panel Graphics + CEF screen test", "dds": "DDS rewrap test (FUSE1 as is, FUSE2 flipped)"}

REPO = Path(__file__).resolve().parents[2]
XLUA2 = REPO / "toolchain/xlua-2.0.0-b3/unpacked/xlua2/xlua2"     # Laminar XLua 2.0.0-b3 (MIT/X11)
DISPLAY_TEST = REPO / "displays/proving/fxpc_display_test"
# screen node -> (device id, bus mask, rheostat, auto adjust); the script creates the devices. Bus 0 =
# no bus, so the device always counts as powered ("1.0 if the author assigned the device to no bus at
# all", XLua 2.0.0-b3 include/XPLMDisplay.lua:267); FBW's electrical model, not X-Plane's, will power the
# real screens. Rheostat: zero-based instrument brightness index [sourced: OBJ8 spec]; run 5 used -1.
TEST_DEVICES = {"SCREEN_DU_PFDL": ("fxpc_test_pfd_capt", 0, 0, 1), "SCREEN_EFB": ("fxpc_test_efb_capt", 0, 0, 1)}


def _bc3_flip(blocks, w, h):
    """Flip BC3 (DXT5) data vertically without re-encoding: block rows reversed, and inside each
    block the alpha (3-bit, 12 bits per row) and colour (2-bit, one byte per row) index rows
    reversed. Rows past the image height in a short mip stay where they are."""
    bw, bh = max(1, (w + 3) // 4), max(1, (h + 3) // 4)
    b = np.frombuffer(blocks, np.uint8).reshape(bh, bw, 16)[::-1].copy()
    rows = min(4, h)
    perm = list(range(rows))[::-1] + list(range(rows, 4))
    a = b[..., 2:8].astype(np.uint64)
    bits = sum(a[..., i] << np.uint64(8 * i) for i in range(6))
    arow = [(bits >> np.uint64(12 * r)) & np.uint64(0xFFF) for r in range(4)]
    nb = sum(arow[perm[r]] << np.uint64(12 * r) for r in range(4))
    for i in range(6):
        b[..., 2 + i] = ((nb >> np.uint64(8 * i)) & np.uint64(0xFF)).astype(np.uint8)
    b[..., 12:16] = b[..., [12 + perm[r] for r in range(4)]]
    return b.tobytes()


def _write_dds_dxt5(ktx, dst, flip):
    """KTX2 holding BC3 -> DDS DXT5 with all mips (Microsoft DDS_HEADER layout, FourCC DXT5)."""
    import struct
    from . import ktx2
    meta = ktx2.info(ktx)
    if meta["format"] not in ("BC3", "BC3_SRGB") or meta["supercompression"]:
        raise SystemExit(f"dds variant: {ktx} is {meta['format']}, expected plain BC3")
    w, h, n = meta["width"], meta["height"], meta["levels"]
    levels = []
    with open(ktx, "rb") as f:
        for lv in range(n):
            f.seek(80 + 24 * lv)
            off, length, _ = struct.unpack("<QQQ", f.read(24))
            f.seek(off)
            data = f.read(length)
            lw, lh = max(1, w >> lv), max(1, h >> lv)
            levels.append(_bc3_flip(data, lw, lh) if flip else data)
    flags = 0x1 | 0x2 | 0x4 | 0x1000 | 0x20000 | 0x80000          # CAPS HEIGHT WIDTH PIXELFORMAT MIPMAPCOUNT LINEARSIZE
    pf = struct.pack("<II4sIIIII", 32, 0x4, b"DXT5", 0, 0, 0, 0, 0)  # DDPF_FOURCC
    caps = 0x1000 | 0x400000 | 0x8                                  # TEXTURE MIPMAP COMPLEX
    head = struct.pack("<IIIIIII", 124, flags, h, w, len(levels[0]), 0, n) + b"\0" * 44 + pf \
        + struct.pack("<IIIII", caps, 0, 0, 0, 0)
    dst.write_bytes(b"DDS " + head + b"".join(levels))
    return meta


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
        drop = re.compile(r"^(TEXTURE_MAP normal|TEXTURE_MAP material_gloss|NORMAL_METALNESS|TEXTURE_NORMAL|GLOBAL_specular)\b")
        for o in objects.glob("*.obj"):
            text = o.read_text().splitlines(keepends=True)
            new = [ln for ln in text if not drop.match(ln)]
            if len(new) != len(text):
                o.unlink()                      # break the hard link before writing
                o.write_text("".join(new))
    elif kind == "dds":
        import glob
        from .upstream import Upstream
        up = Upstream(os.environ.get("FBW_UPSTREAM") or REPO / "fbw-aircraft")
        for name, flip in (("A380X_FUSE1", False), ("A380X_FUSE2", True)):
            ktx = up.resolve(f"common/texture/{name}_ALBD.PNG.KTX2")
            if ktx is None:
                raise SystemExit(f"dds variant: {name}_ALBD.PNG.KTX2 not found")
            meta = _write_dds_dxt5(ktx, objects / f"{name}_ALB.dds", flip)
            obj = objects / f"A380_FUSELAGE_{name}.obj"
            text = obj.read_text().replace(f"TEXTURE\t{name}_ALB.png", f"TEXTURE\t{name}_ALB.dds")
            obj.unlink()
            obj.write_text(text)
            log(f"variant dds: {name}_ALB.dds ({meta['format']} {meta['width']}x{meta['height']}, "
                f"{meta['levels']} mips, {'flipped' if flip else 'KTX2 order'})")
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
