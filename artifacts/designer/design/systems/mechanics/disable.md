# Mechanic: Disable (tether)

(Mechanics doc, 2026-12-11; user. Defined independently of any unit. First user: the Colonists Psion's **Disable**.)

A **targeted unit cast** (systems/mechanics/energy_and_effects.md > Targeted unit cast) that **tethers** the caster to one target and **shuts the target down completely** for a fixed time, as long as the two stay close.

## Rules
- **Which targets**: a parameter. For the Psion: **ground vehicles only** (user, 2026-12-11): WheeledVehicle, TrackedVehicle, HoverVehicle, **Mech**, and a **DrillUnit on the surface** (never underground). Infantry and aircraft can't be disabled. **Enemy** units (designer reading: a weapon-like disruption, not a tool for own units); visible, i.e. detected if hidden. Never buildings.
- **Fully shut down** (user, 2026-12-11): the target **can't move, turn or attack** for the duration; (designer readings) it also **can't use abilities**, deploy/transform, burrow, load or unload; its turret stops. It is **held in place at once**: a moving or sliding vehicle stops dead where it is (the tether holds it). An attack under way is abandoned, as on a cancel. Its **orders** are kept and resume when it is released; orders given meanwhile are held (as in stasis).
- It **takes damage normally** and can be attacked; it isn't in stasis.
- **Fixed duration** (user, 2026-12-11): a parameter. Doesn't stack: a second Disable on a disabled target is refused (designer reading).
- **Leash** (user, 2026-12-11): the tether **breaks early** if the caster and the target are **farther apart than the LeashRange** (edge to edge, as weapon Range; parameter, longer than the cast range). Since the target is held, the leash mostly binds the **caster**: it is free to act during the Disable (it isn't channelling), but must stay within the leash. Anything that moves either one apart breaks it: the caster walking or blinking away, the target being transported or pushed.
- **Also ends** when the caster or the target dies, or the target is put in stasis (designer reading: nothing can affect a unit in stasis, systems/mechanics/stasis.md, so the Disable ends; it doesn't pause).
- **Holds through the caster's stasis** (user, 2026-12-11): a caster put in stasis (e.g. the Psion's own Preserve) keeps its Disable running; the duration keeps counting (it is an effect on the target, which isn't frozen). The leash still applies (the caster can't move in stasis anyway).
- **Shown** (designer reading): a visible tether line between caster and target, and a disabled look on the target, to every player who sees them.
- **Casting**: like a turret, from the caster's cast source (energy_and_effects.md > Cast source); out of cast range it is an order (the caster approaches, casts, then stands; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders).

## Used by (index only)
Colonists Psion's Disable (factions/colonists/units/psion.md).
