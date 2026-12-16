# Style Guide

The detailed look of Space Crystals, consistent with `artifacts/designer/design/core/art_direction.md` (2.5D pixel art pre-rendered from 3D, square grid in a 3/4 view, 32 native px per tile, 16 infantry and 32 vehicle facings). Only what the user has approved is binding; everything marked *provisional* is a working assumption.

## Global

### Camera and projection (provisional)
- Oblique 3/4 view matching the client: the ground maps 1:1 (a tile is a 64x64 square of native pixels: the user's choice, 2026-12-16, A0002; it was 32x32), height is drawn up the screen at **0.75 px per px** (an orthographic camera at elevation 53.13° with 1.25:1 pixel aspect). The tilt is to be settled with the user.

### Light (provisional)
- One sun from the **front-left** (azimuth 215°, elevation 55°): tops brightest, west and south faces lit, shadows fall to the back-right. A soft uniform ambient so shaded faces keep their colour.

### Sprite treatment (provisional)
- Hard alpha (no semi-transparent edge pixels), no outline, colours from the render averaged in linear light, a flat translucent shadow.

### Level of detail
- Units are small: infantry 12 to 18 native px across, vehicles 24 to 40. Identity comes from silhouette, value (light or dark), hue, glow and where team colour sits, not from detail.

### Team colour
- Rules per faction: below, once chosen. It must show from every facing.

## Factions

Study 0001 (2026-12-15) offers three directions per faction on its fast light vehicle; the user's picks will be recorded here.

### GDO
*Vehicles not chosen yet.* Infantry concepts picked by the user 2026-12-16 (study 0005 rounds 2-5): `previews/{peacekeeper,rocketman,field_engineer,drone_operator}/concept.jpg`; the decisions are in `insights.md`.

### Syndicate
Infantry look picked by the user 2026-12-16 (study 0005 Syndicate rounds 2-5 and edits). References: `previews/{agent,grenadier,guard}/concept.jpg` (S5-N-AG2, S5-P-GR9, S5-N-GU4).
- **People**: cyborg workers in sleek true-black jumpsuits; a close-fitting black hood, dark goggles and a rounded respirator with one filter. Every unit has one green-glowing eye light on its goggles.
- **Exoskeleton**: machined dark steel, exposed and skeletal, lean, no heavy plates: a frame down the outside of each leg on a footplate and a curved leaf spring, a rigid belt across the hips joining the two, a segmented spine column, a collar and a shoulder yoke, struts with actuators along the arms.
- **Torso**: a black webbing harness (two shoulder straps down the chest, a cross strap, a wide belt with pouches). A chest armour plate on the Guard only.
- **Power**: a compact power pack on the back with amber-glowing cells; the Guard's is bigger, above its shoulders, feeding its laser.
- **Weapons**: clipped to the end of the arm's exoskeleton strut along the right forearm, not held by a grip; they unclip into a holster in the right thigh frame. Lasers are red (the faction's rule). The Grenadier's is a short drum launcher; the Agent works with a powered pickaxe with an amber hub.
- **Lights**: green for eyes, amber for cells, lamps and tools, red for lasers. No brass, copper or leather.
- **Team colour**: the jumpsuit's shoulders and upper sleeves. Tried on the gear instead (the chest-plate straps, a band on the plate, the battery pack) and turned down by the user.
- **At 64 px**: a dark figure on long legs, read by the blue shoulders and sleeves, the amber pack and the weapon; the red laser reads best. Eye lights don't show at that size.

