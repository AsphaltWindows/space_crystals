# Mechanic: Disabled (vehicle state)

(Mechanics doc, 2026-12-14; user: "disabled state should definitely be its own mechanic for vehicles". The rules were first written for the Psion's Disable tether (systems/mechanics/disable.md) and moved here unchanged, so any source can disable a vehicle.)

A **state** a ground vehicle can be put in for a time: it is **completely shut down**. Sources say how they deliver it (a tether, a blast...), for how long, and to whom; this doc says what being disabled means.

## Who can be disabled
**Ground vehicles only** (user, 2026-12-11): WheeledVehicle, TrackedVehicle, HoverVehicle, **Mech**, and a **DrillUnit on the surface** (never underground), **including one that is surfacing or burrowing** (user, 2026-12-12; Q0251: a surfacing DrillUnit counts as on the surface). Infantry and aircraft can't be disabled. Never buildings.

## What it does
- **Fully shut down** (user, 2026-12-11): the vehicle **can't move, turn or attack**; (designer readings) it also **can't use abilities**, deploy/transform, burrow, load or unload; its turret stops. It is **held in place at once**: a moving or sliding vehicle stops dead where it is.
- **It can't be pushed** (user, 2026-12-12; Q0246): while disabled it is an obstacle that doesn't yield, as a unit in stasis (systems/mechanics/stasis.md); passing units go around it, and in a narrow pass it blocks both sides.
- An attack under way is **abandoned**, as on a cancel. Its **orders are kept** and resume when it is released; orders given meanwhile are held (unlike stasis, which drops orders: systems/mechanics/stasis.md).
- **A process under way pauses** (user, 2026-12-12; Q0245): deploying or undeploying, transforming, a DrillUnit burrowing or surfacing, a carrier unloading: the process **pauses where it is** and **resumes when the vehicle is released**, as in stasis. Being disabled isn't refused because of it, and the process neither finishes nor is cancelled: a vehicle can't complete a deploy, and a burrowing DrillUnit can't escape underground, while disabled.
- **Its passive auras stop** (user, 2026-12-12): e.g. a disabled Shield Battery's Regeneration Field gives nothing until it is released (systems/mechanics/shield_regeneration_aura.md).
- It **takes damage normally** and can be attacked; it isn't in stasis.

## Duration and overlap
- Each source gives its own duration.
- **Disabled by two sources at once** (designer reading, 2026-12-14): the vehicle stays disabled until **the last one ends** (each source's time runs on its own). A source may refuse to apply to a vehicle already disabled (e.g. the tether: systems/mechanics/disable.md).
- **Ends early** when the vehicle is put in **stasis** (designer reading: nothing can affect a unit in stasis, so it ends; it doesn't pause) or dies.

## Shown
(designer reading) A **disabled look** on the vehicle, to every player who sees it, and a timer for its owner (placeholder look).

## Used by (index only)
Colonists Psion's Disable (tether: systems/mechanics/disable.md); Syndicate Grenadier's EMP Grenade (factions/syndicate/units/grenadier.md; the Guard's until 2026-12-15).
