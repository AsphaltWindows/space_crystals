# Shadebringer
(user, 2026-11-25) Syndicate **support vehicle**. Wheeled. **No attack and no turret.** Has two **toggleable abilities**, Sludge and Cover, each switched on and off by the player; while one is on, the Shadebringer leaves its effect behind it as it drives.

**Concept** (user, 2026-12-23): a **low-to-the-ground, stealth-oriented combat support vehicle**. It leaves **sludge** or **cover (smoke)** in its wake, and uses **Refract** to **reposition itself** or **make a getaway**.
- **Lore** (user, 2026-12-23; lore, not its gameplay use): the vehicle is for **covering and ensuring getaways** and for **setting up clandestine field operations**.

**Look** (user, 2026-12-23, for the Art Director; **look only**):
- **Low to the ground**, built to be **stealthy**. It must **not look too much like a regular truck**.
- **Wheels**: **2 at the front, 4 at the back** ("maybe").
- **Two large canisters of chemicals**, probably **cylindrical**, mounted **on top of the body** behind the cockpit, on the part that isn't the cab. They **don't show the tank level**.
- **Enclosed cab with no canopy**: the cockpit is covered "like a B-52 bomber's" nose. Designer reading: the cab is part of the body's skin, with small windows set into it rather than a bubble or glass canopy.
- **Effects**: sludge and smoke both come out **near the rear**.
- **Death**: a **satisfying death animation in which the chemicals explode**. It is **animation only** (user, 2026-12-23): no damage, and no sludge or smoke is left behind.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - WheeledVehicle (exits only through Tier 2+ Tunnels)
## Produced at - Vehicle Assembly
## TechPrerequisite - player owns at least one **Vault**
## Groupable - true (assumed)
## AttackAttributes - none
## Uses - **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): Sludge and Cover are **Drain toggles** sharing one tank; their trails are **Ground fields**.

## Sludge (toggle)
While on, the Shadebringer leaves a **trail of sludge** on the ground in its wake. Each patch of sludge lasts **X seconds** and then disappears.
- **Infantry and non-hover vehicles** that step into sludge are **slowed by Y%** for **Z seconds**.
- **Mechs** are slowed like vehicles (user, 2026-11-25).
- **Drill Units** are slowed while on the surface, and unaffected while underground (user, 2026-11-25).
- Not affected: hover units (HoverVehicle, HoverCraft) and air units.
- **Affects everyone** (user, 2026-11-25): enemy, allied and the player's own units alike. The Shadebringer has to be driven so it doesn't trap its own army.
- **The Shadebringer itself** (user, 2026-11-25): the sludge is spread **behind** it, so laying the trail doesn't slow it. But it is **not immune**: if it drives back over sludge (its own or another Shadebringer's), it is slowed like any other vehicle.
- X, Y, Z, trail width, refresh: placeholders below.

## Cover (toggle)
While on, the Shadebringer leaves a **stack/wall of smoke** in its wake. Each piece of smoke **lasts a set number of seconds** (placeholder below) and then clears. The smoke **blocks line of sight into it and behind it** for every unit except **satellites**: it's not possible to see into the smoke, or past it, from the other side.
- This is the **first sight-blocking mechanic** in the game: elsewhere vision is a plain radius (core/vision.md).
- **Units inside the smoke can't see anything** (user, 2026-11-25): a unit standing in smoke provides no vision at all, not even of the smoke around it.
- **Laid clear behind it** (user, 2026-11-29; Q0212): as with the sludge, the smoke is laid **behind** the Shadebringer, far enough back that **its centre is never inside the piece it is laying while it drives**, so a moving Shadebringer laying Cover is **not blinded** by it. Placeholder (designer): each piece is centred **one smoke radius behind its rear edge** (28 + 32 = 60 su behind its centre). **Parked**, it lays where it stands (Trail rules), so it **is** blind then; driving back into its own smoke blinds it too.
- **A unit at the smoke's edge is seen by its tiles** (user, 2026-11-29; Q0212): vision works by tiles (core/vision.md), so a unit whose centre is in smoke but which also stands over a Visible tile outside it **is seen**. (Its own sight follows the centre rule above.)
- **Structures too** (user, 2026-11-25): the smoke blocks **buildings'** sight the same way as units'. Only satellites see through it.
- **Firing from smoke still reveals** (user, 2026-11-26; Q0167): an attacker inside or behind smoke that damages your unit or structure is revealed to you as one in the fog is (core/vision.md > Attacks from outside vision): the reveal isn't sight, so smoke doesn't block it. Smoke hides movement, not firing.
- **Smoke blocks Scan** (user, 2026-11-26; Q0167): a Radar Station's Scan shows nothing **inside** smoke (only satellites see through it). A Scan has no viewpoint, so "behind" the smoke doesn't apply to it: outside the smoke it sees normally.
- Smoke duration and width: placeholders below.

