"""MSFS KTX2 textures -> X-Plane 12 PNG texture sets (docs/60 stage 4e).

Channel mapping:
  ALBD (BC3/BC7, sRGB)          -> <name>_ALB.png   RGB, or RGBA when the material uses alpha
  NORM (BC5_SNORM, DirectX per  -> <name>_NRM.png   R,G = tangent-space X,Y (128 = 0); B = 0
        ASOBO_normal_map_convention [measured, fuselage glTF])
  EMIS (emissiveTexture)        -> <name>[_rrggbb]_LIT.png  RGB x emissiveFactor (clamped to 1)
  COMP (glTF metallicRoughness: -> <name>[_mXXrYY]_MAT.png   R = metalness (COMP.B x metallicFactor),
                                   G = gloss (255 - COMP.G x roughnessFactor), B = 0
        G = roughness, B = metalness [sourced: glTF 2.0 spec]; R = AO per FBW's sidecar flag
        FL_BITMAP_METAL_ROUGH_AO_DATA [measured])

The X-Plane side of MAT (R metalness, G gloss, B unused) and NRM (B = 0) is [inferred] from Laminar's
A330 textures (MAT: R low on paint, higher on engine metal; G high; B = 0). Normal maps keep FBW's
green channel: sim run 5 compared both in one session and the unflipped maps looked right [nacelle-sim,
observed]; `normal_green` in the overlay still chooses.
"""
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, PngImagePlugin

from . import ktx2


@dataclass(frozen=True)
class TexRef:
    """One output texture: a source KTX2 plus how it is transformed."""
    src: Path
    kind: str                 # "ALB" | "NRM" | "MAT" | "LIT"
    alpha: bool = False       # ALB only: keep the alpha channel
    alpha_scale: float = 1.0  # ALB only: decal base-colour blend factor baked into alpha
    factor: tuple = (1.0, 1.0, 1.0)   # LIT only: glTF emissiveFactor (linear) baked in
    tint: tuple = (1.0, 1.0, 1.0, 1.0)  # ALB only: glTF baseColorFactor (linear RGBA) baked in
    metal_rough: tuple = (1.0, 1.0)     # MAT only: glTF metallicFactor, roughnessFactor baked in

    @property
    def out_name(self):
        base = self.src.name.split(".")[0]
        for suffix in ("_ALBD", "_NORM", "_COMP", "_EMIS"):
            if base.endswith(suffix):
                base = base[: -len(suffix)]
        tag = ""
        if self.kind == "ALB" and self.alpha:
            tag = "_A" if self.alpha_scale >= 0.999 else f"_A{round(self.alpha_scale * 100):02d}"
        if self.kind == "ALB" and tuple(self.tint) != (1.0, 1.0, 1.0, 1.0):
            tag += "_" + "".join(f"{min(255, round(c * 255)):02x}" for c in self.tint)
        if self.kind == "LIT" and tuple(self.factor) != (1.0, 1.0, 1.0):
            tag = "_" + "".join(f"{min(255, round(c * 255)):02x}" for c in self.factor)
        if self.kind == "MAT" and tuple(self.metal_rough) != (1.0, 1.0):
            tag = f"_m{round(self.metal_rough[0] * 100):02d}r{round(self.metal_rough[1] * 100):02d}"
        return f"{base}{tag}_{self.kind}.png"


