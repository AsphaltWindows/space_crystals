# Asset Tracker

Every unit, building, tile set and effect the design names. Status: planned → concept → brief → modelling → preview → approved → delivered → integrated (or rework / retired). Sizes come from the design (su = space units, 1 su = 1 native px; structures in grid units, 1 GU = 64 native px: 0784). The design doc is the source; this table only tracks the art.

Built 2026-12-15 from `artifacts/designer/design/` (README index, unit and structure docs, change entries up to 0676); updated 2026-12-16 to 0725.

**Standing design rules** (2026-12-16):
- **Every number is a placeholder unless marked settled** (0687): sizes, footprints, stride timings, effect durations. Build nothing that depends on an exact number until it is settled; proportions and general looks can go ahead.
- **Vehicles wait; infantry first** (0695, answering A0001 part 1): vehicle and aircraft Silhouettes stay placeholders; don't start the Raptor's model.
- **Drawn size** (0720, A0001 part 2, `core/art_direction.md > Drawn Size`): vehicles fill their Silhouette with hull and wheels or tracks; thin parts (barrels, antennas, launcher tubes, a Colonists tail) may overhang by up to 8 su; infantry and aircraft are drawn inside theirs; shadows fall outside.
- **Infantry footprints are near-circles** (0683): light 27 su across, heavy 41 su (placeholders).
- **Attack phases** (0759, 2026-12-16): every batch-1 infantry weapon's Aim, Firing, Cooldown and Reload are set, in multiples of 1/32 s (`systems/units.md > Infantry relationships > Phase splits`). The attack animations follow that table, at the planned 32 fps; e.g. the Legionnaire's sabre: Aim 0.15625, Firing 0.125, Cooldown 0.4375, Reload 0.15625 s (0.875 s cycle); the Legionnaire's and Slinger's rifle 0.3125 / 0.0625 / 0.4375 / 0.4375 s.
- Native pixel scale: the user chose 64 px per tile (2026-12-16; A0001 part 3), recorded in the design by 0784 (2026-12-17; closes A0001 and A0002) and in the contract's draft 2 (note 0003). Working infantry height 35 su (head top), to confirm.

## GDO

