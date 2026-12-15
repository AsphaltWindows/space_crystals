# Art Director: Log

## 2026-12-15: first session
- Blender: Fedora's 5.1.2 package broken (MaterialX ABI); with the user's OK installed the official 5.3.1 build in `~/opt/blender-5.3.1`, linked as `~/.local/bin/blender`. Headless Workbench, EEVEE and Cycles all render.
- Change entries 0674–0676 read: 0676 makes the Slinger and Psion 36x36 heavy infantry (noted in the tracker); 0674 and 0675 don't touch assets. `last_seen_change` 676.
- Set up `insights.md`, `assets.md` (every unit and structure in the design), `style_guide.md` (skeleton), state files.
- Hand-off 0001 (request) to the Director: Blender ready, pin the render tool to 5.3.1, the provisional stage as a starting point for the contract.
- The user chose faction identities as the first study. Study 0001 (`art/studies/0001_faction_identity/`): three directions per faction on the four peer fast light vehicles (Raptor, Assault Bike, Seeker, Lancer), 8 facings, two player colours, native pixel scale. Self-review fixed a detached sidecar (Syndicate A), sub-pixel poles (Cults A, B) and weak team colour (Cults C, Colonists A). Review page published: https://claude.ai/artifact/5Xw18e7xx2DwwEcP3XycdT

## 2026-12-15 (continued): study 0002, native resolution

- The user asked to see the renders at higher resolution ("we may want to increase it"). Re-rendered study 0001's twelve variants at 192 px per tile (SS 6, about 40 s per variant) and reduced each to 32, 48, 64 and 96 px per tile (`art/studies/0002_resolution/`: render.py imports study 0001's stage and variants; post.py; review.py).
- Self-review at all four resolutions: no detached parts, thin poles hold, team colour visible.
- Review page: https://claude.ai/artifact/NAqPWpqxrMMjaG3C83hK5M (same on-screen size: "In game" on the viewer's monitor at 28 tiles across, or a 192 px-per-tile close-up; a table of scale factors at 1920/2560/3840 and costs).
- The user asked whether to add a concept art stage and whether I'd want an image-model API key. Proposed a light concept stage (per faction, big or unusual assets, paint-overs of block-outs) and asked for the key in a file outside the repo; waiting on their answer.
- Faction picks from study 0001 still pending.

## 2026-12-15 (continued): detail study 0003, art meta-principles

- The user: at higher resolution the models could carry more detail. Study 0003 (`art/studies/0003_detail/`): a detail layer for 64 px per tile on the GDO Raptor's three looks (side windows, head and tail lights, grille, bumpers, fender flares, running boards, door seams, badge, mirrors, hood vents and seam, bed rails and ribs, antenna, hub caps, pod sight). Black vents read as holes; changed to the seam colour. Rendered at 192 px per tile; checked: details read at 64 and 96, noise at 32. Not shown to the user yet.
- The user will get an image-model key later today (concept stage).
- Drafted style principles; the user asked for more abstract ones, then gave their meta-principles (the RTS trilemma, recorded in insights). Looked at Steam screenshots (C&C3, RA3, Stormgate, AoE2 DE, Tempest Rising) and two Brood War shots, and replied. Stormgate was not cancelled as far as I could find (online play ended April 2026; offline patch).
- The user's view of Red Alert 3, Stormgate, C&C3, Warcraft 3 and Generals, and the tone they want (recorded in insights). Looked at Generals and Zero Hour (Steam) and Warcraft 3 (Wikipedia) screenshots. Proposed a tone study: the same block-outs in three treatments.
- Image model: recommended Google's Gemini image models; the user set up a key (billing-enabled project), saved in `~/.config/space_crystals/google_image_api.env`; I set the file to mode 600. Read the current Gemini API terms (effective March 23, 2026) and started `art/CREDITS.md`. Wrote `art/tools/nano_banana.py`.
- Study 0004 (tone concepts): the Raptor B block-out painted over in tones A, B, C with `gemini-3-pro-image` and `gemini-3.1-flash-image` (6 images, about 10 s each). At game size A reads best; B has the wanted mood but the truck melts into the ground; C is dull. Suggested B's wear and warmth with A's separation and a higher sun. Page: https://claude.ai/artifact/GK37acJhtQZKMnreyq3sSQ. Waiting for the user's pick.
- The user liked "the more corporate vibe". Round 2 of study 0004: the corporate white Raptor (GDO A) painted over as clean corporate, corporate in the field, and dark corporate, with both models. At game size the white trucks read best of all; Pro's "in the field" on a darker ground is my pick (B's mood with A's clarity). Same page, version 2.
- The user: "maybe the white isn't the way to go", "a little more advanced/militaristic". Round 3 of study 0004 (`run_round.sh`, prompts `mil_*`): an advanced military contractor version of the Raptor in gunmetal grey, desert tan and slate green-grey, with both models. Desert tan reads best at game size but is close to the Cults' palette; recommended gunmetal grey in Nano Banana 2's angular shape. Page version 3.
- The user asked which image my pick was: outlined it on the page (round 3, gunmetal grey, Nano Banana 2). Then: "in all of them the wheels are a little small". Traced to the block-out (wheels 20% of the length, the body covering their top half). Round 4 of study 0004 (prompts `wheels_*`, input = the pick): bigger and much bigger wheels with both models; shown as a ladder: current, bigger (Pro), much bigger (Pro), extreme (Nano Banana 2). Recommended "much bigger". Page version 5.