**Where it shows** (user, 2026-11-29; Q0228): over the tiles each player would see but for the smoke (systems/mechanics/energy_and_effects.md > Ground fields), owner included. **Look** (user, 2026-11-29; Q0214): the smoke is a **light, see-through haze** (its owner can still see their own units inside it), in a **colour distinct from the Disciple's Shroud cloud** (placeholder: pale grey-white, if the Shroud cloud is not that), drawn over the ground units and under the aircraft, HP bars and effects. Placeholder until the art pass.

## Both at once
(user, 2026-11-25) Sludge and Cover are independent toggles and **can both be on at the same time**: one pass then leaves a trail that both slows and blinds, draining the shared tank **twice as fast** (still double under the per-frame drain: user, 2026-12-23).

## Trail rules
(user, 2026-11-26; Q0159)
- **Laid every frame, near the rear** (user, 2026-12-23): each frame a toggle is on, the Shadebringer lays a fresh piece of its effect behind it, **stretched over the whole distance it moved that frame**, so the trail has **no gaps at any speed**.
- **Standing still lays too**: a Shadebringer with a toggle on that isn't moving keeps laying its effect **where it stands**, refreshing the same spot every frame (and keeps draining). Since sludge and smoke only last a set time, parking to hold a spot is a conscious choice: e.g. a full tank used only for Cover holds one spot of smoke for about 31 s (16 s of tank, then the last smoke's 15 s).
- **In it = its centre is in it**: a unit is in sludge, or inside smoke, when its **centre** is inside the trail, as for Rugged terrain, the Shrine and the First Aid Tent. (Area damage still goes by overlap.)
- **Entering the Tunnel Network switches both toggles off**: it comes out with both off; the player switches them on again.
- **An empty tank switches its toggles off** (as in Charges and recharging): neither stays "on" with nothing left.

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Shadebringer **invisible** for a short time; **using another ability ends it** (user): switching on Sludge or Cover ends Refract, and casting Refract switches off any toggle that is on (user, 2026-12-23: "Refract should cancel the toggles"; refract.md > A toggle already on). So it can't smoke and be invisible at once: it lays its smoke first, then refracts. It costs nothing from the tank. **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Placeholders below.

