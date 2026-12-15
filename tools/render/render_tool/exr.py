"""A minimal OpenEXR reader for the render tool's own files: single-part, scanline, uncompressed.

The tool has Blender write its passes as an uncompressed multilayer EXR (`exr_codec = 'NONE'`) and reads them back
here, so that every pass of a render (the colour and the shader AOV) comes from one file, in linear float.
"""
import struct

import numpy as np

MAGIC = 20000630
_TILED, _DEEP, _MULTIPART = 0x200, 0x800, 0x1000
_PIXEL_TYPES = {0: np.dtype('<u4'), 1: np.dtype('<f2'), 2: np.dtype('<f4')}


def _cstr(data, pos):
    end = data.index(b'\0', pos)
    return data[pos:end].decode('ascii'), end + 1


def _header(data, pos, path):
    """One part's header from `pos`: `(channels, data window, the position after it)`."""
    channels, window, compression, kind = None, None, None, 'scanlineimage'
    while data[pos] != 0:
        name, pos = _cstr(data, pos)
        _type, pos = _cstr(data, pos)
        (size,) = struct.unpack_from('<i', data, pos)
        pos += 4
        value = data[pos:pos + size]
        pos += size
        if name == 'channels':
            channels, p = [], 0
            while value[p] != 0:
                cname, p = _cstr(value, p)
                ptype, _linear, xs, ys = struct.unpack_from('<iB3xii', value, p)
                p += 16
                if xs != 1 or ys != 1:
                    raise ValueError(f'{path}: subsampled channel {cname}')
                channels.append((cname, _PIXEL_TYPES[ptype]))
        elif name == 'dataWindow':
            window = struct.unpack('<iiii', value)
        elif name == 'compression':
            compression = value[0]
        elif name == 'type':
            kind = value.rstrip(b'\0').decode('ascii')
    if channels is None or window is None:
        raise ValueError(f'{path}: no channels or data window')
    if compression != 0:
        raise ValueError(f'{path}: compressed EXR (codec {compression}); the tool writes uncompressed ones')
    if kind != 'scanlineimage':
        raise ValueError(f'{path}: {kind} parts are not supported')
    return channels, window, pos + 1


def read_exr(path):
    """The channels of an uncompressed scanline EXR, single- or multipart: `{name: float32 array (height,
    width)}`, rows top first."""
    with open(path, 'rb') as f:
        data = f.read()
    magic, version = struct.unpack_from('<ii', data, 0)
    if magic != MAGIC:
        raise ValueError(f'{path}: not an OpenEXR file')
    if version & (_TILED | _DEEP):
        raise ValueError(f'{path}: tiled or deep EXR is not supported')
    multipart = bool(version & _MULTIPART)
    pos, parts = 8, []
    while True:
        channels, window, pos = _header(data, pos, path)
        parts.append((channels, window))
        if not multipart:
            break
        if data[pos] == 0:
            pos += 1
            break
    out = {}
    tables = []
    for channels, (xmin, ymin, xmax, ymax) in parts:
        height = ymax - ymin + 1
        tables.append(np.frombuffer(data, dtype='<u8', count=height, offset=pos))
        pos += 8 * height
        for name, _ in channels:
            out[name] = np.zeros((height, xmax - xmin + 1), dtype=np.float32)
    for index, ((channels, (xmin, ymin, xmax, _)), offsets) in enumerate(zip(parts, tables)):
        width = xmax - xmin + 1
        for off in offsets:
            p = int(off)
            if multipart:
                (part,) = struct.unpack_from('<i', data, p)
                if part != index:
                    raise ValueError(f'{path}: a chunk of part {part} in part {index}\'s table')
                p += 4
            y, size = struct.unpack_from('<ii', data, p)
            p += 8
            end = p + size
            for name, dtype in channels:
                out[name][y - ymin] = np.frombuffer(data, dtype=dtype, count=width, offset=p)
                p += width * dtype.itemsize
            if p != end:
                raise ValueError(f'{path}: scanline {y} has an unexpected size')
    return out
