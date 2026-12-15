# Psion

(Named by the user, 2026-12-11, tentatively ("Psion is good maybe"). Was the Bio Portal's unnamed "psionic unit".)

(user, 2026-12-11) The Colonists' **psionic infantry**: a **slippery anti-vehicle disruptor**. It **shuts down a ground vehicle** with a psionic tether (**Disable**), gets in and out with a **two-stage blink** (**Phase Anchor**, then **Phase Shift**), and saves itself by putting **itself in stasis** (**Preserve**), during which its Disable holds. Every ability runs on its **own cooldown**; it has **no energy**. All its abilities are **Shift-queueable** (user, 2026-12-12; Phase Shift only once Phase Anchor has actually launched). Between abilities it fights with a **strong melee attack** (user, 2026-12-12), so its kit pulls it in close: blink next to a vehicle, Disable it (a disabled vehicle can't fire back) and cut it down.

(Design note, user, 2026-12-11: an AoE psionic caster was also considered, since the Colonists have little ground area damage; the user preferred this unit for the infantry, partly to avoid a copy of another game's psionic caster. Area damage may come from another unit, e.g. the tentative psionic aircraft.)

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry (user, 2026-12-11; not crushable)
## Produced at - Bio Portal
## Unit Prerequisite - player owns at least one **Psionic Amplifier** (factions/colonists/structures/psionic_amplifier.md)
## TurretAttributes - None
## AttackAttributes
(user, 2026-12-12) A **strong melee attack**: **slower than the Legionnaire (Sabre)'s but more damage per hit**, with a **relatively low cooldown**, so it stays a real fighter between abilities. A general-purpose attack, not limited to vehicles.
- AttackType: **FullyConnected (Melee)** (systems/combat.md > Melee): reach 8 su, as every melee attack for now.
- TargetDomain: **Ground** (melee).
- TargetType: SingleTarget. (No Attack Ground: FullyConnected needs a unit target.)
- **Upgrades**: the Fusion Core's **energy weapon upgrades**, as the Legionnaire (Sabre)'s melee weapon (designer reading; factions/colonists/structures/fusion_core.md > Research).

## Abilities
All use **Ability Cooldowns** (systems/mechanics/ability_cooldowns.md): no energy, each on its own timer. **Groupable false** (designer reading: abilities used one Psion at a time, the caster rule; systems/controls/selection.md > No smart-casting).

### Disable
(user, 2026-12-11) Uses **Disable (tether)** (systems/mechanics/disable.md): a targeted unit cast on one enemy **ground vehicle** (wheeled, tracked, hover, Mech, DrillUnit on the surface; not infantry, not aircraft). For its duration the vehicle **can't move or fire** (fully shut down). It **breaks early** if the two are farther apart than the **leash**; the Psion is free to act meanwhile but must stay within it. It **holds while the Psion is in Preserve**.

### Phase Anchor and Phase Shift
(user, 2026-12-11) Uses **Anchored Teleport** (systems/mechanics/anchored_teleport.md): **Phase Anchor** launches a projectile toward a clicked point; it flies over everything. While it flies, **Phase Shift** teleports the Psion to wherever it is at that moment. If Phase Shift isn't used before the flight ends, it **fizzles**. Two abilities with two names (user); one cooldown, started by Phase Anchor.

### Preserve
(user, 2026-12-11) Puts the **Psion itself** in **stasis** (systems/mechanics/stasis.md: the same stasis as the Shield Battery's Stasis Shield): it can't act and nothing can affect it, for a short fixed time, **no early release**. A **Disable** it cast **holds** through it (user). Instant cast, no target.
- **Shift-queueable** (user, 2026-12-12): Shift + Preserve adds a Preserve step to the order queue, used when its turn comes (if the cooldown is ready; else dropped with the refusal feedback). **When it goes off, the orders queued behind it are dropped**, with the unavailable-command feedback, **because the Psion is now in stasis** and can't carry them out (user, 2026-12-12; Q0253; the general stasis rule: systems/mechanics/stasis.md > Orders are dropped). The Psion is idle when the stasis ends.
- **Pressed without Shift**, likewise (user, 2026-12-12): the Psion's orders are dropped as it enters stasis, and orders given during the stasis are refused (stasis.md > Orders are dropped). Preserve always leaves the Psion **idle** when the stasis ends. No longer an exception: every stasis drops orders.

**Placeholder stats** (designer, 2026-12-11, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +3 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 / +1 armour (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **32x32 su**; MaxHP **50**; MaxShields **50**; PointArmor **0**, FullArmor **0**; SightRange **7 grid units**; **Groupable false**; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HeavyInfantry]: TurnRate 180°/frame; Acceleration and Deceleration infinite; MaxSpeed **5 su/frame** (as the Legionnaire).
- **Disable** (hotkey **R**): cast range **5 grid units**; duration **5 s (80 frames)**; LeashRange **8 grid units** (edge to edge); Cooldown **20 s (320 frames)**.
- **Phase Anchor** (hotkey **F**, then left-click a point): projectile speed **16 su/frame**; MaxDistance **8 grid units** (512 su: a full flight takes 32 frames, 2 s); Cooldown **15 s (240 frames)**.
- **Phase Shift** (hotkey **F** again: while a projectile is in flight, the F button **becomes Phase Shift**, so the player presses F, clicks, then F to jump; designer reading).
- **Preserve** (hotkey **D**): **3 s (48 frames)** of stasis; Cooldown **30 s (480 frames)**.
- Attack: Damage **30 per hit**; Range melee (8 su reach); **Aim 4, Firing 4, Cooldown 2, Reload 6**: one hit every **16 frames (1 s)**, **30 damage per second** before armor (Legionnaire (Sabre): 15 every 12 frames, 20 per second).
- Cost: Bio Portal, **150 Space Crystals, 400 frames (25 s)**; hotkey **E** (greyed "Requires a Psionic Amplifier" until one stands).
- ObjectInterfaceState: **BasicCombatUnitInterfaceState** (Q Move, E Hold Position, A Attack, S Patrol, X Stop; no W Reverse, no D Attack Ground), plus **R: Disable**, **F: Phase Anchor / Phase Shift**, **D: Preserve** (D is free: a melee attack has no Attack Ground). Right-click: as a combat unit (Attack on an enemy; Move otherwise).
