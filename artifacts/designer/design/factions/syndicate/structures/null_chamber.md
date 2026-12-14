# Null Chamber

A shielded dome that works like a Faraday cage against imprinting, so crystal-based human enhancement can be done without the risk of an operative's identity being imprinted by consumers nearby (see core/lore.md > Space Crystals > Properties and core/lore.md > Syndicate > Paranoia about imprinting).

Distinct from the Syndicate's physical augmentation: Syndicate infantry are Heavy Infantry because of mechanical exoskeleton-style assistance, which involves no crystals. The Null Chamber is about **consumption**: its effects are subtle and mental (heightened awareness), unlike the Cults' morphological Altar augmentation and unlike Colonists psionics.

## Insight (the Null Chamber exit buff)
(Named by the user, 2026-12-14: **Insight**.) A **timed effect** given by a service on leaving (systems/mechanics/energy_and_effects.md > Timed effects).

**Throughput limits** (user, 2026-11-25, to be designed): the re-buff should probably be **limited**: only so many units buffed at a time (per Null Chamber), and each buff takes time to apply. How that combines with "every unit that exits receives the buff": placeholder below (to confirm).

While the player owns at least one Null Chamber anywhere in the Tunnel Network, every **manned** Syndicate unit that exits the Tunnel Network through any Tunnel receives a temporary buff that wears off over time.
- **Manned units**: all Syndicate units except satellites (infantry, vehicles, and crewed aircraft).
- **Effects**:
  - **Detection** (systems/mechanics/stealth_and_detection.md): the buffed unit is a detector for the buff's duration (radius: placeholder below)
  - **Increased SightRange**: **vision only** (user, 2026-11-27; Q0187): the unit and its owner see farther, but its target scans (idle auto-targeting, AttackMove, Patrol) keep the **unbuffed** SightRange, so a buff never changes how the unit behaves. Together with **detection** (above), the buff is about awareness.
  - **Percentage damage-taken reduction**, applied **before armor**: damage taken = Attack Damage × (1 − reduction) − armor. **Tech gate: Premonition** (user, 2026-12-14; Research, below): until Premonition is researched, Insight gives only detection and sight. Buffs already running gain the reduction the moment Premonition completes (designer reading; core/tech_and_research.md > Shared Rules 1).
  - **Movement speed, infantry only** (user, 2026-12-14). **Tech gate: Urgency** (Research, below): with Urgency, buffed **infantry** (Agents, Guards, Grenadiers) also move faster (MaxSpeed). Combines with other speed effects as a buff (multiplies: systems/mechanics/energy_and_effects.md > Timed effects; systems/combat.md > AttackSpeed), e.g. with a Sonic Grenade's slow. Running buffs gain it when Urgency completes (designer reading, as Premonition).
- **Refresh**: exiting the Tunnel Network again instantly resets the buff to full duration (no cooldown, for now).
- **Lore**: occupants consume crystals inside the Null Chamber, shielded from imprinting; the effect fades once they are on the surface.

Placeholders below for: duration; SightRange bonus; damage-reduction percentage; whether the buff ends abruptly or decays gradually.

## Research
(user, 2026-12-14) Two **one-off** technologies (core/tech_and_research.md > Research), each adding an effect to Insight.

### Premonition
(named by the user, 2026-12-14) **Unlocks Insight's damage-taken reduction** (above). Detection and the sight bonus need no research.
- **Requires** (user, 2026-12-14): a **Tier 3 Tunnel** (finished, anywhere in the network; as the level lines' tiers: factions/syndicate/overview.md > Research).
- **Placeholder** (designer, 2026-12-14): **150 Space Crystals + 2 Supplies**, **960 frames (60 s)**; research queue 5.

### Urgency
(named by the user, 2026-12-14) **Insight also gives infantry a movement speed buff** (above).
- **Requires**: nothing beyond the Null Chamber (user, 2026-12-14: only Premonition was given an extra requirement).
- **Placeholder** (designer, 2026-12-14): **×1.2 movement speed** (MaxSpeed) for buffed infantry, for Insight's duration; **150 Space Crystals + 2 Supplies**, **960 frames (60 s)**.

### Panel
(designer reading, as the Optics Lab)
- **Q: Premonition** (greyed "Requires a Tier 3 Tunnel" until one is finished), **W: Urgency**: each queues its one-off; gone while queued and once researched.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.

## Entity Type - Structure Type (Underground)
## Tier Requirement - 2
## TechPrerequisite - player owns at least one Hideout (anywhere in the Tunnel Network)

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; MaxHP 400; PointArmor 6, FullArmor 24 (underground expansion, n = 6); Cost 200 Space Crystals; Build Time 480 frames (30 seconds).
- Exit buff: duration **20 s** (detection included: it lasts the whole buff; user, 2026-12-13); **DetectionRadius 4 grid units** (designer placeholder, accepted by the user, 2026-12-13); **+2 grid units SightRange**; **20%** damage-taken reduction (with Premonition); infantry **×1.2 movement speed** (with Urgency); ends abruptly. Throughput: each Null Chamber buffs **4 units at a time**, each buff taking **2 s** inside before the unit can leave buffed; a unit that leaves before its turn leaves unbuffed. **A finished turn always buffs** (user, 2026-11-27; Q0187): a unit whose turn is done leaves buffed even if no Null Chamber is left by then. **Services run side by side** (user, 2026-11-26; Q0158): a unit's turns at a Vault and at a Null Chamber (and any repair) progress **at the same time**, in separate queues; e.g. a Specter is re-armed and buffed in 10 s, an empty Shadebringer in 20 s.
