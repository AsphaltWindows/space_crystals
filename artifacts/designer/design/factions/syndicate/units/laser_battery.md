# Laser Battery
(user, 2026-11-25) Syndicate laser vehicle running on a **battery**. Treaded. Fires a **red laser** (FullyConnected: instant, cannot miss) at **fairly long range**, **ground only** while mobile. Its turret has **relatively little mobility**. It can **deploy**, becoming an immobile **anti-air** emplacement with a full-rotation turret.

**Lore** (user, 2026-12-24; lore, not its gameplay use):
- A **versatile combat piece** for the Syndicate, and the **mainstay of the Syndicate army**.
- Its laser is **overpowered for its frame**, and suits the Syndicate's **guerrilla tactics**: it fights, then **retreats to recharge**. So it **punches above its weight for its cost and size** in most of the engagements the Syndicate looks to take.
- **Anchoring to the ground** lets it **rotate its laser cannon, extend it and point it into the air** without the vehicle tipping over, so it **doubles as a static anti-air defence**.
- It is **quite slow** and **too bulky for refraction** (it has no Refract: systems/mechanics/refract.md), so it is **vulnerable when ambushed and surrounded**. It **prefers to travel through tunnels** rather than across open territory, and makes use of its **Relay** together with **Prism satellites**.

**Look** (user, 2026-12-24, for the Art Director; **look only**):
- **Cab**: the **same cockpit as the Shadebringer** (enclosed, covered, no canopy: factions/syndicate/units/shadebringer.md > Look), but on **treads**.
- **Behind the cab**, where the Shadebringer has its chemical canisters, a **rotating piece**, **elevated**, carrying the **long, heavy laser cannon**, which **extends forwards over the cockpit**, a bit like a **fire truck with its ladder**. It **does not stick out past the nose** (user, 2026-12-24): the whole vehicle stays within its Silhouette.
- **Mobile**: the rotating piece **turns only a little** (the cannon is long and heavy: its narrow 30° arc), the cannon lying forward over the cab.
- **Deployed**: it **anchors into the ground**, and can then **raise the cannon's angle** (pointing it into the sky) and **rotate it fully**.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - TrackedVehicle (exits only through Tier 2+ Tunnels)
## Produced at - Vehicle Assembly
## TechPrerequisite - player owns at least one **Optics Lab** (user, 2026-11-25)
## Groupable - true (assumed)

