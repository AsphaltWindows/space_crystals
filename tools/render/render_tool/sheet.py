"""The sheets and `sprite.json` (`artifacts/director/art/contract.md > The sprites`): packing, PNG files.

Pure Python and numpy. The PNG writer stores 8-bit RGBA exactly as given: the colour sheet is tagged sRGB, the
mask is untagged (its values are linear shares, not colours).
"""
import json
import struct
import zlib

import numpy as np


def pack(cells):
    """A sheet from `cells[row][column]`, every cell the same size (height, width, 4)."""
    return np.concatenate([np.concatenate(row, axis=1) for row in cells], axis=0)


def _chunk(kind, data):
    body = kind + data
    return struct.pack('>I', len(data)) + body + struct.pack('>I', zlib.crc32(body) & 0xffffffff)


def write_png(path, rgba, srgb):
    """Writes uint8 RGBA (height, width, 4) as a PNG."""
    rgba = np.ascontiguousarray(rgba, dtype=np.uint8)
    h, w = rgba.shape[:2]
    raw = b''.join(b'\0' + rgba[y].tobytes() for y in range(h))
    out = b'\x89PNG\r\n\x1a\n' + _chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0))
    if srgb:
        out += _chunk(b'sRGB', b'\0')
    out += _chunk(b'IDAT', zlib.compress(raw, 9)) + _chunk(b'IEND', b'')
    with open(path, 'wb') as f:
        f.write(out)


def read_png(path):
    """Reads a PNG this module wrote: `(rgba uint8 (height, width, 4), chunk kinds)`."""
    with open(path, 'rb') as f:
        data = f.read()
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError(f'{path}: not a PNG')
    pos, idat, kinds, w, h = 8, b'', [], 0, 0
    while pos < len(data):
        (n,) = struct.unpack_from('>I', data, pos)
        kind = data[pos + 4:pos + 8]
        body = data[pos + 8:pos + 8 + n]
        kinds.append(kind.decode('ascii'))
        if kind == b'IHDR':
            w, h, depth, ctype, _, _, interlace = struct.unpack('>IIBBBBB', body)
            if (depth, ctype, interlace) != (8, 6, 0):
                raise ValueError(f'{path}: not 8-bit RGBA')
        elif kind == b'IDAT':
            idat += body
        pos += 12 + n
    raw = np.frombuffer(zlib.decompress(idat), dtype=np.uint8).reshape(h, 1 + 4 * w)
    if (raw[:, 0] != 0).any():
        raise ValueError(f'{path}: filtered scanlines (this reader takes its own files only)')
    return raw[:, 1:].reshape(h, w, 4).copy(), kinds


def write_json(path, data):
    with open(path, 'w') as f:
        json.dump(data, f, indent=1)
        f.write('\n')


def rounded(v, places=3):
    """`v` (nested lists of floats) rounded, for a stable `sprite.json`."""
    if isinstance(v, (list, tuple)):
        return [rounded(x, places) for x in v]
    r = round(float(v), places)
    return 0.0 if r == 0 else r
