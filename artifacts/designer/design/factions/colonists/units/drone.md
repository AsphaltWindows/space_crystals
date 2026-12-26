# Drone

The Colonists' worker unit. Gathers Space Crystals and deploys into Beacons (see Beacon Deployment above). Unarmed.

**Common base frame** (user, 2026-12-16): the **Drone**, the **Observer** and the **Transporter** share **a common base frame** (one family of Colonists machines; factions/colonists/units/drone.md, observer.md, transporter.md). **The octahedron is that frame** (user, 2026-12-25): all three are built on the Drone's **octahedral base** (factions/colonists/units/drone.md > Look), each with its own fittings.

**Lore** (user, 2026-12-25; lore, not its gameplay use): the **primary automated economic unit** the Colonists send to planets to **establish crystal collection and processing bases**.

**Look** (user, 2026-12-25, for the Art Director; **look only**):
- **Octahedral**: its body is an octahedron (designer reading: two square pyramids joined at their bases). From above it fits its 36 × 36 square Silhouette, flying **corner first**: **one corner of the octahedron is its nose** (user, 2026-12-25; designer reading: one of the four corners around its middle points forward, the top and bottom points stay up and down; Silhouette below).
- It is a hover vehicle (UnitBase below), so it floats above the ground (designer reading).
- **Electrodes** attached to its **octahedral base**, used to **mine crystals and carry the various resources** (user, 2026-12-25).
- **It unfolds and deploys into a Beacon** (user, 2026-12-25): the Beacon is the unfolded Drone (Beacon Deployment, factions/colonists/economy.md).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HoverVehicle

## Silhouette - 36x36 space units (square), **turned 45° to its facing: a corner points forward** (user, 2026-12-25: size kept; the corner leads, as a diamond). It rotates with its facing like every Silhouette (systems/units.md > Silhouette Rotation), so travelling straight it is about **51 su across** (the square's diagonal, 36 × √2) and 51 su long; it still fits one-tile gaps (64 su) with about 6.5 su a side.
## MaxHP - 30 (user, 2026-12-25; was 20)
## MaxShields - 10 (user, 2026-12-25: kept)
## PointArmor - 0
## FullArmor - 0
## Upgrades per level - +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Plating; user, 2026-12-14: the Drone, a machine, takes the vehicle line; factions/colonists/structures/structural_analyzer.md > Research) (designer placeholders, 2026-12-14); no weapon.
## SightRange - 6 grid units (user, 2026-12-25; was 5)
## Destructible - true
## Groupable - true
(user, 2026-11-24; was false) Bulk commands (Move, Stop, Set Drop-off) reach every selected Drone; a Deploy goes to one Drone only (systems/controls/selection.md > SelectionGroup > Groupable workers used up by a build).
## BeaconCapacityCost - 1 (user, 2026-12-25: kept; cost 50 Space Crystals, 10 s, kept too: factions/colonists/structures/robo_portal.md)

With 5 BeaconCapacity per Beacon and the Drone's own 1 freed when it starts deploying, each Beacon is a net +6: beyond the starting 10 BeaconCapacity, roughly every 6th Drone must deploy as a Beacon to keep Drone production going.

## UnitBaseAttributes[HoverVehicle]:
- **Top speed 192 su/s** (3 grid units per second; user, 2026-12-16: **as fast as the Agent**, the Syndicate worker; was 8 su/frame at 16 fps, 128 su/s).
- **Handling kept, written per second** (user, 2026-12-25: "this is fine"; converted from the per-frame values at 16 fps, unchanged in play):
  - TurnRate: **720° per second** (was 45°/frame at 16 fps): a half-turn in 0.25 s.
  - ForwardAcceleration: **345.6 su/s²** (was 1.35 su/frame² at 16 fps).
  - OmniDirectionalAcceleration: **115.2 su/s²** (was 0.45 su/frame² at 16 fps).
  - DragRatio: **2.4 per second** (was 0.15 per frame at 16 fps).
  - In play (designer arithmetic): about 90% of top speed in about 1 s; coasts to a near stop in about 1 s when thrust stops.

MaxSpeed equilibrium = (ForwardAcceleration + OmniDirectionalAcceleration) / DragRatio = (345.6 + 115.2) / 2.4 = **192 su/s**.
- **Low-Latency Control** (Relay Array one-off, user 2026-12-14): +20% top speed and acceleration (**about 230 su/s**) (factions/colonists/structures/relay_array.md > Research).