## Battery
- The Laser Battery has a **battery charge** that is **always charging** at its charge rate, attacking or not (user, 2026-11-25).
- **A normal surge draws twice what charges in one surge interval**, so while attacking with charge left the battery drains at a net **1× the charge rate**. Resting refills it.
- **Empty battery** (user, 2026-11-25): it keeps firing **just as often**, but each surge uses only what charged since the last one (half a normal surge's charge), so by the ^(2/3) rule it deals about **63%** ((½)^(2/3)) of a normal surge's damage. An exhausted Laser Battery still fights at about two-thirds strength.
- More generally, a surge uses the normal surge charge if the battery holds it, otherwise whatever is left; its damage follows the ^(2/3) rule.
- Battery size and charge rate: placeholders below (it charges while switching modes, as assumed).

## Attack: constant beam with surges
- **Animation**: while attacking, a **constant thin red laser** connects the Laser Battery to its target. Periodic **surges** along the beam are what **actually do the damage**.
- **Damage per surge** is proportional to the **charge used^(2/3)** (the square of the cube root of the charge spent on that surge). Spending charge in many small surges deals more total damage than spending the same charge in one big surge, so big surges trade efficiency for burst.
- AttackType: FullyConnected (cannot miss)
- TargetDomain: Ground (mobile); Air (deployed, below)
- TargetType: SingleTarget (assumed)
- Range: fairly long (user, 2026-11-25); since 2026-12-24 **6 grid units mobile** and **7 deployed** (stats below)
- **Each surge is one attack of the normal cycle** (user, 2026-11-28; Q0201; systems/combat.md > Aiming): **Aim + Firing + Cooldown + Reload = the surge interval**. The Battery **aims before every surge**, the aim being **part of the delay between surges**, not added to it; the aim is kept **very short**. The beam stays drawn between surges while the target is held.
- **A new target is aimed at** like any other attack (Q0201): its first surge comes one normal cycle after the last surge at the old target (the aim is inside that cycle), plus any turret turn needed.
- **Starts full** (user, 2026-11-28; Q0201): a newly produced Laser Battery's battery is at capacity.
- **Base damage** (user, 2026-12-14): the damage of a **normal surge** (one with sufficient power, using the normal surge charge). It is the Battery's Damage stat and what Laser Weapons upgrades. Any other surge (an empty-battery surge, Amplify) deals base damage × (charge used ÷ normal surge charge)^(2/3) (the ^(2/3) rule above), so it follows the upgraded base damage (designer reading).
- Surge interval, charge per surge, base damage, range, aiming time: placeholders below.

## Amplify (ability)
Converts the **entire remaining battery** into the **next surge**. A single big hit for burst damage, at the cost of efficiency (per the ^(2/3) rule) and of an empty battery afterwards.

**The trade is a tuning dial** (user, 2026-11-25: a reasonable trade; its size depends on the numbers). If a full battery holds N normal surges, an Amplified full battery deals N^(2/3) normal surges' worth of damage instead of N, i.e. N^(−1/3) of the total: N = 4 → ~63%, N = 8 → 50%, N = 27 → ~33%. So the share of the battery a normal surge uses sets how costly Amplify is; choose it in the numbers pass.
- Hotkey, use while deployed, queueing: placeholders below (to confirm).

## TurretAttributes (mobile):
- TurnAngle: **narrow arc** (user, 2026-11-25): it can only aim within a cone ahead of the hull, so the tank must roughly face its target (like the Assault Bike). Placeholder below.

## Deploy (ability)
- **Deployed**: **cannot move**. The turret gets **360° rotation**. It can **only target air units** (no ground targets while deployed).
- **Relay** (ability, deployed only; user, 2026-11-25; renamed from "Refract"): the deployed Laser Battery reflects its beam through the player's **Prisms** to hit far-off **ground or air** targets. See **Relay** below.
- **Uses Unit Modes, Deploy archetype** (systems/mechanics/modes.md; user, 2026-11-25: "works like the GDO Artillery Rig"): deploying and undeploying take time, during which it can neither move nor attack; it becomes Laser Battery (Deployed) when deploying finishes.
- **Two unit types**: **Laser Battery** and **Laser Battery (Deployed)**, with separate SelectionGroups.
- Deploy/undeploy time: placeholder below.

## Research upgrades
(user, 2026-12-14) Optics Lab (factions/syndicate/structures/optics_lab.md > Research): **Laser Weapons** raises its base damage (Upgrades per level, in the stats); **High-Density Batteries**: battery capacity +20 (100 → 120); **Precision Collimators**: **Prism-to-Prism** link range +1 grid unit (8 → 9).

## Relay (ability, deployed only)
(user, 2026-11-25) Only a **deployed** Laser Battery can relay; no other laser uses Prisms.

**Giving the order**
1. With deployed Laser Batteries selected, choose **Relay**. This **highlights every Prism they can relay to**: each Prism **in range of the Batteries themselves** (their deployed anti-air weapon's Range; below), plus every Prism connected to one of those by a **contiguous chain** of Prisms.
2. Click one of the highlighted Prisms: the **target Prism**.

**The relay**
- Each selected Battery **locks onto its nearest Prism that leads to the target Prism** (user, 2026-11-28; Q0205: a nearer Prism that isn't on a chain to the target is passed over) with its normal thin beam.
- **Battery to Prism = the deployed weapon's Range** (user, 2026-12-14; replaces a separate Battery-to-Prism range): a deployed Battery can relay to a Prism within its **anti-air weapon's Range**, measured **as that weapon's range** (edge to edge: systems/combat.md; designer reading), so anything that changes that Range changes this link.
- **Prism to Prism is measured centre to centre** (user, 2026-11-28; Q0205), one number per link whatever the sizes.
- The beams are **reflected as one beam** along the chain of Prisms to the target Prism.
- The target Prism becomes **armed**. It **targets enemies in its own range at will**, ground or air, like an attacking unit.
- **Several Batteries** can feed the same relay.

**Firing**
- The armed Prism attacks at roughly the **Batteries' own attack frequency**. Each surge **discharges the Batteries as normal** (Battery).
- **Animation**, at every link:
  - surges do the damage;
  - between surges, the thin, harmless (0 damage) beam stays visible along the whole path: Battery → Prism(s) → the armed Prism → its current target.

**While relaying**
- The Batteries are **locked in**: they do nothing else.
- Their commands are:
  - **Stop Relaying** (button label **"Cancel"**, user, 2026-11-29; Q0227, replacing "End Relay", which doesn't fit a 6-character button; the hint and controls docs give the full name);
  - **Relay**, which picks another target Prism;
  - **Amplify**: available while relaying **if the target Prism has an active target**. Every selected Battery spends its **entire battery** on the next surge (Amplify).

**Every selected Battery must reach the chain** (user, 2026-11-25): the selected deployed Batteries act as one group, so **each** of them must have at least one Prism in its own range. If any doesn't, **no relay targets are highlighted**. Highlighted targets are the Prisms reachable from **every** selected Battery (designer's reading).

**Sight** (user, 2026-11-25): the armed Prism can attack **anything the player sees** within its range (any own vision, not only its own).

**Directing the armed Prism** (user, 2026-11-25): besides auto-targeting, the player can **select the armed Prism and give it a specific target** (Attack).

**Several Batteries add up** (user, 2026-11-25): each surge of the armed Prism deals the **sum** of each relaying Battery's own surge damage (each computed from its own charge by the ^(2/3) rule). Four Batteries deal four times one Battery's damage.

**Chain breaks** (user, 2026-11-25; rerouting added 2026-12-07): if the chain breaks (a Prism on it is destroyed, a link goes out of range, or a link Prism is put in stasis), the Batteries **automatically take an alternative path** to the same target Prism if one exists (each re-locks onto its nearest Prism leading to the target); only with **no alternative path** do they **stop relaying automatically** and go back to ordinary deployed behavior. If the **target Prism** itself is destroyed or put in stasis, the relay stops.

**A Prism in stasis** (user, 2026-12-07; Q0243; Colonists Stasis Shield, factions/colonists/units/shield_battery.md: nothing can affect a unit in stasis, so a frozen Prism reflects nothing):
- **The target Prism** put in stasis: the relay is **cancelled** (the Batteries stop relaying, as at a chain break; nothing resumes when the stasis ends).
- **A Prism in the chain** put in stasis: the Batteries **automatically take an alternative path** to the same target Prism, through Prisms not in stasis, if one exists (each Battery re-locks onto its nearest Prism leading to the target, as when the order was given). With **no alternative path**, the relay is **cancelled**.
- (Same rerouting as Chain breaks, above. Designer readings: a Prism in stasis is never part of a path, so it isn't highlighted as a target or link while frozen; the relay **keeps** an alternative path after the stasis ends, it doesn't switch back; with several Batteries, a Battery that has no path left stops relaying while the others carry on.)

Ranges (placeholders below):
- link range between Prisms (Battery to Prism is the deployed weapon's Range);

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette **128x80 su** (length x width; user, 2026-12-24; was 64x44; a rectangle (designer reading); area ×17.9 a light infantry unit for the FullArmor rule; **80 su wide, it doesn't fit one-tile gaps** ("won't fit into a single grid", user) and needs the wider Tier 2 Tunnel paths: factions/syndicate/tunnels.md > Look by tier); MaxHP **250** (user, 2026-12-24; was 220: a centred Artillery Rig shell does about 247 to it after armour, designer arithmetic, so it survives one barely); PointArmor **1** (user, 2026-12-24; was 3), FullArmor **about 17.9** (by the area rule); SightRange **7 grid units** (user, 2026-12-24: kept); TunnelSpaceCost **3** (user, 2026-12-24: kept).
- SpeedTurnRadiusMovement: MaxSpeed **160 su/s** (kept in the revision, 2026-12-24; user, 2026-12-24, treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 4.5 su/frame at 16 fps, 72 su/s; the other movement values here are still the old per-frame ones at 16 fps); Acceleration **160 su/s²** (top speed in **1.0 s**: lighter than the Artillery Rig's 1.5 s); Deceleration **320 su/s²** (stops in **0.5 s**) (designer's proposals, accepted by the user, 2026-12-24; were 0.4 and 1 su/frame² at 16 fps); **treads 16 su wide each**, flush with the sides, so **TrackWidth 64 su** (user, 2026-12-24; was 33): under law F (systems/units.md > SpeedTurnRadiusMovement) it **spins at about 143° per second** when stopped (Length ÷ TrackWidth = 2.0), about 72° per second at half speed, none at full speed; ReverseMaxSpeed **160 su/s**, equal to MaxSpeed (user, 2026-12-24: the treaded default kept after review; it can back away at full speed while firing forward through its narrow arc, limited by its battery; was 2.25 su/frame at 16 fps, 36 su/s).
- Turret: mobile TurnAngle **30°** total (user, 2026-12-24: kept); deployed 360°; TurnRate **120° per second mobile** (user, 2026-12-24: "quite a bit faster"), **180° per second deployed** (user, 2026-12-24; a full circle in 2 s, tracking aircraft) (was 6°/frame at 16 fps, 96° per second, in both modes).
- **Battery** (capacity, charge rate and the 1 s surge interval kept by the user, 2026-12-24: about 20 s of full-power surges, 18 per second, then 11.3 per second empty): capacity **100** (**120** with High-Density Batteries, user 2026-12-14); charge rate **5 per second** (it charges in every mode, including while switching, as assumed); surge interval **16 frames** (1 s); a normal surge uses **10** (twice one interval's charge).
- **Base damage 18** (user, 2026-12-24; a normal surge, using **10** charge; was 18.6 = 4 × 10^(2/3)): by the ^(2/3) rule (designer arithmetic) an empty-battery surge (5) about **11.3**; Amplify from full (100) about **83.6** (about 94.4 from 120 with High-Density Batteries).
- **Upgrades per level** (designer placeholders, 2026-12-14): **+3 base damage** (Laser Weapons; user, 2026-12-24, was +2; a normal surge 18 → 21 / 24 / 27; factions/syndicate/structures/optics_lab.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Armored Chassis; both modes) (factions/syndicate/structures/forge.md > Research).
- Range: **mobile 6 grid units**, **deployed (anti-air) 7 grid units** (user, 2026-12-24; was 8 in both modes; mobile briefly 5, raised to 6 because range is measured from its centre and its nose is 1 grid unit ahead of it, so 6 reaches about 5 past its nose; the Twister has 6); **attack cycle = surge interval, 1 s**: **Aim 0.125 s** (very short, user Q0201), **Firing 0.125 s, Cooldown 0.125 s, Reload 0.625 s** (designer's phase split, kept by the user, 2026-12-24; was written in frames at 16 fps).
- **Deploy and undeploy: 1.5 s** each (user, 2026-12-24: shorter than the Artillery Rig's 3 s; was 48 frames at 16 fps, 3 s).
- **Relay**: Battery to Prism = the deployed weapon's Range (**7 grid units**, user 2026-12-24, was 8; from the Battery's centre to the Prism's edge, as weapon Range); Prism-to-Prism link range 8 grid units (**9** with Precision Collimators, user 2026-12-14); an armed Prism's attack Range 6 grid units.
- **Keys** (user, 2026-11-29; Q0209): **C: Relay** and **V: Stop Relaying** (label "Cancel"), on the deployed Battery's panel beside **F: Amplify**.
- **Amplify** (hotkey **F**): pressing it **marks the next attack**: the next surge uses the entire battery (user, 2026-11-27). Usable mobile and deployed; not queueable.
- Cost: Vehicle Assembly, **250 Space Crystals, 25 s** (user, 2026-12-24; was 200 Space Crystals, 400 frames at 16 fps = 25 s).
