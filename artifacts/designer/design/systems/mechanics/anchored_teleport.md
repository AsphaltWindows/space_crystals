# Mechanic: Anchored Teleport (two-stage blink)

(Mechanics doc, 2026-12-11; user. Defined independently of any unit. First user: the Colonists Psion's **Phase Anchor** and **Phase Shift**.)

A blink in **two stages, two named abilities** (user, 2026-12-11): the unit first **launches a projectile** (an anchor), then may **teleport to wherever the projectile is** while it flies. Rationale (user): a plain instant blink would be too strong; the visible projectile warns the opponent where the unit may go.

## Stage 1: launch (e.g. Phase Anchor)
- A **targeted point cast**: pressed, the player left-clicks a point; the projectile is launched from the caster toward it, at once (cast source like a turret, energy_and_effects.md > Cast source; the caster keeps its orders).
- **Flight**: straight, at a set **speed**, to the clicked point, or to the **MaxDistance** along that line if the point is farther (designer reading). It **flies over everything** (user, 2026-12-11): cliffs, buildings, units; it can't be blocked or shot down (designer reading).
- **Seen by every player** who sees the space it crosses (designer reading; the warning is the point). It gives no vision of its own (designer reading).
- The launch starts the ability's **cooldown** (systems/mechanics/ability_cooldowns.md).

## Stage 2: teleport (e.g. Phase Shift)
- Available **only while the projectile is in flight** (user, 2026-12-11; recallable in flight). Pressed (no target click), the unit **teleports at once to wherever the projectile is right now** (user), and the projectile is gone.
- **Not used before the flight ends**: the projectile **fizzles** (user, 2026-12-11): no teleport, and the cooldown stays spent.
- **Arrival** (designer reading, as a Transport arrival): at the projectile's position if the unit can stand there; if that spot is not walkable for it (a cliff face, a building, water) or occupied, the **nearest free walkable spot**. It may arrive on high ground or past walls (the projectile flies over them). No vision of the spot is needed.
- **Orders** (designer reading): a teleport is not an order; the unit keeps its orders and carries them on from where it arrives (e.g. an attack-move goes on).
- **While the unit can't act** (in stasis, or disabled): Phase Shift can't be used; the projectile flies on and fizzles if the flight ends first (designer reading).
- **The caster dies during the flight** (user, 2026-12-12; Q0247): the projectile **vanishes at once** (nothing is left to teleport).
- **The caster is moved during the flight** (user, 2026-12-12; Q0247), e.g. Transported by a Colonists Transporter (factions/colonists/units/transporter.md): the projectile flies on unchanged, and **Phase Shift can still be used after the caster arrives**, as long as the projectile is still in flight. During the Transport's delay the caster is frozen and can't use it (as while disabled or in stasis, above).
- **Both stages are Shift-queueable** (user, 2026-12-12; replaces the designer reading "neither stage is Shift-queueable"; systems/mechanics/energy_and_effects.md > Queueing):
  - **Stage 1** (Shift + launch + click a point) adds a launch step to the order queue; when its turn comes it launches if the cooldown is ready, else it is dropped with the refusal feedback (systems/mechanics/ability_cooldowns.md).
  - **Stage 2 isn't available until stage 1 has actually been used** (user): only while a projectile is **in flight** can it be pressed, with or without Shift. A launch that is merely queued doesn't make it available. Shift + stage 2 adds a teleport step to the queue; when its turn comes, the unit teleports to the projectile if it is still in flight, else the step is dropped (the projectile has fizzled).

## Used by (index only)
Colonists Psion: Phase Anchor (stage 1), Phase Shift (stage 2) (factions/colonists/units/psion.md).
