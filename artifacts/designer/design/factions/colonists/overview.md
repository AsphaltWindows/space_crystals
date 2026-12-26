# Colonists: Overview

## Colonists
The Colonists are a psionic faction with a deep refining economy. Buildings are warped in from abroad onto Beacons placed by Drones. Army size is limited by Beacon Capacity, which must be built up through Beacon placement. The Colonists have no building tech tree — any building can be Warped In at any time (the one exception is the portal upgrade line: the Heavy Portal and Star Portal are upgrade stages of a Bio Portal); progression is gated by the cost of advanced buildings in refined resources, which Drones must physically carry through a chain of refineries. Resources only enter the player's pool when delivered to an Egress Node.

### Shields are modest
(user, 2026-12-16) **Don't just hand out a lot of Shields** to any Colonists unit (or building): they regenerate continuously, so a small MaxShields already adds a lot (systems/combat.md > Shields).

### Look (species)
(user, 2026-12-15; the user's references) The Colonists are aliens **with a tail**: a hybrid of the **Protoss** (StarCraft), **Frieza's final form** (Dragon Ball Z) and the **"Architects"** of the Prometheus / Alien films (the user's term; called the Engineers in the films). **Skin** (user, 2026-12-16, in the Art Director's concept rounds; A0004; replaces "pale, bluish skin, mostly smooth"): a **dusky grey-blue**, with **bony ridges on the brow and cheekbones** and a **scale-like grain on the neck and tail**. Their infantry wear **combat suits** (e.g. factions/colonists/units/legionnaire_sabre.md).
- **Height** (user, 2026-12-16): **a little taller than humans**, by their **natural size**: their combat armour doesn't enhance their size much. (Syndicate infantry are also taller than humans, but through cybernetics and exoskeletons.)
- **Head**: **a mouth**; **eyes that can glow a bit, sometimes**. **Skull** (user, 2026-12-16; A0004): **the length of a human's**, not elongated ("those heads are still a bit too long"; was open).
- **Tail**: **somewhat long**, not as long as Frieza's but **functional**: it should **match or slightly exceed arm's reach**. **Slim**, tapering to a **thin tip** (user, 2026-12-16; A0004: "the tail is too thick").
- **Crystals and psionics**: **clean and controlled**, but **some glowing veins can show**.
- **Combat suits**: **sleek and form-fitting** (think StarCraft Zealots).
- **Soldiers' helmet** (user, 2026-12-16; A0004): the **Legionnaire** and the **Slinger** wear a **closed helmet of pearl armour**: a **faceplate with a dark visor** that the **eyes glow through**; no skin shows on the head. The **Psion** differs: its **face is uncovered** (factions/colonists/units/psion.md > Lore / theme).
- **No recognisable branding**: even if a suit is branded, it would not read as a brand to us; it just looks **futuristic**.

### Value - Colonists
### Name - "Colonists"

### DisplayHud:
- Space Crystals: current amount
- Alloys: current amount
- Essence: current amount
- Flux: current amount
- Beacon Capacity: current used / current available (max 200)

## ColonistResources
The resources available to a Colonists player.

**Interim, for testing: refined costs are charged in Space Crystals** (user, 2026-12-25; Q0350 option C): until the refineries are designed (their Size, sides, combat stats and the Drone's pick-up there: factions/colonists/economy.md > Refining; to come later), **every Alloys, Essence or Flux cost is charged as the same amount of Space Crystals** instead (designer reading of "Space Crystals placeholders": one for one, as refined resources convert one for one). E.g. the Heavy Portal upgrade costs 100 Space Crystals; the Psion 200 (50 Essence + 150 Flux); Adaptive Plating level 3 300 (100 + 100 Alloys + 100 Flux). The designed costs (in each doc) apply once the refineries exist.

### Space Crystals
Core resource. Gathered from Space Crystals Patches by Drones. Spent on refining and basic construction.

### Alloys
Refined from Space Crystals at the Alloy Furnace (1 Space Crystal → 1 Alloy). A more advanced material necessary for construction of buildings and vehicles (not every vehicle: the **Lancer costs Space Crystals only**, user, 2026-12-23; the Warden costs Alloys too).

### Essence
Refined from Space Crystals at the Essence Refinery (1 Space Crystal → 1 Essence). Necessary for research and more advanced psychic abilities, and paid for some units (the **Shield Battery**, 100 Essence: user, 2026-12-24).

### Flux
Refined from Alloys and Essence at the Flux Reactor (1 Alloy + 1 Essence → 2 Flux). Necessary for advanced research and psionic weaponry.

### Beacon Capacity
Unit control resource. Each Beacon provides a certain amount of Beacon Capacity. Total Beacon Capacity caps at 200. Each Colonist unit has a Beacon Capacity cost. The player cannot build units if doing so would exceed the total available Beacon Capacity.

#### Reserved when production starts
(user, 2026-11-24; replaces "reserved when queued") Queuing a unit needs only its cost in resources (paid when queued) and a free queue slot; it does **not** check or reserve Beacon Capacity. When the unit reaches the front of the queue and production is about to start, it needs free Beacon Capacity (available minus used) at least equal to its BeaconCapacityCost; from then on it counts as used, through production and for as long as the unit lives. If there isn't enough, the building **waits** with the unit at the front (0% progress) and starts automatically once there is room; the player can still cancel it for a full refund. A blocked queue raises a notification (not yet designed). A unit already in production always finishes, even if capacity drops below used in the meantime. Several waiting buildings are served in a fixed internal order, and a unit with a capacity cost of 0 always passes, even over capacity (factions/gdo/overview.md > Unit Control). Same model as GDO Unit Control and Syndicate Tunnel Space.

#### Over capacity
(user, 2026-11-24) Used Beacon Capacity can end up above available, e.g. when a Colonists building is destroyed, or when a Beacon deployment is cancelled after its freed slot was spent (factions/colonists/economy.md > Beacon Deployment > Beacon Capacity during deployment). This is allowed: the counter shows in red, and no new unit starts production until there is room again (Reserved when production starts); units already in production finish. Nothing is killed or removed.
