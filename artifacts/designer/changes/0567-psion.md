# 0567 — Psion: Colonists psionic infantry (and three new mechanics)

- **Date**: 2026-12-11T10:30:00-05:00
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md` (new); `systems/mechanics/ability_cooldowns.md`, `disable.md`, `anchored_teleport.md` (new); `systems/mechanics/stasis.md` (Used by); `factions/colonists/structures/bio_portal.md` (Produces, panel E), `psionic_amplifier.md` (Unlocks), `structures/README.md` (Operability table); `units/README.md`; `design/README.md`; `systems/mechanics/energy_and_effects.md > Used by`

## What changed and why
User: the Bio Portal's psionic infantry is a **slippery anti-vehicle disruptor**, named **Psion** (tentative). **Heavy infantry**; needs a Psionic Amplifier. **No energy: every ability on its own cooldown** (new mechanic: Ability Cooldowns). **Attack: TBD** (user undecided; none for now).
- **Disable** (new mechanic: Disable (tether)): targeted cast on one enemy **ground vehicle** (wheeled, tracked, hover, Mech, DrillUnit on the surface; not infantry or aircraft). It **can't move or fire** for a fixed time; **breaks early** beyond a **leash** distance (the vehicle is held, so the Psion must stay close; it is free to act otherwise). **Holds through the Psion's Preserve.**
- **Phase Anchor → Phase Shift** (new mechanic: Anchored Teleport; two stages, two names): Phase Anchor launches a projectile toward a clicked point; it **flies over everything**. While it flies, Phase Shift **teleports the Psion to wherever it is**. Not used before the flight ends: **fizzles**. Rationale (user): a plain blink would be too strong; the projectile warns the opponent.
- **Preserve**: the Psion puts **itself in stasis** (same stasis as Stasis Shield, 0566), short, no early release.

Rationale for the unit: the user considered an AoE psionic caster (the Colonists lack ground area damage) but preferred this, partly to avoid copying another game's psionic caster. AoE may come later, e.g. from the tentative psionic aircraft.

**Designer readings** (flagged in the docs): Disable targets enemies only; the disabled vehicle also can't use abilities, deploy, burrow, load/unload, is held in place at once (momentum killed), keeps its orders; damage still lands; a second Disable on it is refused; it ends if the target is put in stasis or either dies; a tether line is shown. Phase Anchor flies to the clicked point clamped to MaxDistance, can't be blocked or shot down, is visible to all, gives no vision; Phase Shift arrival at the nearest free walkable spot (as Transport), keeps orders, unusable in stasis/disabled; neither stage queueable; F becomes Phase Shift while the projectile flies. Cooldowns start at use, ready at birth, pause in stasis. Groupable false.

## Implementation impact
New unit and three mechanics. **Placeholders**: 32x32, 50 HP + 50 shields, armor 0/0, sight 7, HeavyInfantry speed 5, Beacon 2; 150 SC, 400 frames; Bio Portal hotkey E.
- Disable R: cast range 5 GU, 5 s, leash 8 GU (edge to edge), cooldown 20 s.
- Phase Anchor F: speed 16 su/frame, MaxDistance 8 GU (2 s flight), cooldown 15 s (shared with Phase Shift; started at launch).
- Preserve D: 3 s stasis, cooldown 30 s.
- Panel: no attack commands while it has no attack (Q Move, E Hold Position, S Patrol, X Stop) + R, F, D.

## Verification
- With a Psionic Amplifier, the Bio Portal's E produces a Psion (greyed without one).
- R on an enemy tank within 5 GU: the tank stops dead, can't fire or turn its turret for 5 s; it still takes damage. Clicking an enemy infantry or aircraft: refused.
- Walk the Psion more than 8 GU from the disabled tank: the tether snaps and the tank acts again.
- F, click a point on high ground 8 GU away: a projectile flies over the cliff; press F during flight: the Psion appears where it is (nearest standable spot). Don't press: it fizzles at the end, R/F cooldown shown.
- D: the Psion is in stasis 3 s (attacks on it do nothing); a Disable it cast keeps holding the tank.
