# Mechanic: Blight (toxin picked up from the ground)

(Named by the user, 2026-12-14: the toxin is **Blight**.)

(Mechanics doc, 2026-12-14; user. First user: the Cults **Hand of Heaven**'s **Blight Payload**: factions/cults/units/hand_of_heaven.md > Payloads.)

**Blight** is a toxin left **on the ground** as a **blight patch**: a layer of poison. Objects **pick it up** with their shape, the ground they pick up is **cleaned**, and what they carry **poisons** them: a constant damage over time for as long as their **blight timer** runs.

## The patch
(user, 2026-12-14)
- **Laid at once** over an area (parameter: e.g. the circle where a missile lands).
- **One lifetime** (parameter **X**), counted from the moment it is laid: the whole patch expires **X after it was laid**, whatever has been picked up meanwhile.
- **Continuous**: the patch is a layer over its area, not a set of tokens; **any part of it can be picked up**, so ground is **cleaned partially** (a unit walking through leaves a clean track behind it). How finely this is tracked is the Director's choice (e.g. a fine grid under the tiles).
- **Patches may overlap; each is its own layer** with its own lifetime (designer reading, **confirmed by the user**, 2026-12-25). Where layers overlap, an object picks up from **every** layer under it (each giving its own remaining lifetime per tile's worth), and its path is cleaned of all of them. So two payloads on the same spot give **double the poison per area, at the same rate**: a poisoned object's timer lasts twice as long (still the one damage per second), and the patches still expire on their own lifetimes, not faster. E.g. two Blight missiles squarely on a large building: about 170 s of Blight, about 678 HP at 4 HP/s (designer arithmetic, current values).
- **Shown** as a ground field (systems/mechanics/energy_and_effects.md > Ground fields: over the tiles Visible to each player), with the picked-up parts removed.

## Picking it up
(user, 2026-12-14)
- **With the whole shape**: an object picks up the patch **under its whole shape** (a unit's Silhouette, a building's footprint), not only under its centre. Bigger objects pick up more.
- **When the patch is laid**, everything inside it picks up what is under it **at once**; that ground is cleaned.
- **Afterwards**, a unit that moves over the patch picks up, as it goes, whatever its shape newly covers; that ground is cleaned.
- **Amount**: picking up **one tile's worth of area** (64 x 64 su) gives **the patch's remaining lifetime** of blight time; less area gives proportionally less (user: "X seconds per tile's worth of area"). Example: a fresh patch (X left) and a unit covering a quarter of a tile: X/4 at once.
- **Who picks it up**: parameter (for the Blight Payload: every ground unit and building, whoever owns it; not aircraft).

## Poisoned
(user, 2026-12-14)
- **One blight timer per object**: everything it picks up, from any patch, **adds** to its timer.
- **Constant damage** while the timer runs (parameter: damage per second), however much toxin it carries: more toxin means **longer**, not faster.
- The timer counts down in real time; at 0 the object is clean.
- **Ticks** (user, 2026-12-25; option A): where the damage comes in ticks (e.g. the Blight Payload's 3 HP every 0.75 s), a timer that ends between ticks deals a **partial last tick** in proportion to the time left (e.g. 0.2 s left of a 0.75 s tick of 3 HP: 0.8 HP). So the damage is **exactly proportional to the Blight picked up** (damage per second × seconds carried). The first tick falls one tick after the timer starts (designer reading); Blight picked up meanwhile only lengthens the timer.
- **Damage is applied directly to HP**: small steady ticks that **ignore armour** (designer reading: armour would cancel them, systems/combat.md > MinimumDamage) and **bypass Shields** (user, 2026-12-14: "it should bypass Colonist shields"; an exception to systems/combat.md > Shields taking damage first): a Colonists object's Shields are untouched while its HP drops.
- **Stasis** (systems/mechanics/stasis.md): the timer and the damage pause; an object in stasis picks nothing up.
- Objects carried inside a carrier, building or the Tunnel Network are not on the map: they pick nothing up; their own timer keeps running (designer reading).
- **Shown** (designer reading): a poisoned object shows a blight mark, seen by every player who sees it; its owner sees the timer.

## Used by (index only)
Cults Hand of Heaven (Blight Payload; factions/cults/units/hand_of_heaven.md).