(User, 2026-11-25: thrust and drag raised ×1.5 from 0.6 / 0.2 / 0.1, keeping top speed 8 but reaching it faster: ~65% after ~7 frames, near top speed after ~20 frames, instead of 10 and ~30. Snappier starts, stops and turns. Tried while re-measuring the Colonists economy, Q0055.)

## TurretAttributes - None
## AttackAttributes - None (unarmed)

## Gathering

Every Drone job is **pick up at X, deliver to Y**. The pick-up point is set by the Gather order; the delivery point is the Drone's AssignedDropOff. Drones never deliver to a Beacon.

| Job | Pick up at (Gather target) | Deliver to (AssignedDropOff) |
|---|---|---|
| Mining | Space Crystals patch | Egress Node |
| Feeding a crystal refinery | Space Crystals patch | Alloy Furnace or Essence Refinery |
| Hauling refined output | Refinery (its output storage) | Egress Node |
| Feeding the Flux Reactor | Alloy Furnace or Essence Refinery (output) | Flux Reactor |

Feeding and hauling are separate jobs — the player assigns different Drones to each. Resources only enter the player's resource pool when delivered to an Egress Node.

- **Gathering numbers kept for the economy re-test** (user, 2026-12-16): CarryCapacity, MiningDuration and DropOffDuration below stay as they are (factions/cults/economy.md > Economy check; the re-test measures the Drone at its new 192 su/s).
- CarryCapacity: 8 per load, for every resource type (Space Crystals, Alloys, Essence, Flux); **10** with **Compact Storage** (Structural Analyzer one-off, user 2026-12-14)
- MiningDuration: 32 frames for a load of 8; **25** with **Plasma Drills** (Fusion Core one-off, user 2026-12-14). **Mining time grows with the load** (user, 2026-12-14): it is a time per resource mined (4 frames base; 3.125 with Plasma Drills), so a load of 10 takes **40** frames, or **32** with Plasma Drills (rounded to whole frames as below). **A partial last load takes a full load's time** (user, 2026-12-15; Q0270): at a patch with fewer crystals left than the Drone's CarryCapacity, it mines the full MiningDuration above and takes what is left (systems/mechanics/gathering.md > Last load of a patch).