### Cults
Recruit look picked by the user 2026-12-16 (study 0005 Cults round 2 and edits). Reference: `previews/recruit/concept.jpg` (C2-N-RE5). The Recruit is the base every Cults infantry unit is trained from; the others follow as changes from it.
- **People**: ordinary humans of mixed origins, thin; the Recruit frail and worn. The cult's look is invented: no real-world religious symbols, uniforms or national costume.
- **Clothes** (the user's direction): baggy desert clothes, the trousers above all: wide dark-brown trousers bunched above cloth wraps at the ankles; a ragged, hip-length tunic of sun-bleached linen over a loose shirt with rolled sleeves; sandals. Rugged, patched, sometimes ripped and frayed.
- **Player colour**: cloth: a head wrap wound snugly round the head and a thick scarf round the neck (C2-P-RE1's style), a sash knotted at the waist, a patch on the trousers.
- **Hands**: Recruits carry no tool. They gather crystals with their hands, wrapped in cloth strips, and fight with them. A carried load shows as crystals held in the hands.
- **Token**: a small crystal shard on a cord, in the client's placeholder cyan (the crystals' look isn't chosen).
- **The Disciple** (the user, 2026-12-16; concept C6-N-DS4, `previews/disciple/concept.jpg`; its augmented looks C7-P-DC11, C7-P-DM1, C7-N-DB, `concept_{constitution,metabolism,both}.jpg`): the hood and shawl in player colour in place of the head wrap and scarf, long as in C2-P-RH1: the hood rising to a soft peak, the shawl over the shoulders and upper arms to below the chest, its edge ragged. A plain wooden staff in the right hand, a raw crystal bound to its top with wire and cloth strips (C6-N-DS's stick). One cloth bag of sand on the sash: the sand it throws for Shroud. Its eyes glow pale cyan in all four looks (the user); the glowing veins are Metabolism's alone.
- **Augmentation** (crystal "fused into their flesh", the design's words; one look per combination, whatever the research level): Constitution, heavy and upright, crystal plates grown through the skin of the shoulders, forearms and back, the sleeves torn off (C3-P-RC: `previews/recruit/concept_constitution.jpg`); Metabolism, thinner, in a low, animal-like crouch, glowing veins and eyes, the head wrap's loose end streaming (C3-P-RM: `previews/recruit/concept_metabolism.jpg`); both, Metabolism's crouch with Constitution's build and crystal, bare from the waist up, the tunic's ragged hem still below the sash (C3-P-RB2: `previews/recruit/concept_both.jpg`; the user: its stance must stay close to Metabolism's).
- **Armed units**: training into Militant or Gunner is primarily a question of arming (the user): the Recruit's four bodies with the weapon and its ammunition. The Militant: a cheap, crude automatic rifle of rusty scrap and old wood, a curved magazine, wire and cloth bindings, a rope sling, a spare magazine in the sash; held low at the hip, pointing forward (C4-N-MI: `previews/militant/concept.jpg`). The Gunner: the one well-made object on the figure, a heavy high-calibre rifle of dark oiled steel and dark wood, a big muzzle brake, a box magazine, a scope, a bipod; big brass cartridges on a leather strap across the chest; the rifle carried over the right shoulder by default, the barrel back and up behind the head (the user; C4-N-GS: `previews/gunner/concept.jpg`). The Militant's rifle (the user's pick, 2026-12-16): blackened steel worn grey at the edges and reddish varnished wood, so that it stands out from the dirt at game size; no player colour on weapons.
- **At 64 px**: a light, ragged figure, where the GDO and Syndicate are dark, read by the blue running from the head down the front. The linen tunic is close to the dirt's colour: check it on real terrain.

### Colonists
- **The Legionnaire** (the user, 2026-12-16; concept the pair L3-N-LC28, sword form, `previews/legionnaire/concept.jpg`, and L5-N-LG7, rifle form, `concept_rifle.jpg`), the base of the Colonists' look: a closed helmet of pearl armour, a faceplate and a dark visor the eyes glow through; pearl-white armour plates over a dark violet bodysuit, dark gloves; player colour on the shoulder pads and a chest panel; the skin a dusky grey-blue, not pale, with a scale-like grain on the neck and on the slim tail, which tapers to a thin tip and is about an arm long (the user found round 1 "a little too pale and smooth" and the first tails "too thick"); under the helmet, a skull of a human's length with bony ridges on the brow and cheekbones (seen bare in L3-N-LB4; longer skulls were "still a bit too long"); the two-handed curved sabre glowing pale violet, its blade one smooth, clean curve (L3-N-LC5: "I like the LC5 sword", chosen over the longer blades); the gun a rifle fired from the shoulder with both hands ("I want the gun to be something that's shot from the shoulder (2 hands)"), short, thick and clunky, smaller than L3-N-LC3's launcher ("the gun needs to be smaller"), and its look L6-N-LG's: chunky and boxy, a blunt muzzle glowing violet. Shown as a pair: the sword form with the same gun holstered snug at the right hip like a sidearm ("I'd like the gun he's holding to be holstered in that manner"), its grip up by the hip, running down the thigh, muzzle dark (as in L3-N-LC5: "follow the L3-N-LC5 example for gun holstering"); the rifle form with the gun braced at the right shoulder and the sabre sheathed high, hung from the belt and angled back behind the hip ("higher at the hip"). The tail starts low, behind the seat, not at the belt, and arcs out and curves down to a thin tip on the ground, a little shorter than an arm ("the original shape (maybe a little shorter since it starts lower now)"). The eyes glow alike in both forms: small, bright pale cyan inside the visor, a faint halo, no glow on the helmet. Chosen by the user on 2026-12-16: L3-N-LC28 + L5-N-LG7. The Slinger and the Psion follow from it.

## Reference studies
- **0001 Faction identity** (2026-12-15): `art/studies/0001_faction_identity/`. Status: shown to the user.
- **0002 Native resolution** (2026-12-15): `art/studies/0002_resolution/`. Study 0001's block-outs reduced from one 192 px-per-tile render to 32, 48, 64 and 96 px per tile, shown at the same on-screen size. Asked by the user ("we may want to increase it"). Status: shown to the user.
- **0003 Detail for 64 px** (2026-12-15): `art/studies/0003_detail/`. A detail layer (windows, lights, flares, steps, seams, bed rails, antenna) on the GDO Raptor's three looks, at 32 to 96 px per tile. Status: rendered, not shown yet.
- **0004 Tone concepts** (2026-12-15): `art/studies/0004_tone/`. The Raptor block-out painted over in three tones (A bright and playful, B darker with a touch of caricature, C grounded) with two Gemini image models, each also shrunk to game size. Round 2: the corporate white Raptor painted clean (1), in the field (2) and dark (3). Round 3: an advanced military version in gunmetal grey (1), desert tan (2) and slate green-grey (3). Round 4: the round 3 pick (gunmetal grey, Nano Banana 2) with four wheel sizes, from current to extreme. Status: shown to the user (https://claude.ai/artifact/GK37acJhtQZKMnreyq3sSQ).
- **0005 Infantry concepts** (2026-12-16): `art/studies/0005_infantry/`. Clay block-outs of each faction's basic infantry plus the GDO Rocketman (one tile at 1024 px, facing 315°), painted over by both Gemini models, with a game-size line-up. Round 1 shown to the user: https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN
  - Colonists rounds 2-3 (2026-12-16): the Legionnaire. Round 2, three skins by both models on a slimmer, 38.5 su body; round 3, L2-N-LR's look with a rounder skull, bare or in two helmets, plus three Pro edits of the bare skull; round 4, Pro edits of the three heads, shorter, with a thinner tail. Page: https://claude.ai/artifact/1SnsXxrS6dLruT3JMW4CSw.
  - Cults round 2 and edits (2026-12-16): the Recruit, two variants of head and shoulder cloth by both models, then the user's changes; picked C2-N-RE2. Page: https://claude.ai/artifact/D74YSsBcrp9bfHT7zy6E3N.
  - Syndicate rounds 2-5 and edits (2026-12-16): from hand-built and primitive, to a black jumpsuit and a machined exoskeleton, to the picks above. Page: https://claude.ai/artifact/PDSzXNmkcWt2hF8XNZaekk. Every image carries a code (S5-N-AG2: Syndicate round 5, Nano Banana 2, Agent, second edit).
  - Round 2, GDO only (2026-12-16): the user found round 1 too thick and asked for thinner, a little more realistic figures, one faction at a time. `figures_r2.py`: a slim, athletic adult about 7 heads tall with real limb thickness and gear at its real size; the Rocketman slimmer still (no armour). Height ladder for the Peacekeeper at 28, 35 and 42 su; the four GDO infantry at 35 su. Prompts in `prompts_r2/`.