def _srgb_from_linear(c):
    c = np.clip(np.asarray(c, dtype=np.float64), 0.0, 1.0)
    return np.where(c <= 0.0031308, 12.92 * c, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def _linear_from_srgb(c):
    return np.where(c <= 0.04045, c / 12.92, np.power((c + 0.055) / 1.055, 2.4))


def _settings_of(path):
    try:
        with Image.open(path) as im:
            return im.text.get("fxpc")
    except (OSError, ValueError):
        return None


def convert(ref, out_dir, *, max_size=4096, normal_green="keep", force=False):
    """Write one texture; returns the output path.

    Skips work when the output is newer than its source and was written with the same settings
    (max_size, normal_green: kept in the PNG's "fxpc" text chunk, since they are not in the file name).
    A texture whose pixels all lie within 2 of each other per channel is written as 8 x 8: it carries
    no detail, and X-Plane's texture budget is the limit (sim run 5, docs/60 §10.1).
    """
    out = Path(out_dir) / ref.out_name
    settings = f"max_size={max_size} normal_green={normal_green if ref.kind == 'NRM' else '-'}"
    if (out.exists() and not force and out.stat().st_mtime >= Path(ref.src).stat().st_mtime
            and _settings_of(out) == settings):
        return out
    meta = ktx2.info(ref.src)
    level = 0
    while (meta["width"] >> level) > max_size and level + 1 < meta["levels"]:
        level += 1
    rgba, _ = ktx2.read_level(ref.src, level)
    if ref.kind == "ALB":
        if tuple(ref.tint[:3]) != (1.0, 1.0, 1.0):
            rgba = rgba.copy()
            lin = _linear_from_srgb(rgba[..., :3].astype(np.float64) / 255.0) * np.clip(ref.tint[:3], 0, 1)
            rgba[..., :3] = (_srgb_from_linear(lin) * 255).round().astype(np.uint8)
        if ref.alpha:
            a = ref.alpha_scale * ref.tint[3]
            if a < 0.999:
                rgba = rgba.copy()
                rgba[..., 3] = (rgba[..., 3].astype(np.float32) * a).round().astype(np.uint8)
            img = Image.fromarray(rgba, "RGBA")
        else:
            img = Image.fromarray(rgba[..., :3], "RGB")
    elif ref.kind == "NRM":
        # X-Plane rebuilds z = sqrt(1 - x^2 - y^2); FBW maps have 0-11% of pixels with x^2 + y^2 > 1
        # [measured], which MSFS clamps. Scale those back inside the unit circle.
        xy = rgba[..., :2].astype(np.float32) / 127.5 - 1.0
        r2 = (xy ** 2).sum(axis=-1, keepdims=True)
        xy = np.where(r2 > 0.998, xy * (np.sqrt(0.998 / np.maximum(r2, 1e-9))), xy)
        enc = np.clip(np.round((xy + 1.0) * 127.5), 0, 255).astype(np.uint8)
        rgb = np.zeros(rgba.shape[:2] + (3,), np.uint8)
        rgb[..., 0] = enc[..., 0]
        rgb[..., 1] = 255 - enc[..., 1] if normal_green == "flip" else enc[..., 1]
        img = Image.fromarray(rgb, "RGB")
    elif ref.kind == "LIT":
        # emissive (sRGB) x emissiveFactor (linear), clamped; X-Plane scales it with ATTR_light_level
        lin = _linear_from_srgb(rgba[..., :3].astype(np.float64) / 255.0) * np.clip(ref.factor, 0, 1)
        img = Image.fromarray((_srgb_from_linear(lin) * 255).round().astype(np.uint8), "RGB")
    elif ref.kind == "MAT":
        # glTF: metalness = metallicFactor x B, roughness = roughnessFactor x G [sourced: glTF 2.0,
        # material.pbrMetallicRoughness]. FBW's display and windshield glass set metallicFactor 0 over a
        # texture with metal in B; copying B unscaled made that glass metallic (sim run 6: chrome screens).
        mf, rf = (min(1.0, max(0.0, float(x))) for x in ref.metal_rough)
        rgb = np.zeros(rgba.shape[:2] + (3,), np.uint8)
        rgb[..., 0] = np.round(rgba[..., 2].astype(np.float32) * mf).astype(np.uint8)
        rgb[..., 1] = 255 - np.round(rgba[..., 1].astype(np.float32) * rf).astype(np.uint8)
        img = Image.fromarray(rgb, "RGB")
    else:
        raise ValueError(ref.kind)
    a = np.asarray(img)
    if a.size and int((a.reshape(-1, a.shape[-1]).max(0).astype(int) - a.reshape(-1, a.shape[-1]).min(0)).max()) <= 2:
        img = img.resize((8, 8), Image.BOX)
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(".tmp.png")
    info = PngImagePlugin.PngInfo()
    info.add_text("fxpc", settings)
    img.save(tmp, compress_level=1, pnginfo=info)
    tmp.replace(out)
    return out


def flat_palette(colors, out_path, cell=8, alpha=False):
    """Untextured materials: one cell per colour in a small atlas. Returns UV centres per colour.

    `colors` are linear RGBA baseColorFactors (glTF); the atlas stores sRGB.
    """
    n = max(1, len(colors))
    cols = int(np.ceil(np.sqrt(n)))
    rows = int(np.ceil(n / cols))
    # X-Plane warns on non-power-of-two textures ("may not render correctly") [measured: Log.txt,
    # 2026-10-08 run], so the atlas is padded up to powers of two.
    size_w = 1 << max(0, (cols * cell - 1).bit_length())
    size_h = 1 << max(0, (rows * cell - 1).bit_length())
    img = np.zeros((size_h, size_w, 4 if alpha else 3), np.uint8)
    uvs = []
    for k, c in enumerate(colors):
        r, q = divmod(k, cols)
        srgb = (_srgb_from_linear(c[:3]) * 255).round().astype(np.uint8)
        px = np.append(srgb, round(float(np.clip(c[3], 0, 1)) * 255)) if alpha else srgb
        img[r * cell:(r + 1) * cell, q * cell:(q + 1) * cell] = px
        # X-Plane UVs: s left->right, t bottom->top (OBJ8 spec)
        uvs.append(((q + 0.5) * cell / size_w, 1.0 - (r + 0.5) * cell / size_h))
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(img, "RGBA" if alpha else "RGB").save(out_path)
    return uvs
