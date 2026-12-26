# Transporter

(Named by the user, 2026-12-03.)

(user, 2026-12-03) The Colonists' **transport**, which works differently from the other factions' carriers: a **hovering aircraft** with **no cargo capacity**. Instead it has **energy** and a **Transport** ability that **teleports one of the player's units, from anywhere on the map, to itself**, one unit at a time. The energy cost grows with the unit's size in Beacon Capacity.


**Common base frame** (user, 2026-12-16): the **Drone**, the **Observer** and the **Transporter** share **a common base frame** (one family of Colonists machines; factions/colonists/units/drone.md, observer.md, transporter.md). **The octahedron is that frame** (user, 2026-12-25): all three are built on the Drone's **octahedral base** (factions/colonists/units/drone.md > Look), each with its own fittings.

**Lore** (user, 2026-12-25; lore, not its gameplay use): the same frame, used to **facilitate local unit relocation**: moving units **within the same combat zone** (the same map), powered by its energy generator. (Units arrive from the homeworld through portals; the Transporter only moves them around on the planet.)

**Look** (user, 2026-12-25, for the Art Director; **look only**):
- The Drone's **octahedral frame**, hovering in the air (it is a hovering aircraft), **corner first** like the Drone (one corner of the octahedron is its nose; user, 2026-12-25).
- **Around the frame, an energy generator** (designer reading: the generator surrounds the octahedron), which powers its Transport.

## Entity Type - Unit
## Faction - Colonists
## Produced at - Robo Portal (a machine, like the Drone and the Observer)
## Unit Prerequisite - player owns at least one **Relay Array** (user, 2026-12-03) and at least one **Fusion Core** (user, 2026-12-25)
## Domain - Air
## UnitBase - HoverCraft (user: a hover aircraft)
## TurretAttributes - None
## AttackAttributes - None (unarmed)
## Carrying - none (no capacity; it is not a carrier: systems/mechanics/carrying.md doesn't apply)

## Energy
Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): an energy pool; **Transport** is a **Targeted unit cast**. Not Groupable (one cast spends one Transporter's energy).

## Transport
(user, 2026-12-03)
- **Targeting**: with the Transporter selected, press Transport, then **left-click one of your own units**, on the main map or on the minimap (on the minimap: the nearest valid unit whose mark the click touches; systems/controls/hud.md > Minimap; Q0237). **Any kind of unit** is a valid target (infantry, Drones, vehicles, aircraft, Observers, other Transporters). Transporters may transport **each other**, so two can leapfrog across the map (50 energy per hop): accepted (user, 2026-12-03).
  - Not valid (designer reading): the Transporter itself; a unit that is already being transported; a unit in **stasis** (user, 2026-12-06; systems/mechanics/stasis.md); a Drone deploying into a Beacon (while transforming it can only Cancel: factions/colonists/economy.md > Beacon Deployment). An invalid click gets the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command).
- **Cost**: **25 energy × the target's BeaconCapacityCost** (user), **paid when cast** (designer reading). E.g. a Drone or Observer 25; a Slinger (either form), Lancer or Transporter 50. Not enough energy for that unit: refused with the unavailable-command feedback.
- **Delay**: a short delay before the unit vanishes, **shorter than 2–3 seconds** (user; placeholder **1 s = 16 frames**).
  - The target is **frozen** for the delay (user): it can't move, turn or attack. Its current orders end at the cast (designer reading: an attack sequence under way is abandoned, as on a cancel). **Orders given to it during the delay are held** and carried out on arrival (designer reading, as for falling passengers: systems/mechanics/carrying.md > Paradrop).
  - **What the freeze doesn't stop** (user, 2026-12-07; Q0234): it stops moving, turning and attacking only. A **Weapon Conversion** already under way **finishes** during the delay (factions/colonists/units/weapon_conversion.md), and **weapon reloads keep running** (the unit is not in stasis). A Stasis Shield cast on it during the delay is refused (systems/mechanics/stasis.md); if the **Transporter** is put in stasis, the unit still arrives at the frozen Transporter when its delay ends.
  - It **shimmers** where it stands, seen by every player who sees it (designer reading). It can still be damaged and killed.
