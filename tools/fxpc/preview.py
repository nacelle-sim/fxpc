"""Static validation (docs/60 stage 6): render our own OBJ8 output to a PNG.

Reads the .obj files back from disk (not the converter's memory), so it checks what X-Plane would
load: winding (back faces culled unless ATTR_no_cull), UV orientation (t bottom->top), texture paths,
axes. Orthographic, z-buffered point splatting: each triangle is sampled densely enough to cover its
screen area. Alpha below 0.5 is discarded (no blending).
"""
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont


def load_obj8(path, tex_max=1024):
    lines = Path(path).read_text().splitlines()
    verts, idx, tris, tex = [], [], [], None
    cull = True
    for ln in lines:
        s = ln.strip()
        if not s or s[0] == "#":
            continue
        tok = s.split()
        k = tok[0]
        if k == "VT":
            verts.append(tok[1:9])
        elif k == "IDX10" or k == "IDX":
            idx.extend(tok[1:])
        elif k == "TEXTURE":
            tex = tok[1]
        elif k == "ATTR_no_cull":
            cull = False
        elif k == "ATTR_cull":
            cull = True
        elif k == "TRIS":
            tris.append((int(tok[1]), int(tok[2]), cull))
    v = np.array(verts, dtype=np.float32).reshape(-1, 8)
    ix = np.array(idx, dtype=np.int64)
    img = None
    if tex:
        tp = Path(path).parent / tex
        im = Image.open(tp).convert("RGBA")
        if max(im.size) > tex_max:
            im = im.resize((tex_max, tex_max * im.size[1] // im.size[0]), Image.BILINEAR)
        img = np.asarray(im)
    faces, two_sided = [], []
    for start, count, c in tris:
        f = ix[start:start + count].reshape(-1, 3)
        faces.append(f)
        two_sided.append(np.full(len(f), not c))
    faces = np.concatenate(faces) if faces else np.zeros((0, 3), np.int64)
    two_sided = np.concatenate(two_sided) if two_sided else np.zeros(0, bool)
    return v, faces, two_sided, img


def view_matrix(cam):
    """Rotation from X-Plane object space (+X right, +Y up, -Z forward) to view space (x right,
    y up, looking along -z). `cam` is the direction from the aircraft to the camera."""
    z = np.asarray(cam, dtype=np.float64)
    z /= np.linalg.norm(z)
    x = np.cross([0.0, 1.0, 0.0], z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return np.stack([x, y, z])


def render(obj_paths, out_png, *, cam=(-1.0, 0.45, -1.0), width=2400, height=1350, title=None,
           seed=7, light=(-0.4, 0.8, 0.45), eye=None, look=(0.0, -0.25, -1.0), hfov=95.0):
    """Orthographic overview from direction `cam`, or (with `eye`) a perspective view from that
    point looking along `look` with horizontal field of view `hfov` degrees."""
    rng = np.random.default_rng(seed)
    meshes = [load_obj8(p) for p in obj_paths]
    if eye is None:
        R = view_matrix(cam)
        allp = np.concatenate([m[0][:, :3] for m in meshes if len(m[0])]) @ R.T
        lo, hi = allp.min(0), allp.max(0)
        margin = 0.06
        scale = min(width * (1 - 2 * margin) / (hi[0] - lo[0]), height * (1 - 2 * margin) / (hi[1] - lo[1]))
        cx, cy = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2
        E = np.zeros(3)
    else:
        R = view_matrix(-np.asarray(look, dtype=np.float64))
        E = np.asarray(eye, dtype=np.float64)
        focal = (width / 2) / math.tan(math.radians(hfov) / 2)
    L = np.array(light, dtype=np.float64)
    L /= np.linalg.norm(L)

    zbuf = np.full(height * width, -np.inf, np.float32)
    canvas = np.empty((height * width, 3), np.float32)
    canvas[:] = (230, 233, 238)
    covered = 0
    for v, faces, two_sided, img in meshes:
        if not len(faces):
            continue
        P = (v[:, :3] - E) @ R.T
        N = v[:, 3:6] @ R.T
        if eye is None:
            sx = (P[:, 0] - cx) * scale + width / 2
            sy = height / 2 - (P[:, 1] - cy) * scale
        else:
            depth = np.maximum(-P[:, 2], 1e-3)
            sx = P[:, 0] / depth * focal + width / 2
            sy = height / 2 - P[:, 1] / depth * focal
            front = -P[:, 2] > 0.05
            ok_f = front[faces].all(axis=1)
            faces, two_sided = faces[ok_f], two_sided[ok_f]
            if not len(faces):
                continue
        a, b, c = faces[:, 0], faces[:, 1], faces[:, 2]
        # Signed area in a y-up frame: OBJ8 front faces are clockwise as seen -> negative.
        area = ((sx[b] - sx[a]) * (-(sy[c] - sy[a])) - (-(sy[b] - sy[a])) * (sx[c] - sx[a])) / 2
        keep = (area < 0) | two_sided
        faces, area = faces[keep], np.abs(area[keep])
        n = np.clip(np.ceil(area * 5.0), 3, 200000).astype(np.int64)
        # Process in chunks of about 4M samples to bound memory.
        ends = np.searchsorted(np.cumsum(n), np.arange(4_000_000, n.sum() + 4_000_000, 4_000_000))
        start = 0
        for end in np.unique(np.minimum(ends + 1, len(faces))):
            if end <= start:
                continue
            fsel, nsel = faces[start:end], n[start:end]
            start = end
            tri = np.repeat(np.arange(len(fsel)), nsel)
            r1 = np.sqrt(rng.random(len(tri), dtype=np.float32))
            r2 = rng.random(len(tri), dtype=np.float32)
            w0, w1, w2 = 1 - r1, r1 * (1 - r2), r1 * r2
            ia, ib, ic = fsel[tri, 0], fsel[tri, 1], fsel[tri, 2]
            px = (w0 * sx[ia] + w1 * sx[ib] + w2 * sx[ic]).astype(np.int64)
            py = (w0 * sy[ia] + w1 * sy[ib] + w2 * sy[ic]).astype(np.int64)
            ok = (px >= 0) & (px < width) & (py >= 0) & (py < height)
            if img is not None:
                h, w = img.shape[:2]
                s_ = w0 * v[ia, 6] + w1 * v[ib, 6] + w2 * v[ic, 6]
                t_ = w0 * v[ia, 7] + w1 * v[ib, 7] + w2 * v[ic, 7]
                tx = np.clip((np.mod(s_, 1.0) * (w - 1)).astype(np.int64), 0, w - 1)
                ty = np.clip(((1 - np.mod(t_, 1.0)) * (h - 1)).astype(np.int64), 0, h - 1)
                rgba = img[ty, tx].astype(np.float32)
                ok &= rgba[:, 3] >= 128
            else:
                rgba = np.full((len(tri), 4), 200, np.float32)
            sel = np.nonzero(ok)[0]
            ia, ib, ic, wa, wb, wc = ia[sel], ib[sel], ic[sel], w0[sel], w1[sel], w2[sel]
            z = wa * P[ia, 2] + wb * P[ib, 2] + wc * P[ic, 2]
            nn = wa[:, None] * N[ia] + wb[:, None] * N[ib] + wc[:, None] * N[ic]
            nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-6)
            col = rgba[sel, :3] * (0.38 + 0.62 * np.abs(nn @ L))[:, None]
            pix = py[sel] * width + px[sel]
            order = np.lexsort((-z, pix))          # per pixel, nearest (largest view z) first
            pix, z, col = pix[order], z[order], col[order]
            first = np.r_[True, pix[1:] != pix[:-1]] if len(pix) else np.zeros(0, bool)
            pix, z, col = pix[first], z[first], col[first]
            win = z > zbuf[pix]
            zbuf[pix[win]] = z[win]
            canvas[pix[win]] = col[win]
    covered = int(np.isfinite(zbuf).sum())
    out = Image.fromarray(np.clip(canvas, 0, 255).astype(np.uint8).reshape(height, width, 3))
    if title:
        draw = ImageDraw.Draw(out)
        try:
            font = ImageFont.load_default(size=max(18, height // 40))
        except TypeError:
            font = ImageFont.load_default()
        draw.text((24, height - height // 22 - 24), title, fill=(40, 44, 52), font=font)
    Path(out_png).parent.mkdir(parents=True, exist_ok=True)
    out.save(out_png)
    return {"pixels": covered}
