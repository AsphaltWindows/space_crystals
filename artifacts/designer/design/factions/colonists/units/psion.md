# Psion

(Named by the user, 2026-12-11, tentatively ("Psion is good maybe"). Was the Bio Portal's unnamed "psionic unit".)

(user, 2026-12-11) The Colonists' **psionic infantry**: a **slippery anti-vehicle disruptor**. It **shuts down a ground vehicle** with a psionic tether (**Disable**), gets in and out with a **two-stage blink** (**Phase Anchor**, then **Phase Shift**), and saves itself by putting **itself in stasis** (**Preserve**), during which its Disable holds. Every ability runs on its **own cooldown**; it has **no energy**.

(Design note, user, 2026-12-11: an AoE psionic caster was also considered, since the Colonists have little ground area damage; the user preferred this unit for the infantry, partly to avoid a copy of another game's psionic caster. Area damage may come from another unit, e.g. the tentative psionic aircraft.)

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry (user, 2026-12-11; not crushable)
## Produced at - Bio Portal
## Unit Prerequisite - player owns at least one **Psionic Amplifier** (factions/colonists/structures/psionic_amplifier.md)
## TurretAttributes - None
## AttackAttributes - **TBD** (user, 2026-12-11: undecided between none, a weak psionic attack and a real attack). Until decided: **no attack**.

## Abilities
All use **Ability Cooldowns** (systems/mechanics/ability_cooldowns.md): no energy, each on its own timer. **Groupable false** (designer reading: abilities used one Psion at a time, the caster rule; systems/controls/selection.md > No smart-casting).

### Disable
(user, 2026-12-11) Uses **Disable (tether)** (systems/mechanics/disable.md): a targeted unit cast on one enemy **ground vehicle** (wheeled, tracked, hover, Mech, DrillUnit on the surface; not infantry, not aircraft). For its duration the vehicle **can't move or fire** (fully shut down). It **breaks early** if the two are farther apart than the **leash**; the Psion is free to act meanwhile but must stay within it. It **holds while the Psion is in Preserve**.

### Phase Anchor and Phase Shift
(user, 2026-12-11) Uses **Anchored Teleport** (systems/mechanics/anchored_teleport.md): **Phase Anchor** launches a projectile toward a clicked point; it flies over everything. While it flies, **Phase Shift** teleports the Psion to wherever it is at that moment. If Phase Shift isn't used before the flight ends, it **fizzles**. Two abilities with two names (user); one cooldown, started by Phase Anchor.

### Preserve
(user, 2026-12-11) Puts the **Psion itself** in **stasis** (systems/mechanics/stasis.md: the same stasis as the Shield Battery's Stasis Shield): it can't act and nothing can affect it, for a short fixed time, **no early release**. A **Disable** it cast **holds** through it (user). Instant cast, no target.

**Placeholder stats** (designer, 2026-12-11, user's standing permission; tune in the numbers pass):
- Silhouette **32x32 su**; MaxHP **50**; MaxShields **50**; PointArmor **0**, FullArmor **0**; SightRange **7 grid units**; **Groupable false**; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HeavyInfantry]: TurnRate 180°/frame; Acceleration and Deceleration infinite; MaxSpeed **5 su/frame** (as the Legionnaire).
- **Disable** (hotkey **R**): cast range **5 grid units**; duration **5 s (80 frames)**; LeashRange **8 grid units** (edge to edge); Cooldown **20 s (320 frames)**.
- **Phase Anchor** (hotkey **F**, then left-click a point): projectile speed **16 su/frame**; MaxDistance **8 grid units** (512 su: a full flight takes 32 frames, 2 s); Cooldown **15 s (240 frames)**.
- **Phase Shift** (hotkey **F** again: while a projectile is in flight, the F button **becomes Phase Shift**, so the player presses F, clicks, then F to jump; designer reading).
- **Preserve** (hotkey **D**): **3 s (48 frames)** of stasis; Cooldown **30 s (480 frames)**.
- Cost: Bio Portal, **150 Space Crystals, 400 frames (25 s)**; hotkey **E** (greyed "Requires a Psionic Amplifier" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** while it has no attack (Q Move, E Hold Position, S Patrol, X Stop), plus **R: Disable**, **F: Phase Anchor / Phase Shift**, **D: Preserve**. Right-click: as an unarmed unit (Move; Follow on a unit).