| Researched | Load | MiningDuration | Output per patch | Drones to saturate a patch |
|---|---|---|---|---|
| Neither | 8 | 32 frames | 1× | baseline |
| Plasma Drills | 8 | 25 frames | ~1.28× | more |
| Compact Storage | 10 | 40 frames | 1× | fewer (fewer trips) |
| Both | 10 | 32 frames | 1.25× | about the baseline (user's intent) |

A load being mined when either completes keeps its current size and time; the change applies from the next load (designer reading).
- PickUpDuration (from a refinery's output): TBD
- DropOffDuration: 2 frames
- MiningReach: 8 space units — a Drone can mine once its Silhouette is within 8 su of the patch's edge (placeholder)
- DropOffReach: 8 space units — within 8 su of the drop-off point's edge (placeholder)

### Gathering Drones pass through each other
(user, 2026-11-24) A Drone **on a Gather job** does not collide with any other Drone on a Gather job, **of any player**. "On a Gather job" covers every step of the jobs in the table above: travelling to the pick-up point, mining or picking up, waiting at an occupied patch, carrying the load and delivering it.
- **Drop Off orders count for collision too** (user, 2026-11-24): a Drone on an explicit Drop Off order passes through gathering Drones (and they through it) on its way to deliver, since it makes the same trip. This affects collision only; the order itself is not a Gather (see Drop Off order).
- They still collide with everything else: other units, Drones that are not on a Gather job (idle, moving, deploying), structures, patches and terrain.
  - **Meeting a Drone that isn't gathering** (user, 2026-12-26; Q0352 option a: accepted as it is): the ordinary contact rules apply (systems/units.md > UnitCollision > Collision Response (Un-sticking)). Because the Drone flies corner first, going round such a Drone costs it most of its pace: its turn is cut on the 45° face, and the push that clears it kills its speed. Measured by the Director: one gatherer delivered 3 to 6 loads a minute round an enemy Drone parked in its strip, against 12 with nothing in the way. A Drone on a Move order through a mining Drone may shove it or fail to get past. An enemy Drone parked in a mining strip is a fair nuisance, to be dealt with by the player. No avoidance or push exception is added.
- **Drones only.** Other factions' workers (e.g. Cults Recruits) keep normal collision while mining.
- Reason: at saturation about 24 Drones work the narrow strip between a patch row and its Egress Node, and the returning Drones converge on one node. With hard collision they would queue and jam, and the Colonists' income targets assume patch occupancy is the only limit (factions/gdo/economy.md > Economy Targets (GDO vs Colonists)).
- A Drone that leaves its Gather job while overlapping another unit follows the overlap rule in systems/units.md > UnitCollision > Units that already overlap.

### Patch Occupancy (one Drone per patch)
A Space Crystals patch can be mined by **only one Drone at a time**, from **any player** — an enemy Drone mining a patch blocks your Drones too. A patch is occupied while a Drone is mining it (Drones travelling to it do not count).

This rule applies to Drones only. Other factions' workers are not limited by it: they ignore Drones on a patch, and Drones ignore them.

When a Drone arrives at an occupied patch, it goes to the **nearest unoccupied patch to itself** instead. If no patch is unoccupied, it **waits** at the current patch and mines as soon as it frees up.

**Waiting and re-checking** (user, 2026-11-24):
1. A Drone that arrives at an occupied patch goes to the nearest unoccupied patch (within its search radius, below). If there is none, it **waits right at the patch it tried to mine**, within MiningReach, and mines it as soon as it frees up.
2. While waiting, it **re-checks at intervals** for a nearby patch that has freed up. Interval: **16 frames (1 second), placeholder**. If one has, it goes there.
3. If that patch is occupied again by the time it arrives, it starts over at step 1 from there.
4. **Several Drones waiting at the same patch:** which one mines next doesn't matter to the design (user, 2026-11-24). The implementation picks whatever rule is cheapest, as long as it is deterministic.

**A patch it can't reach** (user, 2026-11-24): a patch the Drone can't get within MiningReach of (path blocked by units, structures or terrain) is treated **like an occupied patch**: the Drone looks for another reachable unoccupied patch in its search radius; if there is none, it waits as close as it can get and re-checks at the same interval as waiting Drones, carrying on as soon as the way clears or another patch frees up. It never gives up for good.

**A patch that runs out** (user, 2026-11-24): a depleted patch is treated like an occupied one, so the redirect rule above applies. Drones **already waiting** at it look for another patch right away. Drones **walking to it** keep going to where it was and look for another patch **on arrival**, so the search radius is centred on the field, not on wherever the Drone was when the patch ran out. If no patch is found, the Gather ends (When a Gather ends).

**Patches under a GDO Extraction Plate** (user, 2026-11-24): Drones can't gather a patch covered by a plate (a right-click on it hits the plate), and it is never a redirect target (Search radius below). A Drone mining a patch **doesn't stop a GDO player from plating it**: Drones stand beside the patch, not on it, so the plate can be placed. The patch then counts as gone for the Drones, exactly like a patch that runs out; a Drone in the middle of mining it is interrupted and collects nothing (Interrupted mining). This lets GDO take contested patches by plating them.

**Returning to the last mined patch** (user, 2026-11-24): after delivering a load, a Drone heads back to the patch where it **last successfully mined**, not necessarily the patch it was first ordered to.

**Search radius** (user, 2026-11-24): a Drone only looks for another patch **within a radius around itself**. This radius is an internal per-unit stat of the Drone (stat name TBD). Value: **6 grid units (placeholder)**. Only patches the **player knows** (currently visible, or remembered from earlier sight) and **not covered by a structure** (e.g. a GDO Extraction Plate) count (user, 2026-11-24); a Drone never "finds" a patch hidden in fog.

### Job rules
The Drone's job rules (Last load of a patch, Interrupted mining, Other orders keep the load, Who sees the load, Gather while carrying a load, Drop Off order, When a Gather ends) are now defined in **systems/mechanics/gathering.md > Job rules** (moved 2026-11-28, unchanged). The Drone uses **Gathering, Worker round trip** with all job rules.

### Waiting at a Full Refinery
A Drone delivering input to a refinery whose input storage for that resource is full **waits** at the refinery with its load until there is room. This raises a **notification** for the player (notification system not yet designed).

## Assigned Drop-off
Each Drone tracks an AssignedDropOff — the Egress Node or refinery it delivers its current and future loads to.

- **Auto-assignment**: When a Drone with no AssignedDropOff is ordered to Gather, it automatically assigns the nearest Egress Node as its AssignedDropOff.
- **Set Drop-off Location command**: The player may explicitly assign or reassign a Drone's AssignedDropOff to an Egress Node or a refinery via the Set Drop-off Location command (see ObjectInterfaceState below). This does not interrupt the Drone's current action (mining, walking, carrying, etc.) — it only updates AssignedDropOff, which determines the destination of the Drone's return trip (including redirecting a trip already in progress, since the return trip's destination is read from AssignedDropOff).
- **Drop-off gone** (user, 2026-11-24): when a Drone starts its trip back and its AssignedDropOff no longer exists (destroyed), or it has none, it automatically assigns the **nearest own Egress Node**. If the player owns no Egress Node, the Drone **goes idle holding its load** (Other orders keep the load applies; a later Gather or Drop Off delivers it).
- **Destroyed mid-trip** (user, 2026-11-24): if its drop-off is destroyed while the Drone is already on its way there, it **switches at once** to the nearest own Egress Node (or idles holding its load if there is none). How the loss is detected (e.g. reacting to the destruction rather than checking every frame) is the Director's choice; the user's goal is to avoid performance cost.
- A refinery is only a valid AssignedDropOff for resources it accepts as input (Space Crystals for the Alloy Furnace and Essence Refinery; Alloys or Essence for the Flux Reactor).

## Deploying

Drones can deploy into a Beacon (see Beacon Deployment above). This transformation is one-way and consumes the Drone entirely once complete.

## Drone ObjectInterfaceState

### DefaultState commands:
(Layout confirmed by user, 2026-11-24. No Hold Position, Patrol or Attack.)
```
[Q] Move     [W] —                 [E] —   [R] —
[A] Deploy   [S] Set Drop-off      [D] —   [F] —
[Z] —        [X] Stop              [C] —   [V] —
```
- **Q: Move** — as in BasicCombatUnitInterfaceState.
- **X: Stop** — as in BasicCombatUnitInterfaceState.
- **W: Deploy** (moved from A, 2026-11-27 (user, 2026-11-27: A is Attack on every unit, systems/controls/interface.md > CommandPanel > Standard Slot Assignments)) — enters AwaitingPlacement for a Beacon (StateOnlyTransition). Ghost preview follows cursor, snapped to grid, tinted green when valid / red when invalid (no minimum spacing from other Beacons). Left-click valid location confirms placement and dispatches the Drone (CommandIssuingTransition, returns to DefaultState). Escape/right-click cancels back to DefaultState.
- **S: Set Drop-off Location** — enters AwaitingTarget[SetDropOffLocation] (StateOnlyTransition). Left-click an Egress Node or own refinery sets it as the selected Drone(s)' AssignedDropOff (CommandIssuingTransition, returns to DefaultState). Does not interrupt current mining/movement — only updates AssignedDropOff (see Assigned Drop-off above). Escape/right-click cancels back to DefaultState.

### Unit Commands:
- **Move** — right-click ground
- **Stop** — panel button
- **Gather** — right-click Space Crystal patch, or right-click own refinery to haul from its output
- **Drop Off Resources** — right-click own Egress Node, or own refinery that accepts the carried resource (when carrying resources)
- **Deploy** — via panel button A
- **Set Drop-off Location** — via panel button S, then left-click an Egress Node or own refinery

### Right-Click Resolution:
- Space Crystal patch → Gather
- Own Egress Node (carrying resources) → Drop off resources
- Own refinery (carrying a resource it accepts as input) → Drop off resources
- Own refinery (not carrying) → Gather (haul from its output)
- Enemy or other object → Move to it: **Follow** if it is a unit, Move to its location otherwise (Drone is unarmed and cannot attack; systems/controls/interface.md > RightClickResolution > Units that can't carry out the resolved command)
- Ground → Move

Multiple Drones can be selected simultaneously and form one SelectionGroup (Groupable). Right-click commands and Set Drop-off go to every selected Drone; Deploy goes to one Drone (first in selection order without a Deploy; see Groupable above).
