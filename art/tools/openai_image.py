#!/usr/bin/env python3
"""A small client for OpenAI's GPT Image models, for concept art and paint-overs, shaped like nano_banana.py.

Concept images are reference only: they never ship in the game. Provider, terms and use are recorded in
art/CREDITS.md.

The API key is read from the OPENAI_API_KEY environment variable, or from ~/.config/space_crystals/openai_api.env,
holding a line OPENAI_API_KEY=... (or the bare key). It is sent only in the Authorization header, never in a URL, and
is never printed or written anywhere.

  python3 art/tools/openai_image.py gen MODEL OUT_PREFIX (--prompt TEXT | --prompt-file FILE) [--image IN.png ...]
                                    [--aspect 1:1] [--size 1K | 1024x1024] [--quality high]

With --image it edits (POST /v1/images/edits: the first image is the one edited, the others are references);
without, it generates (POST /v1/images/generations). `gen` writes OUT_PREFIX_0.png and OUT_PREFIX.json with the
model, prompt, inputs, token usage and timing, like nano_banana.py, so run_edits.sh can use either. Models
(2026-12): gpt-image-2.6-sunburst ("where editing precision matters most") and gpt-image-2.6-flare ("fast"). For GPT
Image 2 and later, input_fidelity is left out, as the API reference says. Standard library only.
"""
import argparse
import base64
import json
import mimetypes
import os
import sys
import time
import urllib.error
import urllib.request
import uuid

API = 'https://api.openai.com/v1'
KEY_FILE = os.path.expanduser('~/.config/space_crystals/openai_api.env')
SIZES = {('1K', '1:1'): '1024x1024', ('1K', '3:2'): '1536x1024', ('1K', '2:3'): '1024x1536'}


def api_key():
    k = os.environ.get('OPENAI_API_KEY', '').strip()
    if k:
        return k
    try:
        with open(KEY_FILE) as f:
            lines = [ln.strip() for ln in f if ln.strip() and not ln.strip().startswith('#')]
    except FileNotFoundError:
        sys.exit(f'No API key: put OPENAI_API_KEY=... in {KEY_FILE}')
    for ln in lines:
        name, sep, value = ln.partition('=')
        if sep and name.strip() == 'OPENAI_API_KEY' and value.strip():
            return value.strip().strip('"\'')
    if len(lines) == 1 and '=' not in lines[0]:
        return lines[0]
    sys.exit(f'No OPENAI_API_KEY line in {KEY_FILE}')


def multipart(fields, files):
    """A multipart/form-data body: fields is [(name, value)], files is [(name, path)]."""
    b = uuid.uuid4().hex
    out = []
    for name, value in fields:
        out += [f'--{b}\r\nContent-Disposition: form-data; name="{name}"\r\n\r\n'.encode(), str(value).encode(), b'\r\n']
    for name, path in files:
        mime = mimetypes.guess_type(path)[0] or 'application/octet-stream'
        with open(path, 'rb') as f:
            data = f.read()
        out += [f'--{b}\r\nContent-Disposition: form-data; name="{name}"; filename="{os.path.basename(path)}"\r\n'
                f'Content-Type: {mime}\r\n\r\n'.encode(), data, b'\r\n']
    out.append(f'--{b}--\r\n'.encode())
    return b''.join(out), f'multipart/form-data; boundary={b}'


def post(path, body, ctype, timeout=900):
    req = urllib.request.Request(API + path, method='POST', data=body,
                                 headers={'Authorization': 'Bearer ' + api_key(), 'Content-Type': ctype})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        text = e.read().decode('utf-8', 'replace')
        try:
            err = json.loads(text).get('error', {})
            msg = f"{err.get('type')} {err.get('code')}: {err.get('message')}"
        except ValueError:
            msg = text[:300]
        sys.exit(f'HTTP {e.code}: {msg}')


def gen(a):
    prompt = a.prompt if a.prompt is not None else open(a.prompt_file).read()
    size = a.size if 'x' in (a.size or '') else SIZES.get((a.size or '1K', a.aspect or '1:1'), 'auto')
    fields = [('model', a.model), ('prompt', prompt), ('size', size), ('quality', a.quality), ('n', 1),
              ('output_format', 'png')]
    t0 = time.time()
    if a.image:
        name = 'image' if len(a.image) == 1 else 'image[]'
        body, ctype = multipart(fields, [(name, p) for p in a.image])
        r = post('/images/edits', body, ctype)
    else:
        r = post('/images/generations', json.dumps(dict(fields)).encode(), 'application/json')
    seconds = round(time.time() - t0, 1)
    outputs = []
    for i, d in enumerate(r.get('data', [])):
        if d.get('b64_json'):
            path = f'{a.out}_{i}.png'
            with open(path, 'wb') as f:
                f.write(base64.b64decode(d['b64_json']))
            outputs.append(path)
    meta = {'model': a.model, 'model_version': r.get('model'), 'prompt': prompt, 'inputs': a.image or [],
            'size': r.get('size', size), 'quality': r.get('quality', a.quality), 'outputs': outputs,
            'usage': r.get('usage'), 'seconds': seconds, 'text': [], 'finish': ['STOP' if outputs else 'NONE']}
    with open(a.out + '.json', 'w') as f:
        json.dump(meta, f, indent=1)
    print(json.dumps({k: meta[k] for k in ('outputs', 'seconds', 'finish', 'model_version', 'usage')}))
    if not outputs:
        sys.exit('no image returned')


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    g = sub.add_parser('gen')
    g.add_argument('model')
    g.add_argument('out', help='output prefix, e.g. OUT/raptor_b')
    src = g.add_mutually_exclusive_group(required=True)
    src.add_argument('--prompt')
    src.add_argument('--prompt-file')
    g.add_argument('--image', action='append', help='an input image (repeatable; the first is the one edited)')
    g.add_argument('--aspect', help='1:1, 3:2 or 2:3 (with --size 1K)')
    g.add_argument('--size', help='1K, or WIDTHxHEIGHT')
    g.add_argument('--quality', default='high', help='low, medium, high (default), or auto')
    a = ap.parse_args()
    gen(a)


if __name__ == '__main__':
    main()
