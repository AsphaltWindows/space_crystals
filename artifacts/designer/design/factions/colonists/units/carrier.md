# Carrier

(Named by the user, 2026-12-12: "Carrier", plainly; a roost/bird name was considered and set aside, since the Talon shouldn't necessarily read as a bird.)

(user, 2026-12-12) The Colonists' first **large aircraft**: an **unarmed hovering support ship for Talons**. It holds up to **6 Talons**, which can **enter** it in the field or be **sent straight into it from the Star Portal** by setting the portal's rally point on it. Aboard, they are **repaired** and **charged** with a shield Overcharge they gain when they leave. The **Launch Talons** ability sends them all out at a target. It also gives own air units nearby faster shield regeneration.

**Role** (user): support for Talons. A forward base for the Colonists' air force: reinforcements arrive at the front from home, damaged Talons dock to be repaired, and every sortie leaves charged.

## Entity Type - Unit
## Faction - Colonists
## Produced at - Star Portal (confirms the Star Portal as the producer of large aircraft: factions/colonists/structures/star_portal.md)
## Unit Prerequisite - player owns at least one **Navigation Spire** (factions/colonists/structures/navigation_spire.md: large flying units)
## Domain - Air
## UnitBase - HoverCraft (user, 2026-12-12: hovering; it can stop in place and turn on the spot)
## TurretAttributes - None
## AttackAttributes - None (user, 2026-12-12: unarmed)

## Carrying Talons
Uses **Carrying Units, Hangar carrier** (systems/mechanics/carrying.md > Hangar carrier).
- **Capacity 6** (user). **Who can board: Talons only** (user: "talons should be able to enter"; other aircraft: designer reading, none for now).
- **Entering** (user): right-click the Carrier (or Enter) with Talons selected; they fly to it and board on reaching it, in the air, with no landing (designer reading). The Carrier has no Load input of its own (designer reading).
- **Full** (user, 2026-12-12, for rallied Talons; designer reading for every Enter): a Talon that can't board because the Carrier is full **follows it** and **boards as soon as a place is free**.
- **The only way out is Launch Talons** (below; designer reading): no Unload All.
- Passengers keep counting against Beacon Capacity (as every carrier).

## Rally into the Carrier
(user, 2026-12-12) A **Star Portal whose rally point is on a Carrier** sends each Talon it completes **straight inside the Carrier**, from any distance, without crossing the map.
- **Why it works this way** (user, 2026-12-12): it follows from **how Colonists portals work**: a portal **transports** units rather than building them (factions/colonists/structures/README.md > Portals), so it can deliver a Talon into a Carrier as well as out of its own doorway. It is **not a general rally rule**: a rally point on any other carrier just gives the new unit its default right-click on it (e.g. Enter: it travels there and boards; systems/controls/interface.md > What a rally point makes a new unit do). The Syndicate's rally on a Tunnel looks similar but follows from how its Tunnel Network works (factions/syndicate/structures/README.md > Rally Point Behavior); the two are separate rules.
- **Carrier full** (user, option a): the Talon comes out of the **portal** as normal and, with the Carrier as its rally target, **flies to it** and boards once there's room (Carrying Talons > Full, above).
- **Carrier in stasis** (designer reading): nothing can board it, so the Talon comes out at the portal as if the Carrier were full.
- A **Carrier that is destroyed** clears the rally points set on it (as any own object that no longer exists: interface.md).
- A **Bio or Heavy Portal** rallied on a Carrier: its units can't board, so they get their usual right-click on it (follow) (designer reading). Only Star Portal Talons are delivered inside.

## Service aboard
(user, 2026-12-12) Talons aboard are served **one at a time** by two independent services that **run at the same time** (user). Both are **free**, limited only by time.
- **Independent picks** (user, 2026-12-13; Q0256, option a): each service picks its Talon by its own rule (below), and **both may serve the same Talon** at once: e.g. a lone damaged Talon aboard is repaired and charged together. Usually they serve different Talons, since charging prefers Talons already at full HP.

### Repair
- One Talon at a time is repaired (HP), **the damaged Talon that entered first** (user), until it is at full HP; then the next damaged one in entry order.

### Charging
- One Talon at a time is **charged** (user): once its charge time is done, it is **Charged**: it will **gain Overcharge when it leaves the Carrier** (user, 2026-12-12: the Overcharge buff itself appears only on exit).
- **Which Talon** (user): among Talons **not yet Charged**, first those at **full HP**, earliest entry first; then the others, earliest entry first. A charge under way runs to completion even if a higher-priority Talon enters meanwhile (designer reading). A Talon that leaves mid-charge loses that progress (designer reading).
- **On leaving** (launched, or thrown out when the Carrier is destroyed; designer reading for the latter), a Charged Talon gets the **Overcharge** timed effect, **the same buff as the Shield Battery's** (user: +MaxShields and Shields, natural regeneration up to the raised maximum; factions/colonists/units/shield_battery.md > Overcharge), with its **full duration starting then**.
- **A Talon that enters already overcharged** (user): its Overcharge keeps running and **expires normally** while aboard; it is charged like any other Talon. Leaving Charged while still overcharged, the new Overcharge is a recast: the duration restarts and it gains Shields again up to the raised maximum; it doesn't stack (energy_and_effects.md > Timed effects).
- **Shown** (designer reading, HUD pass): passengers can't be selected, so the Carrier's passenger pips (shown to its owner) show each Talon's health and whether it is **Charged** (user's name for the mark).

