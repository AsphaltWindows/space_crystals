#!/usr/bin/env python3
"""A small client for Google's Gemini image models ("Nano Banana"), for concept art and paint-overs.

Concept images are reference only: they never ship in the game. Provider, terms and use are recorded in
art/CREDITS.md.

The API key is read from the GEMINI_API_KEY environment variable, or from the first of these files that exists:
~/.config/space_crystals/google_image_api.env or ~/.config/space_crystals/image_api.env, holding either the bare key
or a line GEMINI_API_KEY=... It is sent only in the x-goog-api-key header, never in a URL, and is never printed or
written anywhere.

  python3 art/tools/nano_banana.py models
  python3 art/tools/nano_banana.py gen MODEL OUT_PREFIX (--prompt TEXT | --prompt-file FILE) [--image IN.png ...]
                                   [--aspect 1:1] [--size 1K]

`gen` writes OUT_PREFIX_<n>.<ext> for each image returned and OUT_PREFIX.json with the model, prompt, inputs, any
text reply, token usage and timing. Standard library only.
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

API = 'https://generativelanguage.googleapis.com/v1beta'
KEY_FILES = [os.path.expanduser(p) for p in ('~/.config/space_crystals/google_image_api.env',
                                              '~/.config/space_crystals/image_api.env')]


def api_key():
    k = os.environ.get('GEMINI_API_KEY', '').strip()
    if k:
        return k
    for path in KEY_FILES:
        try:
            with open(path) as f:
                lines = [ln.strip() for ln in f if ln.strip() and not ln.strip().startswith('#')]
        except FileNotFoundError:
            continue
        for ln in lines:
            name, sep, value = ln.partition('=')
            if sep and name.strip() in ('GEMINI_API_KEY', 'GOOGLE_API_KEY') and value.strip():
                return value.strip().strip('"\'')
        if len(lines) == 1 and '=' not in lines[0]:
            return lines[0]  # the bare key
    sys.exit(f'No API key: put the key in {KEY_FILES[0]}')


def call(method, path, body=None, timeout=300):
    req = urllib.request.Request(
        API + path, method=method,
        headers={'x-goog-api-key': api_key(), 'Content-Type': 'application/json'},
        data=None if body is None else json.dumps(body).encode())
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        detail = e.read().decode(errors='replace')
        try:
            detail = json.loads(detail)['error']['message']
        except (ValueError, KeyError, TypeError):
            pass
        sys.exit(f'HTTP {e.code}: {detail[:2000]}')


def models(_args):
    token, total = '', 0
    while True:
        r = call('GET', '/models?pageSize=1000' + (f'&pageToken={token}' if token else ''))
        for m in r.get('models', []):
            total += 1
            name = m['name'].split('/', 1)[-1]
            if 'image' in name or 'imagen' in name:
                print(f"{name} | {m.get('displayName', '')} | {','.join(m.get('supportedGenerationMethods', []))}")
        token = r.get('nextPageToken')
        if not token:
            break
    print(f'({total} models in all)')


def gen(a):
    if a.prompt_file:
        with open(a.prompt_file) as f:
            prompt = f.read()
    else:
        prompt = a.prompt
    parts = [{'text': prompt}]
    for p in a.image or []:
        with open(p, 'rb') as f:
            data = base64.b64encode(f.read()).decode()
        parts.append({'inlineData': {'mimeType': mimetypes.guess_type(p)[0] or 'image/png', 'data': data}})
    image_config = {}
    if a.aspect:
        image_config['aspectRatio'] = a.aspect
    if a.size:
        image_config['imageSize'] = a.size
    config = {'responseModalities': ['TEXT', 'IMAGE']}
    if image_config:
        config['imageConfig'] = image_config
    body = {'contents': [{'role': 'user', 'parts': parts}], 'generationConfig': config}

    t0 = time.time()
    r = call('POST', f'/models/{a.model}:generateContent', body)
    seconds = round(time.time() - t0, 1)

    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    outputs, texts = [], []
    for cand in r.get('candidates', []):
        for part in cand.get('content', {}).get('parts', []):
            if part.get('thought'):
                continue  # interim "thinking" output, not the answer
            d = part.get('inlineData') or part.get('inline_data')
            if d and d.get('data'):
                mime = d.get('mimeType') or d.get('mime_type') or 'image/png'
                path = f'{a.out}_{len(outputs)}{mimetypes.guess_extension(mime) or ".png"}'
                with open(path, 'wb') as f:
                    f.write(base64.b64decode(d['data']))
                outputs.append(path)
            elif part.get('text'):
                texts.append(part['text'])
    meta = {
        'date': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'model': a.model, 'prompt': prompt, 'inputs': a.image or [],
        'image_config': image_config, 'outputs': outputs, 'text': texts, 'seconds': seconds,
        'finish': [c.get('finishReason') for c in r.get('candidates', [])],
        'prompt_feedback': r.get('promptFeedback'), 'usage': r.get('usageMetadata'),
        'model_version': r.get('modelVersion'),
    }
    with open(a.out + '.json', 'w') as f:
        json.dump(meta, f, indent=1)
    print(json.dumps({k: meta[k] for k in ('outputs', 'text', 'seconds', 'finish', 'model_version')}))
    if not outputs:
        sys.exit(1)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    sub.add_parser('models', help='list the image models this key can use').set_defaults(fn=models)
    g = sub.add_parser('gen', help='generate or edit an image')
    g.add_argument('model')
    g.add_argument('out', help='output prefix, e.g. OUT/raptor_b')
    src = g.add_mutually_exclusive_group(required=True)
    src.add_argument('--prompt')
    src.add_argument('--prompt-file')
    g.add_argument('--image', action='append', help='an input image (repeatable)')
    g.add_argument('--aspect', help='aspect ratio, e.g. 1:1, 4:3, 16:9')
    g.add_argument('--size', help='output size where the model supports it, e.g. 1K, 2K')
    g.set_defaults(fn=gen)
    a = ap.parse_args()
    a.fn(a)


if __name__ == '__main__':
    main()