| Asset | Kind | Design | Size | Status | Approved | Notes |
|---|---|---|---|---|---|---|
| Peacekeeper | LightInfantry | gdo/units/peacekeeper.md | ⌀27 su | concept | | hired operator, rarely expecting a fight; polished, branded, standardized armour; helmet, ergonomic weapon, shield (0703); attack animation should suit shoot-and-move. Study 0005 (r1 stocky; r2 realistic build, height ladder 28/35/42 su) Concept picked by the user 2026-12-16 (Nano Banana 2, round 2): previews/peacekeeper/concept.jpg. The user asked for a more prominent gun (2026-12-16) and chose edit 1, a third longer in the same dark finish ("the lighter looks kind of wrong"); previews/peacekeeper/concept.jpg replaced with it. |
| Rocketman | LightInfantry | gdo/units/rocketman.md | ⌀27 su | concept | | demolitions specialist rather than a soldier, heavy launcher (0691); little protection confirmed by the user: "mostly lacking combat armor", so slimmer than the Peacekeeper (2026-12-16; the design doc still says "to confirm"); slowest walker, gear heavy and cumbersome (0689). Study 0005 r1, r2 Concept picked by the user 2026-12-16 (Nano Banana Pro, round 2): previews/rocketman/concept.jpg. |
| Drone Operator | LightInfantry | gdo/units/drone_operator.md | ⌀27 su | concept | | plus its suicide Drone (⌀27 su, 0683); no weapon. Look (my proposal, the doc gives none): light vest, helmet with eyepiece and antenna, folded drone upright on its back, controller. The user asked for a more prominent drone (2026-12-16): round 3, a bigger, lighter drone with rotor guards past the shoulders and hips; the user likes its armour vest differing from the Engineer's work vest. To ask the Designer when briefing: should the look show whether its drone is in stock? Study 0005 r2, r3 Concept picked by the user 2026-12-16 (Nano Banana 2, round 3): previews/drone_operator/concept.jpg. The user: make the Drone Operator a woman (2026-12-16): of two Pro edits of the picked painting (r5), the user took my pick, 2 (her face, a ponytail, the eyepiece kept), 2026-12-16; previews/drone_operator/concept.jpg replaced with it. Her 3D model needs a woman's build. |
| Field Engineer | LightInfantry | gdo/units/field_engineer.md | ⌀27 su | concept | | no weapon; repairs, builds Bunker and First Aid Tent. Look (my proposal, the doc gives none): coveralls, vest with player-colour stripes, hard hat with lamp, tool pack with hose to a repair torch, toolbox. The user asked for a bigger toolbox carried on his shoulder with one hand (2026-12-16): round 3. Study 0005 r2, r3 Concept picked by the user 2026-12-16 (Nano Banana Pro, round 3): previews/field_engineer/concept.jpg. |
| Raptor | WheeledVehicle, turret ±30° | gdo/units/raptor.md | 48x32 su (placeholder) | concept | | Humvee-like, missile launcher turret. Studies 0001, 0003, 0004: advanced military, bigger wheels (user, 2026-12-15); paint scheme open. Model waits for its size (0695) |
| Twister | WheeledVehicle | gdo/units/twister.md | 52x36 su | planned | | AA; lays mines (mine asset) |
| Artillery Rig | TrackedVehicle, deploys | gdo/units/artillery_rig.md | 64x48 su | planned | | deploy animation |
| Prospector | TrackedVehicle, deploys | gdo/units/prospector.md | 64x48 su | planned | | deploys into the Outpost |
| Hornet | HoverCraft | gdo/units/hornet.md | 48x48 su | planned | | chopper |
| Dragonfly | Glider | gdo/units/dragonfly.md | 40x40 su | planned | | |
| Supply Chopper | HoverCraft | gdo/units/supply_chopper.md | 60x60 su | planned | | |
| Deployment Center | Structure | gdo/structures/deployment_center.md | 4x4 | planned | | |
| Barracks | Structure | gdo/structures/barracks.md | 2x3 | planned | | |
| Arsenal | Structure | gdo/structures/arsenal.md | 2x2 AAAA | planned | | |
| Career Campus | Structure | gdo/structures/career_campus.md | 2x2 AAAA | planned | | |
| Factory | Structure | gdo/structures/factory.md | 3x3 ABAC | planned | | |
| Radar Station | Structure | gdo/structures/radar_station.md | 2x2 AAAA | planned | | |
| Advanced Mechanics | Structure | gdo/structures/advanced_mechanics.md | 2x2 AAAA | planned | | |
| Airfield | Structure | gdo/structures/airfield.md | | planned | | landing slots |
| Industrial Powerplant | Structure | gdo/structures/industrial_powerplant.md | 3x3 AAAA | planned | | |
| Propulsion Labs | Structure | gdo/structures/propulsion_labs.md | 2x2 AAAA | planned | | |
| Defense System | Structure | gdo/structures/defense_system.md | 2x2 AAAA | planned | | |
| Missile Turret | Structure, turret | gdo/structures/missile_turret.md | 1x1 AAAA | planned | | 32 turret facings |
| Bunker | Structure | gdo/structures/bunker.md | | planned | | Field Engineer-built garrison |
| First Aid Tent | Structure | gdo/structures/first_aid_tent.md | 2x2 AAAA | planned | | |
| Outpost | Structure | gdo/structures/outpost.md | 3x3 AAAA | planned | | |
| Generator | Structure | gdo/economy.md > Generator | | planned | | |
| Extraction Facility | Structure | gdo/economy.md > ExtractionFacility | | planned | | |
| Extraction Plate | Structure | gdo/economy.md > ExtractionPlate | | planned | | sits on crystal patches |
| Supply Tower | Structure | gdo/economy.md | | planned | | |

## Syndicate

