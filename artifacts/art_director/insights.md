# Art Director: Insights

Memory between sessions: decisions agreed with the user, the user's taste, lessons, open questions. Read at the start of every session.

## Decisions (with the user)

- **Blender** (2026-12-15): the official **Blender 5.3.1** Linux build, unpacked to `~/opt/blender-5.3.1/` and linked as `~/.local/bin/blender` (first on PATH). Fedora's `blender-5.1.2` package is still installed but broken (built against MaterialX 1.39.4, the system has 1.39.5: `undefined symbol _ZTVN17MaterialX_v1_39_46OutputE`). The user agreed to the official build so Fedora updates can't break it and the Director's render tool uses the same version (hand-off 0001).
- **GDO look** (2026-12-15, open): the user "kinda liked the more corporate vibe", then after round 2 (corporate white): "maybe the white isn't the way to go", the GDO should look "a little more advanced/militaristic". Round 3 of study 0004: an advanced military contractor vehicle (angular armour, sensors; corporate edge only in logos and stencils) in gunmetal grey, desert tan and slate green-grey. My pick: gunmetal grey in Nano Banana 2's shape (desert tan reads best but sits close to the Cults' sand and rust).
- **Wheel size** (user, 2026-12-15): "bigger" (round 4, option 2: wheels about a quarter larger in diameter, standing further out from the body); "much bigger is probably unnecessary". A concept-stage choice, not an asset approval. The block-out caused the small wheels (Ø 0.15 BU = 20% of the length, the chassis covering their top half, outer edge 0.015 BU past the body). All 18 earlier paintings were repainted with bigger wheels (Pro edits, `run_wheels.sh`). For the model: bigger radius, higher body, wheels standing out, within the footprint. Same proportion for GDO's other wheeled vehicles: to confirm.
- **Unit sizes** (2026-12-15): the user wants them settled before vehicles are modelled. From the Designer (via the user): every unit size is a placeholder except infantry (light 24x24 su, heavy 36x36 su). Question A0001 asks the Designer to fix the Raptor's size (and each unit's before its model), the drawn size against the Silhouette, and the native pixel scale. Infantry can be modelled meanwhile.
- **Workflow** (explained to the user, 2026-12-16, when asked): concept before models. 1) A clay block-out at the game camera fixes camera, scale, pose and proportions. 2) Image-model paint-overs in a few variants, judged at game size, iterated with the user. 3) The real model to the chosen concept, within the design's settled sizes, approved as the game shows it (every facing, animations, two player colours), then delivered.
- **Infantry, round 1** (study 0005, 2026-12-16): Peacekeeper, Rocketman, Militant, Guard, Legionnaire (Sabre), from the Designer's looks (0691-0724), in my slightly stylized, sturdy build. Page https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN. Asked: which feel right per faction and what's off; keep the build, or more realistic or chunkier? Flagged: GDO gunmetal reads darker than the ground; heavy infantry don't look much bigger than light despite 41 vs 27 su; Rocketman and Militant looks are designer readings to confirm.
- **Infantry build** (user, 2026-12-16, on round 1): "the infantry looks too thick ... make them thinner and a little more realistic"; work **one faction at a time** (GDO first). Round 2 (`figures_r2.py`): a slim, athletic adult about 7 heads tall (round 1 was about 4.7), real limb thickness, gear at its real size. The user thought height was constrained; it isn't (the design caps width from above, the 27/41 su circle, not height), so I proposed going taller (35 su instead of 28) to keep the on-screen size, with a ladder of 28/35/42 su to choose from. Page "GDO Infantry Concepts": https://claude.ai/artifact/VjgTRCjiHipn39d9gQ3gfi. My pick: 35 su at 64 px per tile, 42 su at 32 px per tile. Asked: which height; do the Field Engineer and Drone Operator looks (my proposals) fit? Self-review: the Drone Operator's drone reads least clearly (make its rotors stick out); the gunmetal is still darker than the ground. For a ladder, Nano Banana 2 kept the grounds even; Pro varied them (grey-blue at 28 su).
- **Native pixel scale** (user, 2026-12-16): **64 px per tile**, "regardless" (A0001 part 3, option a; 1 art pixel = 1 su). Relayed to the Designer as A0002, since the design (core/art_direction.md) still says 32. From now on, review pages show 64 px per tile only: enlarged, and at true size (about 69 CSS px per tile, as a 1920 px screen with 28 tiles across shows it). Working infantry height: 35 su (head top), my pick at 64 px; the user is still to confirm it.
- **Rocketman** (user, 2026-12-16): "should be a bit thinner since he's mostly lacking combat armor": no plates, a slimmer body (k 0.92) than the armoured Peacekeeper. This also confirms the Designer's "little protection" reading (rocketman.md still says "to confirm").
- **Director, note 0002** (asset contract draft 1): `art/stage.toml` written 2026-12-16 (the study stage's values). Review sent as hand-off 0002 (request): parts made of many objects, the hard-alpha threshold for thin infantry, the open native pixel scale, walk frames on the stride clock, a glowing team-colour material.
- **Image model** (2026-12-15): Google's Gemini API image models ("Nano Banana"), for concept art and paint-overs only (reference, never shipped; terms in `art/CREDITS.md`). The key is in `~/.config/space_crystals/google_image_api.env` (`GEMINI_API_KEY=...`, mode 600), on a billing-enabled project (paid tier: Google doesn't use our inputs to improve its products). Client: `art/tools/nano_banana.py` (`models`, `gen`). Models on the key: `gemini-2.5-flash-image`, `gemini-3-pro-image` (Pro), `gemini-3.1-flash-image` (Nano Banana 2), `gemini-3.1-flash-lite-image`. About 10 s per 1K image. Pro stays closer to the input image (faithful paint-overs); Nano Banana 2 invents more and is faster and cheaper (exploration). With the key in hand, the concept stage is on.
- **First study** (2026-12-15): the user chose **faction identities** first, over the render style and the pipeline slice. Study 0001: three directions per faction on the four peer fast light vehicles (Raptor, Assault Bike, Seeker, Lancer).