## Charges and recharging
(user, 2026-11-28; Q0190; replaces "each has its own, separate charge", 2026-11-25) Sludge and Cover draw from **one shared tank**: sludge and smoke are related, and sharing makes the player choose between them. The tank is **recharged only inside the Tunnel Network**, and only while the player owns a **Vault** (this is the Vault's "re-arming" role). Away from the tunnels, a Shadebringer that has emptied its tank can't use either ability until it goes back underground.
- **The tank drains while a toggle is on** (user, 2026-11-25), once per toggle that is on, **by how much it lays** (user, 2026-12-23; replaces a flat rate per second): each frame costs **one grid unit's worth** (the refresh of the spot it stands on) **plus the distance it moved that frame**, so driving costs proportionally more than standing still. Using an ability for a short while costs only a little. When the tank runs **empty**, both abilities switch off and can't be switched back on until it has some charge again.
- Inside the Tunnel Network (with a Vault), the tank **refills gradually**, a partly used one included.
- **A new Shadebringer starts with a full tank** (user, 2026-11-28; Q0190). If one of the two abilities is later gated by a tech, it is gated as an ability (core/tech_and_research.md > Tech Gates); the shared tank is unaffected.
- Tank size, drain, refill, minimum charge: placeholders below. **Pressurized Tanks** (Chemical Plant one-off; user, 2026-12-14; factions/syndicate/structures/chemical_plant.md > Research) enlarges the tank.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14; **kept by the user**, 2026-12-23): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Armored Chassis) (factions/syndicate/structures/forge.md > Research).
- Silhouette **104x60 su** (length x width; user, 2026-12-23; a rectangle (designer reading); area ×10.90 a light infantry unit for the FullArmor rule; fits one-tile gaps with 2 su a side; was 56x40); MaxHP **150** (user, 2026-12-23; was 160); PointArmor **1** (user, 2026-12-23; was 2), FullArmor **about 10.9** (by the area rule: systems/units.md > FullArmor); SightRange **6 grid units** (user, 2026-12-23: kept); TunnelSpaceCost **2** (user, 2026-12-23: kept, as the Assault Bike).
- FixedTurnRadiusMovement (user, 2026-12-23, non-treaded vehicle numbers pass; times are from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: radius 80 su, top speed 128 su/s, reverse 48 su/s):
  - ForwardMaxSpeed **240 su/s** (3.75 grid units per second): "half way between fastest infantry and slowest fast vehicle", i.e. between the Grenadier and Agent's 192 and the Raptor and Seeker's 288.
  - ForwardAcceleration **300 su/s²** (top speed in **0.8 s**, as the Raptor); Deceleration **480 su/s²** (stops from top speed in **0.5 s**) (designer's proposal, accepted).
  - ReverseMaxSpeed **160 su/s** (user); ReverseAcceleration **320 su/s²** (reverse top in **0.5 s**).
  - MinimumTurnRadius **128 su** (2 grid units): "a little bit larger than the Raptor's" (112 su).
- **Sludge**: each patch lasts **X = 10 s**; units are slowed by **Y = 40%** for **Z = 2 s** after leaving it (X, Y and Z kept by the user, 2026-12-23), and the slow **refreshes while they stay in it**; trail width **64 su (1 grid unit)** (user, 2026-12-23: "both should just be 1 grid wide"; was 48 su).
- **Cover**: each piece of smoke lasts **15 s** (user, 2026-12-23; was 12 s); the wall is **64 su (1 grid unit)** wide (user, 2026-12-23: confirmed, as the sludge) and blocks sight at any height except satellites'.
- **Tank** (one, shared; designer placeholder 2026-11-28, keeping the old total): **200** (**250** with Pressurized Tanks, Chemical Plant, user 2026-12-14); **drain** (user, 2026-12-23): **12.5 per second per toggle while parked** (**25 with both on**), i.e. **0.390625 per toggle per grid unit's worth laid** (12.5 ÷ 32 frames); each frame costs 0.390625 × (1 + the distance moved that frame ÷ 64 su) per toggle. Designer arithmetic, from a full tank of 200: **parked**, one toggle **16 s**, both **8 s**; **driving at top speed** (240 su/s, 7.5 su a frame), about **14 per second** per toggle, so one toggle lasts about **14.3 s** and lays about **54 grid units** of trail, both about **7.2 s** and **27 grid units** (with Pressurized Tanks, a quarter more: 20 s / 10 s parked, about 67 / 34 grid units driving). (Was 10 per second per toggle, moving or not.) refills **10 per second** inside the network with a Vault (20 s from empty, as before; kept by the user, 2026-12-23); a toggle can be switched on with **any charge** left (user, 2026-11-27).
- Toggles follow the mode-switch rule (keep orders, not queueable). Hotkeys: **C** Sludge, **F** Cover (user, 2026-12-15; Q0271: Sludge moved from R to C to free R for Refract).
- Cost: Vehicle Assembly, **175 Space Crystals, 20 s** (user, 2026-12-23; was 150 Space Crystals, 320 frames at 16 fps; the designer had suggested 150 and 15 s, as the Assault Bike).
- **Refract** (designer, 2026-12-14): duration **4 s** (user, 2026-12-23: the same for every Refract unit, systems/mechanics/refract.md > Rules; was 5 s, 80 frames at 16 fps); cooldown **30 s**; hotkey **R** (instant) (user, 2026-12-15; Q0271: R on every Refract unit, so it sits in one place and D stays Attack Ground's; placeholder, hotkeys to be redone later).

## ObjectInterfaceState
Move-type commands like a combat unit without an attack, plus the two toggles (C Sludge, F Cover) and **R: Refract** (instant; 2026-12-14) (hotkeys and toggle rule: placeholders below; the Riot Shield/Convert rule, mode switches keep orders and are not queueable, is the likely model).