| Asset | Kind | Design | Size | Status | Approved | Notes |
|---|---|---|---|---|---|---|
| Agent | HeavyInfantry | syndicate/units/agent.md | ⌀41 su | concept | | cyborg exoskeleton-assisted worker, pistol; the Grenadier's longer-legged exoskeleton chassis, so they can share a base rig (0717). Study 0005: syn2 (hand-built, too primitive), syn3 (black jumpsuit, dark steel frame; three leg mechanisms shown on it), syn4 (full exoskeleton, the pistol in a thigh holster), syn5 (S4-N-GH's look with a black suit and the hood, S3-P-GU's legs, a hip belt); the user liked S5-N-AG's pickaxe; the colour on the gear (S5-N-AG1) turned down. Concept picked by the user 2026-12-16: S5-N-AG2 (S5-N-AG with S5-P-AG's harness, its pickaxe, the green eye): previews/agent/concept.jpg |
| Guard | HeavyInfantry | syndicate/units/guard.md | ⌀41 su | concept | | tunnel guard: elite, defensive; exoskeleton, some cybernetics, hand laser weapon (red), darkly themed (0713); agile and enhanced, not lumbering (0688). Study 0005: r1 (polished dark armour: "way out of line"), syn2 (hand-built: "a little too primitive"), syn3 (in between, darker, black jumpsuit), syn4 (full exoskeleton, the laser clamped to the forearm or holstered; the user's best: S4-N-GH), syn5 (S4-N-GH's look with a black suit and the hood, S3-P-GU's legs, a hip belt, a bigger battery and a chest plate); laser pick S5-N-GU2 (a little larger, more complex); the colour on the gear (S5-N-GU3) turned down. Concept picked by the user 2026-12-16: S5-N-GU4 (the larger laser, chest plate, the green eye): previews/guard/concept.jpg. The holstered pose is dropped (user, 2026-12-16: "Let's just have default poses it's enough") |
| Grenadier | HeavyInfantry | syndicate/units/grenadier.md | ⌀41 su | concept | | raider: one-handed grenade launcher, longer-legged exoskeleton; fastest infantry (0715, 0717). Study 0005: syn2, syn3, syn4 (full exoskeleton, the launcher clamped to the forearm), syn5 (S4-N-GH's look with a black suit and the hood, S3-P-GU's legs, a hip belt); the user liked S5-P-GR; launcher clipped on S5-P-GR3, eyepiece brighter (S5-P-GR2's strength); green eye (S5-P-GR6); the colour on the gear (S5-P-GR7/8) turned down. Concept picked by the user 2026-12-16: S5-P-GR9 (S5-P-GR6 with the harness instead of the chest plate): previews/grenadier/concept.jpg |
| Assault Bike | WheeledVehicle, turret (narrow) | syndicate/units/assault_bike.md | 56x32 su | planned | | mortar; Refract. Study 0001 subject |
| Shadebringer | WheeledVehicle | syndicate/units/shadebringer.md | 56x40 su | planned | | Sludge and Cover (smoke) fields |
| Laser Battery | TrackedVehicle, turret, deploys | syndicate/units/laser_battery.md | 64x44 su | planned | | red beam with surges; deployed AA form |
| Subterranean Transport | DrillUnit | syndicate/units/subterranean_transport.md | 72x48 su | planned | | burrow / surface |
| Phantom | HoverCraft | syndicate/units/phantom.md | 44x44 su | planned | | red laser |
| Specter | Glider | syndicate/units/specter.md | 56x56 su | planned | | bomber, single payload |
| Prism | HoverCraft (satellite) | syndicate/units/prism.md | 40x40 su | planned | | laser relay |
| Tunnel (Tiers 1–3) | Structure | syndicate/tunnels.md | | planned | | look by tier: shaggy paths → paved → two circular air doors |
| Hideout | Expansion | syndicate/structures/hideout.md | 2x2 | planned | | |
| Optics Lab | Expansion | syndicate/structures/optics_lab.md | 2x2 | planned | | |
| Chemical Plant | Expansion | syndicate/structures/chemical_plant.md | 2x2 | planned | | |
| Vault | Expansion | syndicate/structures/vault.md | | planned | | |
| Vehicle Assembly | Expansion | syndicate/structures/vehicle_assembly.md | | planned | | |
| Forge | Expansion | syndicate/structures/forge.md | | planned | | |
| Null Chamber | Expansion | syndicate/structures/null_chamber.md | | planned | | |
| Aerospace Assembly | Expansion | syndicate/structures/aerospace_assembly.md | | planned | | |
| Orbital Command | Expansion | syndicate/structures/orbital_command.md | | planned | | |
| Laser Turret | Structure, pop-up turret | syndicate/structures/laser_turret.md | 1x1 | planned | | pop-up animation |

## Cults

| Asset | Kind | Design | Size | Status | Approved | Notes |
|---|---|---|---|---|---|---|
| Recruit | LightInfantry | cults/units/recruit.md | ⌀27 su | concept | | worker; frail cult member, more ferocious and vigorous when augmented; 4 looks (0707, 0708). The Cults' base model, settled first; the other Cults infantry follow as changes from it (user, 2026-12-16). Study 0005 Cults round 2 (the user's direction: baggy desert clothes, the trousers above all, rugged, sometimes ripped): the unaugmented look in two variants, C2-?-RE (head wrap and scarf) and C2-?-RH (hood and shawl), by both models. The user's changes: the patch in player colour, no tool ("they're just collecting with their hands": no shovel, no sack, the hands wrapped), a sash in player colour. Concept picked by the user 2026-12-16: C2-N-RE2; at the user's request the same day, C2-P-RE1's wrap and scarf put on it: C2-N-RE5, now previews/recruit/concept.jpg (the user's "the rest looks good", the same day, taken as confirming it). Augmented looks (Cults round 3), picked by the user 2026-12-16: Constitution C3-P-RC (previews/recruit/concept_constitution.jpg), Metabolism C3-P-RM (previews/recruit/concept_metabolism.jpg). Both: C3-P-RB's stance was too different from Metabolism's (the user), so it was remade as edits of C3-P-RM; the user picked C3-P-RB2 the same day (previews/recruit/concept_both.jpg). The four looks are settled. A carried load must show on the model (systems/mechanics/gathering.md > Who sees the load; the job rules apply to Recruits): crystals held in the hands. For animation: melee attack cycle 0.75 s unaugmented, its phases split evenly (0754, 0758) |
| Militant | LightInfantry | cults/units/militant.md | ⌀27 su | concept | | generic grunt, cheapest kit that works: mismatched, improvised, light automatic (designer reading, to confirm: 0702); 4 looks (0708). Study 0005. The user (2026-12-16): training into Militant or Gunner is "primarily a question of arming": the Recruit's four looks with the weapon. Round 4 (2026-12-16), on the base body: concept picked by the user 2026-12-16: C4-N-MI, the rifle low at the hip (previews/militant/concept.jpg; my pick was C4-P-MP, across the chest). Round 5 (2026-12-16): both hands on the rifle (the user saw they weren't holding it), and the rifle in red wood with blackened metal so that it stands out from the dirt (the user's pick of three recolours; no player colour on weapons). Chosen 2026-12-16: C4-N-MI7 (previews/militant/concept.jpg, replacing C4-N-MI) and C5-N-MC7 (concept_constitution.jpg). C5-N-MM17 and C5-N-MB19 (the right hand moved from the magazine to the grip, as the user asked), OK'd by the user on 2026-12-16 ("yeah"); previews saved (concept_metabolism.jpg, concept_both.jpg). Concepts complete. For animation: attack cycle 0.625 s, Firing 0.0625 s (0758) |
| Gunner | LightInfantry | cults/units/gunner.md | ⌀27 su | concept | | Militant-sized, outsized well-made heavy rifle (designer reading: 0702); slowest walker (0689); 4 looks (0708). Training into it is "primarily a question of arming" (user, 2026-12-16): the Recruit's four looks with the rifle. Round 4 (2026-12-16), on the base body: the rifle over the shoulder by default (the user); concept picked by the user 2026-12-16: C4-N-GS (previews/gunner/concept.jpg). Its muzzle stands at 37 su, above the head: the sprite frame must allow it. Round 5: the augmented looks C5-N-GC, C5-N-GM, C5-N-GB2 (GB2 an edit of C5-N-GM, as C3-P-RB2 was of C3-P-RM), chosen by the user on 2026-12-16 ("These look great"); previews saved. Concepts complete. For animation: attack cycle 1.5 s, Firing 0.0625 s (0757) |
| Disciple | LightInfantry | cults/units/disciple.md | ⌀27 su | concept | | caster; its illusions look different to the owner; 4 looks (0708). The user likes the Recruit's hood and shawl for it (C2-P-RH1, C2-N-RH1: "Save the hoods for disciples maybe I like them", 2026-12-16). Study 0005 round 6 (2026-12-16; figures_cul6.py, prompts_cul6/): the base Recruit in the hood and shawl, with cloth bags of sand on the sash (the user: "presumably with some sand to use the shroud with") and three caster's props, by both models. The user: the staff, with C6-N-DS's stick; C2-P-RH1's longer hood; one bag. Pro edits of C6-N-DS (prompts_cul6e/): C6-N-DS2 chosen by the user on 2026-12-16 ("C6-N-DS1 is good", then "Actually no DS2"; previews/disciple/concept.jpg). The user: "They should all have glowing eyes even the disciple without any augmentations": glowing eyes on all four looks (C6-N-DS4, a Pro edit of DS2). Round 7 (figures_cul7.py, prompts_cul7/, prompts_cul7e/): the augmented looks over block-outs of the augmented bodies in the Disciple's dress, each with its augmented Recruit and C6-N-DS2 as references. The user chose C6-N-DS4 on 2026-12-16 ("C6-N-DS4": the softer eyes; previews/disciple/concept.jpg, replacing DS2). Then "And DC4 DM is not holding the staff" (C7-P-DM also had a third hand: both fixed by a Pro edit, C7-P-DM1) and "DC4 is good but actually the [hood] is a bit short suddenly and is like halfway to being a scarf again" (the long hood and shawl put back: C7-P-DC11). C7-P-DC11, C7-P-DM1 and C7-N-DB chosen by the user on 2026-12-16 ("Looks good. I approve"); previews saved (concept_constitution, concept_metabolism, concept_both). Concepts complete. Later: its channelling pose for Shroud (its illusions play it too), the sand cloud, and how the owner sees its illusions. The staff's top stands at about 39 su: the sprite frame must allow it. Shroud (0765): the cloud looks like a sandstorm round the Disciple (the Designer's reading of the user, not yet confirmed) |
| Seeker | WheeledVehicle, turret 360° | cults/units/seeker.md | 56x40 su | planned | | ATV/buggy, MG. Study 0001 subject |
| Hand of Heaven | TrackedVehicle | cults/units/hand_of_heaven.md | 64x40 su | planned | | missiles, shoot-and-scoot |
| Prayer Mobile | WheeledVehicle | cults/units/prayer_mobile.md | 56x40 su | planned | | megaphone, no weapon |
| Bastion | TrackedVehicle | cults/units/bastion.md | | planned | | garrison on treads, 4 infantry fire out |
| Sparrow | Glider, turret 45° | cults/units/sparrow.md | 40x40 su | planned | | |
| Pilgrim | Glider | cults/units/pilgrim.md | 96x96 su | planned | | paratrooper plane; parachutes |
| Recruitment Hall | Structure | cults/structures/recruitment_hall.md | 4x4 | planned | | |
| Storage | Structure | cults/structures/storage.md | 3x2 | planned | | |
| Armory | Structure | cults/structures/armory.md | 2x3 | planned | | |
| Gunworks | Structure | cults/structures/gunworks.md | 2x2 ABAC | planned | | |
| Garrison | Structure | cults/structures/garrison.md | | planned | | |
| Junkyard | Structure | cults/structures/junkyard.md | 3x3 ABAC | planned | | |
| Grease Pit | Structure | cults/structures/grease_pit.md | 2x2 ABAC | planned | | |
| Airstrip | Structure | cults/structures/airstrip.md | 2x4 ABAC | planned | | runway |
| Scrap Hangar | Structure | cults/structures/scrap_hangar.md | 3x3 ABAC | planned | | |
| Temple | Structure | cults/structures/temple.md | 3x3 ABAC | planned | | |
| Cathedral | Structure | cults/structures/cathedral.md | 2x3 ABAC | planned | | |
| Shrine | Structure | cults/structures/shrine.md | 2x2 ABAC | planned | | |
| Altar | Structure | cults/augmentation.md > Altar | | planned | | |

## Colonists

| Asset | Kind | Design | Size | Status | Approved | Notes |
|---|---|---|---|---|---|---|
| Drone | HoverVehicle | colonists/units/drone.md | 36x36 su (placeholder) | planned | | worker; deploys into Beacons; one base frame with the Observer and Transporter (0723) |
| Legionnaire (Sabre / Rifle) | HeavyInfantry | colonists/units/legionnaire_sabre.md, legionnaire_rifle.md | ⌀41 su | concept | | species look (0718, 0719); two weapons: two-handed curved energy sabre (sheathed at the hip in Rifle form, 0724), bulky thick gun (holstered in Sabre form); the swap animation fills the conversion time. Study 0005 Colonists rounds 2-3 (2026-12-16): "a little too pale and smooth" (the user, on round 1); round 2, three skins on a slimmer body 38.5 su tall, the user: "L2-N-LR looks close"; round 3, its look with a skull closer to a human's (the user: "a little more reliable", read as relatable), bare, in an open helmet with a crest in player colour, or in a closed helmet; the gun holstered low (nothing past the shoulders, the Slinger's tell). Round 4, the user: "heads still a bit too long", "the tail is too thick": Pro edits by words give L3-N-LB4, L3-N-LO1, L3-N-LC1 (human-length heads, a tail half as thick; block-out figures_col4.py). The user chose L3-N-LC1, the closed helmet, on 2026-12-16 ("L3-N-LC1 looks good assuming that's with a helmet"); preview saved (previews/legionnaire). Its holstered gun was a slim pistol, so L3-N-LC3 (the design's bulky gun, by words) and L3-N-LC4 offered; the user: smaller, and the forms in pairs. Round 5 (2026-12-16): the sword form with a compact gun and the blade smoother, longer or both (L3-N-LC5 to LC7), the rifle form new (block-out L5-B-LG; L5-N-LG, L5-P-LG, L3-N-LC8); my pair L3-N-LC7 + L5-N-LG. The user chose the LC5 sword (2026-12-16; preview replaced: the sword form is L3-N-LC5), then "I want the gun to be something that's shot from the shoulder (2 hands)": round 6, a rifle braced at the right shoulder (block-out L6-B-LG; L6-N-LG and L6-P-LG held it low; L5-N-LG1, an edit of L5-N-LG, fires from the shoulder) and the sword form with the rifle put away (L3-N-LC9 at the hip, L3-N-LC11 the same with L5-N-LG1's rifle, L3-N-LC10 on the back, rejected: its muzzle rises past the shoulder, the Slinger's tell). My pair L3-N-LC11 + L5-N-LG1; the user liked it (2026-12-16) and asked for L6-N-LG's gun, the sabre higher at the hip, the tail starting lower, and the eyes glowing alike in both forms. Round 7 (Pro edits in steps, prompts_col7e): L3-N-LC18 + L5-N-LG5; the user: "this looks better", but the tail in its original shape, a little shorter, and the gun holstered as in L3-N-LC5. Round 8 (prompts_col8e): L3-N-LC27 + L5-N-LG7; the user: "This is good but now the guns look different. I'd like the gun he's holding to be holstered in that manner. Otherwise this is good and we can move onto the slinger". Round 9: L3-N-LC28 holsters L5-N-LG7's gun. **Concept chosen by the user 2026-12-16: L3-N-LC28 (sword form) + L5-N-LG7 (rifle form)**, previews saved (previews/legionnaire/concept.jpg, concept_rifle.jpg). Next: the brief and the 3D model, after the pipeline slice. A0004 asks the Designer to record the species look and the helmet. Page: https://claude.ai/artifact/1SnsXxrS6dLruT3JMW4CSw |
| Slinger (Missile / Rifle) | HeavyInfantry | colonists/units/slinger_missile.md, slinger_rifle.md | ⌀41 su | concept | | Legionnaire-like armour, over-the-shoulder missile launcher protruding past the shoulder opposite the rifle hand (the main tell); the Legionnaire's bulky rifle (0721, 0722). Study 0005 Colonists round 10 (2026-12-16; `figures_col10.py`, prompts_col10/, edits prompts_col10e/): block-outs of both forms (a three-tube pod over the left shoulder, steep and lit in the missile form, lower and dark in the rifle form); my pair L10-P-SM3 (painted over the block-out, then given the rifle form's launcher and the Legionnaire's colours and eyes) + L5-N-LG10 (L5-N-LG7 with the launcher added and the sabre taken away); the user: "I like the idea but let's make it a bit less boxy" ("a giant boombox"), stowed pointing up with a handle near the shoulder, pulled by the handle to aim. Round 11 (`figures_col11.py`, prompts_col11e/, frame lowered 96 px by `render.py --lift 8`): a slim round tube on a hinge; my pair L10-P-SM6 (raised, aimed up, hand on the handle) + L5-N-LG18 (upright); the user: "a bit more interesting geometrically than just a cylinder. Maybe there's the launch portion and the anti-matter generation portion". Round 12 (`figures_col12.py`, prompts_col12e/ by Pro, prompts_col12n/ by Nano Banana 2): a launch section of three slim barrels bundled side by side over a violet-glowing generator at the hinge end, in three shapes, each as a pair: the orb L10-P-SM15 + L5-N-LG29, the ring SM17 + LG30, the cage SM13 + LG23 (my pick). The user chose the cage on 2026-12-16 ("I like the cage. The orb looks like it would be rather uncomfortable"), then asked for the pair to match: the band as on the upright one, just behind the mouths; the launcher bt_1's size ("It should be bt_1 sized"), its cage behind the back when stowed ("it's ok if we only see the barrel sticking out with a grip"); the grip a constant distance from the end of the barrel. Round 13 (`figures_col13.py`, `composite_col13.py`, prompts_col12n/ and prompts_col13e/): raised L10-P-SM19 (SM13 with the band moved and the tail restored); upright L5-N-LG43, our Blender render of the launcher set into LG23 behind the head and shoulder and its surface repainted by Nano Banana 2 (the image models moved it to the gun shoulder 8 times out of 8). Pair L10-P-SM19 + L5-N-LG43: "Otherwise its very good", but the grips differed in colour and in distance from the band; the user liked the upright one's dark grip and slimmer barrels, and the figures differ a little ("not a huge issue"). Round 14 (`grip_col14.py`, prompts_col14e/): raised L10-P-SM24 (NB2: grip dark, barrels slimmer, by way of SM21); upright L5-N-LG44 (LG43's grip moved 13 px down the barrels by hand). Pair L10-P-SM24 + L5-N-LG44. Seen beside the Legionnaire (page https://claude.ai/artifact/QnJv4Zfsy6pibCQ25ChECa), the user asked for the Legionnaire's eye glow and leg plating and one launcher handle in both forms. Round 15 (`normalize_col15.py`, prompts_col15e/): raised L10-P-SM30 (NB2 blue eyes, SM29, visor toned by hand); upright L5-N-LG52 (NB2 gave it the raised grip's shape, LG46; handle moved up 22 px; LG7's legs and visor copied in, the left thigh repainted by NB2, LG50). Pair L10-P-SM30 + L5-N-LG52. The user: the raised one's left leg "still looks kind of weird" (round 15's edit had given his left knee, on the image's right, a bulky pad). Round 16 (`legs_col16.py`): the Legionnaire (Sabre)'s legs, which lie over the raised Slinger's, copied in: L10-P-SM35. Pair L10-P-SM35 + L5-N-LG52. The user: "Just copy the thighs from the legionnaire holding the gun to the slinger holding the gun", and the raised one's left thigh from it too. Round 17 (`thighs_col17.py`): NB2 took the sabre off L5-N-LG7 (L5-N-LG55, within 3-5 levels of LG7 elsewhere); its left thigh into both: L5-N-LG56 (upright; the right thigh was LG7's already) and L10-P-SM36 (raised, round the hand and the holstered gun). Pair L10-P-SM36 + L5-N-LG56, awaiting the user. Page: https://claude.ai/artifact/Wx4Zhqr2iLypCHeTjxmzs5 |
| Psion | HeavyInfantry | colonists/units/psion.md | ⌀41 su | planned | | species look (0718, 0719). Lore (0769): a commando, trained in martial arts, hand-to-hand combat and psionics; follows a code, a little like a samurai's, keen to prove itself. Face uncovered (0770, 0772): the concept should explore both an open-faced helmet (face shows, no hair) and a bare head with dreadlocks, fine tendrils or thick hair. This supersedes A0004's bare-head proposal; A0004's other questions are still open. Weapon (0780): a psionic glaive, a long-hafted blade (the Designer's reading; details not confirmed). |
| Lancer | HoverVehicle, turret ±15° | colonists/units/lancer.md | 48x32 su | planned | | beam. Study 0001 subject |
| Warden | HoverVehicle | colonists/units/warden.md | 64x48 su | planned | | two weapons |
| Shield Battery | TrackedVehicle | colonists/units/shield_battery.md | 64x48 su | planned | | regeneration field |
| Demolisher | TrackedVehicle | colonists/units/demolisher.md | 80x56 su | planned | | energy beam |
| Transporter | HoverCraft | colonists/units/transporter.md | 48x48 su | planned | | one base frame with the Drone and Observer (0723) |
| Observer | HoverCraft | colonists/units/observer.md | 32x32 su | planned | | invisible detector; one base frame with the Drone and Transporter (0723) |
| Talon | Glider, turret ±30° | colonists/units/talon.md | 48x40 su | planned | | |
| Carrier | HoverCraft | colonists/units/carrier.md | 112x112 su | planned | | |
| Beacon | Structure | colonists/economy.md > Beacon | | planned | | Drone deploys into it |
| Egress Node | Structure | colonists/economy.md > Egress Node | | planned | | |
| Alloy Furnace | Structure | colonists/economy.md > Alloy Furnace | | planned | | |
| Essence Refinery | Structure | colonists/economy.md > Essence Refinery | | planned | | |
| Flux Reactor | Structure | colonists/economy.md > Flux Reactor | | planned | | |
| Robo Portal | Structure | colonists/structures/robo_portal.md | 4x4 | planned | | |
| Bio Portal → Heavy Portal → Star Portal | Structure (upgrade line) | colonists/structures/bio_portal.md, heavy_portal.md, star_portal.md | 3x3 | planned | | three stages of one building |
| Exophysics Engine | Structure | colonists/structures/exophysics_engine.md | 3x3 AAAA | planned | | |
| Skysling | Structure, turret | colonists/structures/skysling.md | 2x2 AAAA | planned | | |
| Fusion Core | Structure | colonists/structures/fusion_core.md | 3x3 AAAA | planned | | |
| Plasma Turret | Structure, turret | colonists/structures/plasma_turret.md | 2x2 AAAA | planned | | |
| Relay Array | Structure | colonists/structures/relay_array.md | 2x2 AAAA | planned | | |
| Navigation Spire | Structure | colonists/structures/navigation_spire.md | 2x2 AAAA | planned | | |
| Psionic Amplifier | Structure | colonists/structures/psionic_amplifier.md | 3x3 AAAA | planned | | |
| Structural Analyzer | Structure | colonists/structures/structural_analyzer.md | 3x3 AAAA | planned | | |
| Warp-in | Effect | colonists/economy.md > Warp In | | planned | | buildings warp in onto Beacons |

## Neutral and terrain

| Asset | Kind | Design | Size | Status | Approved | Notes |
|---|---|---|---|---|---|---|
| Space Crystals patch | Neutral object | core/map.md | | planned | | flat tiles only |
| Supply Delivery Station | Neutral object | core/map.md | | planned | | building-like |
| Tile set: Plane | Terrain | core/map.md > DefaultTilePresets | 1x1 | planned | | |
| Tile set: Rugged Terrain | Terrain | core/map.md > DefaultTilePresets | 1x1 | planned | | |
| Tile set: Cliff | Terrain | core/map.md > DefaultTilePresets | 1x1 | planned | | cliff faces |
| Tile set: Mountain | Terrain | core/map.md > DefaultTilePresets | 1x1 | planned | | |
| Tile set: Water | Terrain | core/map.md > DefaultTilePresets | 1x1 | planned | | |
| Slopes | Terrain | core/art_direction.md > Elevation Display | | planned | | shaded by facing |

## Effects (to be listed in full)

Shots, tracers, missiles, lasers (Syndicate: red), beams, explosions (blast radius: Rocketman 32 su, 0735; Grenadier 48 su, 0736), death markers, blast marks, smoke (Cover) and sludge fields, blight, stasis shell, shields, mines, parachutes. To be broken down when the pipeline slice is done.