## The user's taste and preferences

- Short answers. Prefers that I propose and drive. When they asked "What do you want me to do?", they wanted a plain statement of what they need to do (often nothing but an OK).

- **Art meta-principles: the RTS trilemma** (2026-12-15, the user's framing): RTS art straddles (1) **gameplay clarity**, easily recognizing objects, events and actions as cues that make play feel good; (2) **artistic clarity**, a cohesive look through which the player understands what is happening within the setting's logic; (3) a **vibe / realism** that ties the setting to the player's sense of reality. Sci-fi makes it hardest. The user's references:
  - **StarCraft: Brood War** (best RTS ever, in their view): elite gameplay clarity, little artistic clarity (symbolic sprites, accepted in its era; a modern game can't rely on that). Pioneered **large symbolic ability effects** (Stasis, Psionic Storm, Plague) and **deaths that are short or look clearly different from the live unit**.
  - **Age of Empires 2**: great gameplay clarity (unit-level recognition matters less), great artistic clarity and realism, fused by its historical setting, which also limits mechanics.
  - **C&C3**: modern enough and sci-fi; a great art style and artistic clarity for its setting, but gameplay clarity suffers among effects and explosions.
  - **Red Alert 3, Warcraft 3**: great on both clarities but cartoony; acceptable for fantasy, criticized for sci-fi (RA3, Stormgate).

- **Tone and references** (2026-12-15, the user):
  - **Tone**: not humourless like Stormgate or StarCraft 2; it can take itself a little less seriously, and some cartoonishness is not a deal breaker. But a **somewhat darker setting than Red Alert 3**, which overdoes it.
  - **Red Alert 3** is better than Stormgate before its rework; **Stormgate's rework made it worse**, a middle ground between Red Alert 3 and C&C3.
  - **C&C3 is a poor direction** in general. A bright environment with darker units is a mistake (agreed).
  - **Warcraft 3** is a great example of handling many effects and abilities with good clarity (fantasy allows less realism).
  - **C&C Generals** is less cartoony than Red Alert 3, but could have been more cartoony, since its theme is sarcastic.

## Provisional stage (look development only, until the asset contract exists)

`art/studies/0001_faction_identity/stage.py`:
- 1 Blender unit = 1 grid unit = 64 su = 32 native px. Front of a unit = +X.
- Oblique 3/4 view: ortho camera at elevation atan(4/3) = 53.13°, pixel aspect 1.25:1, so the ground maps 1:1 (a tile is a square of native pixels, as the client draws it: 32x32 until the user chose 64x64 on 2026-12-16) and height is drawn at 0.75 px per px. The tilt is a look choice, still to settle with the user.
- One sun from the front-left (azimuth 215°, elevation 55°), soft uniform ambient; Standard view transform (no AgX desaturation).
- Rendered at 4x with Cycles (CPU, 48 samples), reduced to native: a pixel is opaque where at least half of its 4x4 block is covered (hard alpha), colours averaged in linear light; a separate shadow-catcher pass gives a flat translucent shadow.
- A block-out vehicle renders in about 1 s per frame.

## Lessons
- Check each faction's standing look rules in the unit READMEs before painting: "Syndicate lasers are red" (user, 2026-11-25) was missed in the first Guard painting.
- Paint-over inputs at 1024 px with 64 samples and denoising took about 44 s a render (7 min for five units); 32 samples or 768 px is enough for an input.
- Paint-overs inherit the block-out's proportions (all twelve kept its small, tucked-in wheels). Fix proportions in the block-out, or ask for the change in the prompt; don't expect the image model to correct them.

- Run Blender with `--factory-startup` so the user's prefs don't change renders.
- Careful with sed on Python quotes: check edits with `ast.parse`.
- Always shrink a concept to game size before judging it (study 0004): the mood and colours survive, fine detail doesn't, and value separation between unit and ground decides readability.
- Prompts describe a look in plain words; they never name other games, trademarks or real people.
- A low sun's long shadows make units look bigger than their footprint; keep the game's sun high enough for short shadows.

## Open questions

- **Answer to the trilemma** (proposed 2026-12-15, waiting for the user's reaction): the three human factions use real-world referents, so realism and artistic clarity coincide as in AoE2; symbols and glow are kept for the unfamiliar (crystals, Colonists, ability effects), as in Brood War; gameplay clarity comes from a brightness order (quiet ground, mid-tone units with strong team colour, bright effects), silhouette, motion and team colour, never from saturation everywhere or inflated proportions. Write it up as the style guide's opening once agreed. Research: Steam screenshots of C&C3, RA3, Stormgate, AoE2 DE, Tempest Rising; Brood War from Wikipedia; Blizzard kept every silhouette and animation for StarCraft Remastered.
- **Native resolution** (study 0002, 2026-12-15): the user may want more than 32 px per tile. My recommendation: 64 (2x; 1 art pixel = 1 su; pixels still visible at 2560 and 3840, about 1:1 at 1920; 4x memory and render time; models need more detail). 96 is shrunk below 1:1 at 1920 and costs 9x. A change goes to the Designer (`core/art_direction.md > Native Pixel Scale`), then the Director's contract and client.
- **Concept stage** (proposed 2026-12-15; the user said they'll get an image-model key later that day): a concept sheet per faction before its roster; concepts for buildings, heroes and unusual assets; image-to-image paint-overs of block-out renders. The user offered an image-model API key: asked for it in a file outside the repo (`~/.config/space_crystals/image_api.env`, chmod 600), the provider's name, and OK on terms (concepts are reference only, never shipped; record provider and terms in `art/CREDITS.md`).
- Camera tilt (height factor 0.75 is provisional), render treatment (soft / crisp / cel), light direction: settle with the user after the faction picks.
- Syndicate lasers are red by design, and red is also a common player colour; vision.md says shots are drawn in the shooter's player colour. Check how this reads once the effects are briefed.
