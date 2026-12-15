# Mechanic: Ability Cooldowns

(Mechanics doc, 2026-12-11; user. Defined independently of any unit. First unit using it: the Colonists Psion.)

An ability that **costs no energy** and is limited only by a **cooldown**: after use, it can't be used again until its own timer has run out (user, 2026-12-11: first used for the Psion's abilities; since 2026-12-14 only its Phase Anchor / Phase Shift, its Disable and Preservation using energy).
- **Parameters**: the **Cooldown** (frames), per ability. Each ability has its own timer; using one doesn't touch the others.
- **When it starts** (designer reading): when the ability is **used** (the cast happens), not when it is pressed. A cast refused or dropped (invalid target, Shift-queued step dropped) starts nothing.
- **A Shift-queued step** (designer reading, as the energy check in energy_and_effects.md > Queueing): when its turn comes, it is used if the cooldown is ready; otherwise it is dropped with the refusal feedback.
- **Pressed while cooling down**: refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command). The button shows the time left (HUD pass).
- **Ready at birth** (designer reading): a newly produced unit has every cooldown ready.
- **Paused in stasis** (designer reading; confirmed by the user, 2026-12-12; Q0247): a unit in stasis is frozen in time, so its cooldowns don't run (systems/mechanics/stasis.md). **No exception for an ability that causes the stasis itself**: the Psion's Preservation (30 s cooldown, 3 s of stasis) is ready again **33 s** after use; tune the number if needed.
- **Run off the map too** (user, 2026-12-14; Q0262): a unit's cooldowns **keep running while it is inside the Syndicate Tunnel Network**, so a unit can wait one out underground. (Stasis is the only pause.)
- **Not to be confused with** an attack's CooldownDuration (systems/combat.md > AttackPhase), a phase of the attack cycle. Building abilities with cooldowns (e.g. the GDO Radar Station's Scan) follow the same idea.
- **No smart-casting** applies as for any command (systems/controls/selection.md > No smart-casting); a unit whose abilities are used one unit at a time is **not Groupable** (the caster rule).

## Used by (index only)
Colonists Psion (Phase Anchor / Phase Shift); Syndicate Assault Bike, Shadebringer, Phantom and Specter (Refract).
