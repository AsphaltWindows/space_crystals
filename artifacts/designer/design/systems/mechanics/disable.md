# Mechanic: Disable (tether)

(Mechanics doc, 2026-12-11; user. Defined independently of any unit. First user: the Colonists Psion's **Disable**.)

A **targeted unit cast** (systems/mechanics/energy_and_effects.md > Targeted unit cast) that **tethers** the caster to one target and **disables** it (systems/mechanics/disabled.md: the shared vehicle state, split out 2026-12-14) for a fixed time, as long as the two stay close.

## Rules
- **The effect**: the target is **Disabled** (systems/mechanics/disabled.md, the vehicle state: shut down, held, can't be pushed, processes pause, auras stop, orders held) for as long as the tether lasts. The tether **holds** it there.
- **Which targets**: a parameter, among the vehicles that can be disabled (disabled.md > Who can be disabled). For the Psion: every such **ground vehicle**. **Enemy** units only (designer reading: a weapon-like disruption, not a tool for own units); visible, i.e. detected if hidden.
- **Fixed duration** (user, 2026-12-11): a parameter. A tether on a vehicle that is already disabled (by anything) is refused (designer reading).
- **Leash** (user, 2026-12-11): the tether **breaks early** if the caster and the target are **farther apart than the LeashRange** (from the caster's centre to the target's edge, as weapon Range; parameter, longer than the cast range). Since the target is held, the leash mostly binds the **caster**: it is free to act during the Disable (it isn't channelling), but must stay within the leash. Anything that moves either one apart breaks it: the caster walking or blinking away, or the target being transported (it can't be pushed: Q0246).
- **Also ends** when the caster or the target dies, or the target is put in stasis (disabled.md > Ends early).
- **Holds through the caster's stasis** (user, 2026-12-11): a caster put in stasis (e.g. the Psion's own Preservation) keeps its Disable running; the duration keeps counting (it is an effect on the target, which isn't frozen). The leash still applies (the caster can't move in stasis anyway).
- **Shown** (designer reading): a visible tether line between caster and target (and the disabled look on the target: disabled.md), to every player who sees them.
- **Shift-queueable** (user, 2026-12-12; energy_and_effects.md > Queueing): Shift + Disable + click adds a Disable step to the caster's order queue. When its turn comes, it is cast (approaching first if out of cast range) if the target is still valid and the caster can pay for it (its cooldown ready or its energy enough, per the caster: the Psion uses energy since 2026-12-14); else it is dropped with the refusal feedback.
- **Casting**: like a turret, from the caster's cast source (energy_and_effects.md > Cast source); out of cast range it is an order (the caster approaches, casts, then stands; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders).

## Used by (index only)
Colonists Psion's Disable (factions/colonists/units/psion.md).
