# Art Director: Insights

Memory between sessions: decisions agreed with the user, the user's taste, lessons, open questions. Read at the start of every session.

## Decisions (with the user)

- **Blender** (2026-12-15): the official **Blender 5.3.1** Linux build, unpacked to `~/opt/blender-5.3.1/` and linked as `~/.local/bin/blender` (first on PATH). Fedora's `blender-5.1.2` package is still installed but broken (built against MaterialX 1.39.4, the system has 1.39.5: `undefined symbol _ZTVN17MaterialX_v1_39_46OutputE`). The user agreed to the official build so Fedora updates can't break it and the Director's render tool uses the same version (hand-off 0001).
- **First study** (2026-12-15): the user chose **faction identities** first, over the render style and the pipeline slice. Study 0001: three directions per faction on the four peer fast light vehicles (Raptor, Assault Bike, Seeker, Lancer).

## The user's taste and preferences

- Short answers. Prefers that I propose and drive. When they asked "What do you want me to do?", they wanted a plain statement of what they need to do (often nothing but an OK).

## Provisional stage (look development only, until the asset contract exists)

`art/studies/0001_faction_identity/stage.py`:
- 1 Blender unit = 1 grid unit = 64 su = 32 native px. Front of a unit = +X.
- Oblique 3/4 view: ortho camera at elevation atan(4/3) = 53.13°, pixel aspect 1.25:1, so the ground maps 1:1 (a tile is a 32x32 square, as the client draws it) and height is drawn at 0.75 px per px. The tilt is a look choice, still to settle with the user.
- One sun from the front-left (azimuth 215°, elevation 55°), soft uniform ambient; Standard view transform (no AgX desaturation).
- Rendered at 4x with Cycles (CPU, 48 samples), reduced to native: a pixel is opaque where at least half of its 4x4 block is covered (hard alpha), colours averaged in linear light; a separate shadow-catcher pass gives a flat translucent shadow.
- A block-out vehicle renders in about 1 s per frame.

## Lessons

- Run Blender with `--factory-startup` so the user's prefs don't change renders.
- Careful with sed on Python quotes: check edits with `ast.parse`.

## Open questions

- **Native resolution** (study 0002, 2026-12-15): the user may want more than 32 px per tile. My recommendation: 64 (2x; 1 art pixel = 1 su; pixels still visible at 2560 and 3840, about 1:1 at 1920; 4x memory and render time; models need more detail). 96 is shrunk below 1:1 at 1920 and costs 9x. A change goes to the Designer (`core/art_direction.md > Native Pixel Scale`), then the Director's contract and client.
- **Concept stage** (proposed 2026-12-15, not agreed yet): a concept sheet per faction before its roster; concepts for buildings, heroes and unusual assets; image-to-image paint-overs of block-out renders. The user offered an image-model API key: asked for it in a file outside the repo (`~/.config/space_crystals/image_api.env`, chmod 600), the provider's name, and OK on terms (concepts are reference only, never shipped; record provider and terms in `art/CREDITS.md`).
- Camera tilt (height factor 0.75 is provisional), render treatment (soft / crisp / cel), light direction: settle with the user after the faction picks.
- Syndicate lasers are red by design, and red is also a common player colour; vision.md says shots are drawn in the shooter's player colour. Check how this reads once the effects are briefed.