## Launch Talons
(user, 2026-12-12) A **targeted** ability (hotkey **F**, then left-click):
- On an **enemy**: the launched Talons **Attack** it. On a **location** (or anything else): they **Attack-move** there (user).
- **Every Talon aboard is launched** (user, option a), in a **quick stream**, one after another (placeholder interval below). Each comes out at the Carrier, already flying, with the order.
- **Only the Talons aboard when the launch starts** (user, 2026-12-13; Q0254): a Talon that boards during the stream (a follower taking a freed place, or one the Star Portal delivers) **stays aboard** for the next launch.
- **The enemy target gone mid-stream** (user, 2026-12-13; Q0254, revised the same day): if it dies or leaves the player's sight before every Talon is out, **the launch stops**: the Talons not yet out **stay aboard** (still repaired and charged; a Charged Talon keeps its charge for a later launch). Talons already out keep their Attack order, which ends by its usual rules (target lost from vision). Same idea as a rally point on an enemy unit, which is reset when the unit dies or leaves sight (systems/controls/interface.md > Rally points on enemy objects).
- **An enemy structure remembered in the fog** (user, 2026-12-13; Q0255, option a): a valid target, as for a rally point on an enemy structure (kept, remembered). The Talons **Attack** it, flying to where it is remembered. The launch stops for it only when it is **destroyed** or the player **sees its place without it**; being out of sight doesn't stop it. (An enemy **unit** stops the launch when it dies or leaves sight, above.)
- Refused with the unavailable-command feedback when the Carrier is empty (designer reading). Shift-queueable, as every unit ability (systems/mechanics/energy_and_effects.md > Queueing).
- Groupable true: Launch Talons goes to every selected Carrier, each launching its own Talons (systems/controls/selection.md > No smart-casting; designer reading).

## Shield Regeneration Aura
(user, 2026-12-12) Uses **Shield Regeneration Aura** (systems/mechanics/shield_regeneration_aura.md): passive, free, no stacking (one bonus at most, also with a Shield Battery's), nothing while the Carrier is in stasis.
- **Who it affects**: own Colonists **air units** (user), the Carrier itself included (designer reading). Talons **aboard** are not on the map and aren't affected (systems/mechanics/carrying.md > Passengers).
- Bonus and radius: placeholders below.

## Destroyed
(user, 2026-12-12; an exception to systems/mechanics/carrying.md > Carrier destroyed) The Talons aboard **survive**: they are **thrown out**, appearing **idle in the air** where the Carrier was. Charged Talons gain their Overcharge as they leave (designer reading).

## In stasis
(designer reading; systems/mechanics/stasis.md) Repair, charging and the aura **pause**; it can't launch; nothing boards it. The Talons aboard are carried, unaffected.

**Placeholder stats** (designer, 2026-12-12, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): no weapon; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Adaptive Spaceframes; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **112x112 su**; **SeparationRadius 120 su**; MaxHP **600**; MaxShields **400**; PointArmor **2**, FullArmor **2**; SightRange **9 grid units**; **Groupable true**; **BeaconCapacityCost 6**.
- UnitBaseAttributes[HoverCraft]: ForwardAcceleration **0.3 su/frame²**; OmniDirectionalAcceleration **0.1 su/frame²**; DragRatio **0.1 per frame** (top speed **4 su/frame**: slow); TurnRate **4°/frame**.
- **Repair**: **10 HP per second** on the one Talon being repaired (a Talon's 100 HP in 10 s); **15** with **Hangar Fabricators** (Navigation Spire one-off, user 2026-12-14).
- **Charging**: **8 s (128 frames)** per Talon; **5 s (80 frames)** with **Charge Accelerators** (Navigation Spire one-off, user 2026-12-14). Overcharge: the Shield Battery's values (+30 MaxShields and Shields, 25 s: user, 2026-12-24; were +50, 20 s).
- **Launch Talons**: one Talon every **8 frames (0.5 s)**; a full Carrier empties in 3 s.
- **Aura**: radius **6 grid units**; **+2 Shields per second**.
- Cost: Star Portal, **250 Alloys + 150 Flux** (types: user, 2026-12-25, no Space Crystals; amounts: designer's proposal, accepted by the user, 2026-12-25; provisional; was 400 Space Crystals), 960 frames (60 s); hotkey **W** at the Star Portal (greyed "Requires a Navigation Spire" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, E Hold Position, S Patrol, X Stop), plus **F: Launch Talons** (then left-click; right-click or Escape cancels the targeting). Right-click: Move (Follow on a unit).