- **Cast source**: CastArc **360°** (energy_and_effects.md > Cast source): it never turns to cast.
- **The Transporter is not blocked** (user): Transport has no range, so it is always cast at once, **like a turret**, and the Transporter keeps its current orders (Q0235; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders). It keeps moving and acting during the delay, and may cast Transport again (designer reading), each cast paid on its own.
- **Arrival** (user: at the Transporter's position **when the teleport completes**, following it if it moved):
  - An **aircraft** appears in the air right beside the Transporter.
  - A **ground unit** appears on the ground **below** the Transporter; if that ground isn't walkable for it or is occupied, the **nearest free walkable spot** (designer reading, as a Paradrop landing spot).
  - It arrives **idle** (or carrying out orders held during the delay).
- **Interrupted** (designer reading): if the **Transporter is destroyed** during the delay, the transport fails, the unit stays where it is (unfrozen, idle) and the energy is lost. If the **target dies**, the transport simply ends.
- **Shift-queueable** (user, 2026-12-03; replaces the designer reading "not queueable"): Shift + Transport + click adds a Transport step to the Transporter's order queue (systems/mechanics/energy_and_effects.md > Queueing). When its turn comes it casts at once if it has enough energy and the target is still valid, **paying then**; otherwise the step is dropped with the refusal feedback. Since casting doesn't block the Transporter, several queued Transports in a row are cast one after another without waiting for each delay (e.g. Shift-queue Move, Transport A, Transport B, Move: it flies to the point, pulls A and B, and flies on while they arrive where it is at completion).

**Placeholder stats** (designer, 2026-12-03, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): no weapon; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Spaceframes; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **48x48 su, turned 45° to its facing: a corner points forward**, as the Drone's and Observer's (user, 2026-12-25: corner first; size kept at 48 × 48, larger than theirs, with the generator around the frame; about 68 su across travelling straight); **SeparationRadius 56 su** (Silhouette side + 8 su); MaxHP **50** (user, 2026-12-25; was 60); MaxShields **10** (user, 2026-12-25; was 40); PointArmor 0, FullArmor 0; SightRange **8 grid units**; **Groupable false**; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HoverCraft]: top speed **160 su/s**, slower than the Drone's and Observer's 192 (user, 2026-12-25), with **basically the same floatiness** (user): the Drone's **DragRatio 2.4 per second** and its 3 : 1 forward-to-sideways thrust, scaled to the lower speed (designer arithmetic): ForwardAcceleration **288 su/s²**, OmniDirectionalAcceleration **96 su/s²** ((288 + 96) / 2.4 = 160); about 90% of top speed in about 1 s, coasting to a near stop in about 1 s, as the Drone; TurnRate **360° per second**, half the Drone's (user, 2026-12-25; a half-turn in 0.5 s) (were 0.6 and 0.2 su/frame², 0.1 per frame and 12°/frame at 16 fps: top speed 128 su/s, 192° per second).
- **Low-Latency Control** (Relay Array one-off, user 2026-12-14): +20% top speed and acceleration (factions/colonists/structures/relay_array.md > Research).
- Energy: **MaxEnergy 200** (**250** with **Power Cells**, Fusion Core one-off, user 2026-12-14); starts at **50**; regenerates **0.75 per second** (**0.9375** with Power Cells (user, 2026-12-16: max-energy upgrades raise regeneration by the same 25%: systems/mechanics/energy_and_effects.md > Energy pools)) (a full pool moves 8 Beacon Capacity of units, e.g. 4 Lancers or 8 Drones; 25 energy refills in about 33 s).
- Transport delay **16 frames (1 s)**.
- Cost: Robo Portal, **50 Space Crystals + 100 Essence** (user, 2026-12-25; briefly 75 + 50 Essence, the designer's proposal; was 125 Space Crystals), 400 frames (25 s); hotkey **E** (greyed until both a Relay Array and a Fusion Core stand, as the Shield Battery's two prerequisites).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, E Hold Position, S Patrol, X Stop), plus **F: Transport** (then left-click an own unit; right-click or Escape cancels the targeting). Right-click: Move (Follow on a unit).
