# Prism
(user, 2026-11-25; named by the user) The Syndicate's **satellite**: an unmanned orbital unit whose function, **for now, is only laser relay**: deployed Laser Batteries reflect their beams through it (one or more Batteries; Prisms can be chained), and the target Prism of a relay becomes **armed**, attacking ground or air enemies in its range (Laser Battery > Relay).

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HoverCraft (Air domain; factions/syndicate/structures/aerospace_assembly.md)
## Produced at - Aerospace Assembly
## TechPrerequisite - player owns at least one **Orbital Command** (user, 2026-11-25)
## Manned - no (no Null Chamber buff, Insight)

## Launch
It leaves the network through a Tier 3 Tunnel's **air exit**, **launched like a rocket straight up**, and **transforms in the air into its orbital form** (user, 2026-11-25). It **can be shot down while launching and unfolding** (user, 2026-11-25).

## One way only
It is the **only unit that can't get back into the Tunnel Network** (user, 2026-11-25). Nothing recharges it inside, Vault or otherwise.

## Movement
- **Very slow** by default.
- **Directional thrust**: a few **charges**, each giving a quick burst of displacement in a chosen direction (user, 2026-11-25).
- **Charges never come back** (user, 2026-11-25): once they are spent it only drifts slowly.
- **Reserve Boosters** (Orbital Command one-off; user, 2026-12-14; factions/syndicate/structures/orbital_command.md > Research): **more charges**, for Prisms **created after** it is researched only.

## Sight
It sees through Shadebringer smoke (Shadebringer > Cover).

## Detector
(user, 2026-12-13) The Prism is a **detector** (systems/mechanics/stealth_and_detection.md > Detection): hidden enemy objects inside its **DetectionRadius** become visible and targetable to its owner. **DetectionRadius = its SightRange** (user, 2026-12-14: "sight range and detection range should be the same"; replaces the designer placeholder 5): **6 grid units**, and anything that changes its SightRange changes its DetectionRadius with it: **Wide-Field Optics** (Orbital Command one-off; factions/syndicate/structures/orbital_command.md > Research) raises both (placeholder 6 → 8), for every Prism.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Hardened Fuselages) (factions/syndicate/structures/forge.md > Research).
- Silhouette 40x40 space units; **SeparationRadius 48 su** (designer placeholder, 2026-11-27; Q0181: Silhouette side + 8 su); MaxHP 100; PointArmor 0, FullArmor 0; SightRange 6 grid units; TunnelSpaceCost 2.
- Very slow drift: top speed **1 su/frame**. DragMovement (designer placeholder 2026-11-26, Q0154): ForwardAcceleration 0.05; OmniDirectionalAcceleration 0.05; DragRatio 0.1; TurnRate 4°/frame. The thrust charges below are separate bursts, not part of this.
- **Launch** 32 frames (straight up) and **transform** 32 frames (vulnerable during both).
- **Thrust charges: 3** (**5** with Reserve Boosters, for Prisms made after it); each moves it **3 grid units** over 1 s in a chosen direction.
- Relay ranges: Laser Battery > Placeholder stats (Prism to Prism +1 with the Optics Lab's Precision Collimators).
- Cost: Aerospace Assembly, 250 Space Crystals, 480 frames.
- **Panel** (designer placeholder, 2026-11-26; Q0168): **Q** Move, **R** Thrust, **X** Stop; while **armed** (a relay target, Laser Battery > Relay) also **A** Attack (A is Attack on every unit that can attack).
- **Thrust** (R, targeted; Q0168): left-click a point; the Prism thrusts **toward it**, always the full 3 grid units whatever the distance. Like any command it **queues with Shift** (systems/controls/commands.md), so thrusts can be chained along a path; each uses a charge when it starts. Greyed with no charges left.
- **Queued thrusts can't exceed the charges left** (user, 2026-11-28; Q0198): each thrust given or queued **claims** one remaining charge. Once every charge left is claimed, **R greys out** and further Shift-clicks are refused (unavailable-command feedback). A charge is still **spent only when its thrust starts**; a queued thrust that is cancelled (a new order without Shift, Stop) releases its claim.
- **A burst can't be stopped** (user, 2026-11-28; Q0200): once started it carries the Prism its full 3 GU. Orders given during a burst (Move, Stop) steer only the slow drift underneath it; a new thrust, queued or not, **waits for the burst to end** before it starts and spends its charge.
- **A thrust aimed at the Prism's own position** (no direction) is **refused** with the unavailable-command feedback, and **no charge is spent or claimed** (user, 2026-11-28; Q0200).
- **Orders during launch and unfolding** (Q0168): **held**, as in the vehicle deploy model (factions/gdo/units/artillery_rig.md): the last order given during the 4 s is carried out once it has unfolded.
