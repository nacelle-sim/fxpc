"""Minimal KTX2 reader for FBW's MSFS textures (proof of concept, phase 2).

Reads one mip level of an uncompressed-container KTX2 (supercompression NONE) holding BC1/BC3/BC4/BC5/BC7
blocks and returns RGBA uint8 pixels. Layout per the KTX 2.0 spec: a 12-byte identifier, then
vkFormat (u32 @12), pixelWidth (@20), pixelHeight (@24), levelCount (@40), supercompressionScheme (@44),
and the level index from byte 80 (byteOffset u64, byteLength u64, uncompressedByteLength u64 per level).

FBW's normal maps are BC5_SNORM (docs/50 §6): the endpoints are signed, so they are XOR'ed with 0x80
(an order-preserving signed -> unsigned map) before a standard BC5 decode, giving value + 128.
"""
import struct

import numpy as np
import texture2ddecoder as t2d

KTX2_ID = b"\xabKTX 20\xbb\r\n\x1a\n"

# vkFormat -> (decoder, signed?)
_FORMATS = {
    131: (t2d.decode_bc1, False), 132: (t2d.decode_bc1, False), 133: (t2d.decode_bc1, False), 134: (t2d.decode_bc1, False),
    137: (t2d.decode_bc3, False), 138: (t2d.decode_bc3, False),
    139: (t2d.decode_bc4, False), 140: (t2d.decode_bc4, True),
    141: (t2d.decode_bc5, False), 142: (t2d.decode_bc5, True),
    145: (t2d.decode_bc7, False), 146: (t2d.decode_bc7, False),
}
_FORMAT_NAMES = {131: "BC1", 133: "BC1A", 137: "BC3", 138: "BC3_SRGB", 139: "BC4", 140: "BC4_SNORM",
                 141: "BC5", 142: "BC5_SNORM", 145: "BC7", 146: "BC7_SRGB"}


def info(path):
    with open(path, "rb") as f:
        head = f.read(80)
    if head[:12] != KTX2_ID:
        raise ValueError(f"not a KTX2 file: {path}")
    vk, = struct.unpack_from("<I", head, 12)
    w, h = struct.unpack_from("<II", head, 20)
    levels, sc = struct.unpack_from("<II", head, 40)
    return {"vkFormat": vk, "format": _FORMAT_NAMES.get(vk, str(vk)), "width": w, "height": h,
            "levels": max(levels, 1), "supercompression": sc}


def read_level(path, level=0):
    """Return (rgba uint8 array HxWx4, info dict) for one mip level."""
    meta = info(path)
    if meta["supercompression"] != 0:
        raise ValueError(f"supercompressed KTX2 not supported: {path}")
    if meta["vkFormat"] not in _FORMATS:
        raise ValueError(f"unsupported vkFormat {meta['vkFormat']} in {path}")
    level = min(level, meta["levels"] - 1)
    with open(path, "rb") as f:
        f.seek(80 + 24 * level)
        off, length, _ = struct.unpack("<QQQ", f.read(24))
        f.seek(off)
        data = bytearray(f.read(length))
    w = max(1, meta["width"] >> level)
    h = max(1, meta["height"] >> level)
    decode, signed = _FORMATS[meta["vkFormat"]]
    if signed:
        block = 16 if meta["vkFormat"] == 142 else 8
        b = np.frombuffer(bytes(data), np.uint8).reshape(-1, block).copy()
        cols = [0, 1, 8, 9] if block == 16 else [0, 1]
        b[:, cols] ^= 0x80
        data = b.tobytes()
    # Block formats need dimensions padded to a multiple of 4.
    pw, ph = (w + 3) // 4 * 4, (h + 3) // 4 * 4
    bgra = np.frombuffer(decode(bytes(data), pw, ph), np.uint8).reshape(ph, pw, 4)[:h, :w]
    rgba = bgra[:, :, [2, 1, 0, 3]].copy()
    meta.update({"level": level, "level_width": w, "level_height": h})
    return rgba, meta
