# Psion

(Named by the user, 2026-12-11, tentatively ("Psion is good maybe"). Was the Bio Portal's unnamed "psionic unit".)

(user, 2026-12-11) The Colonists' **psionic infantry**: a **slippery anti-vehicle disruptor**. It **shuts down a ground vehicle** with a psionic tether (**Disable**), gets in and out with a **two-stage blink** (**Phase Anchor**, then **Phase Shift**), and saves itself by putting **itself in stasis** (**Preservation**), during which its Disable holds. Every ability runs on its **own cooldown**; it has **no energy**. All its abilities are **Shift-queueable** (user, 2026-12-12; Phase Shift only once Phase Anchor has actually launched). Between abilities it fights with a **strong melee attack** (user, 2026-12-12), so its kit pulls it in close: blink next to a vehicle, Disable it (a disabled vehicle can't fire back) and cut it down.

**Role intent** (user, 2026-12-16): a **strong support fighter** that can **disable vehicles** and **enter and exit fights**.

**Gameplay uses** (user, 2026-12-16): **up to the player.** It is **probably the most versatile unit in the game so far**, and the one **most capable of entering and exiting combat on its own terms** (Phase Anchor / Phase Shift in and out, Preservation to survive, Disable to take a vehicle out of a fight). No single intended use is prescribed. Designer reading: the uses the kit allows include opening a fight for the army, fighting in the melee line, and raiding or hunting vehicles alone.

**Lore / theme** (user, 2026-12-16; **lore, not its gameplay use**):
- **Basically a commando.** A Psion is a member of Colonist society who has **committed to developing themselves in the martial arts**: as a **commander** (through **telepathic control**), in **hand-to-hand combat** ("hand to hand command", read as combat), and in **psionic powers**.
- **Employment**: Psions are **employed by various Colonist enterprises** when **high-touch military operations** are required.
- **Temperament**: **reasonably intelligent**, but with **a tendency to be a bit of loose cannons**. They **follow a code**, maybe not unlike the Japanese samurai code, and **want to prove themselves as great warriors**.
- **Few chances to prove it**: the opportunity is often short, because **most worlds the Colonists mine crystals from provide no resistance at all**, and don't even require the Psions' presence.
- **Look** (user, 2026-12-16): **the face is uncovered**, unlike the Legionnaire's closed helmet with its visor (the Art Director's Legionnaire concepts; artifacts/art_director/questions/A0004). The species' face shows (factions/colonists/overview.md > Look (species)). **Helmet or not is undecided** (user), between two looks:
  - **With a helmet** (open-faced): the face shows, the **hair doesn't**.
  - **Without a helmet**: the head is bare, with **some kind of dreadlocks, or fine tendrils / thick hair**.
- Designer note: "commander through telepathic control" is lore. No gameplay command ability follows from it unless the user adds one.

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
- **Weapon** (user, 2026-12-16): **a psionic weapon, a glaive**: a long-hafted blade, its strikes powered by the Psion's psionics. It is its **one weapon** (the reason for its tier-1 speed). Designer note: its reach is the shared melee 8 su like every melee for now, so the glaive's length is look only.
- **Upgrades**: the Fusion Core's **energy weapon upgrades**, as the Legionnaire (Sabre)'s melee weapon (designer reading; factions/colonists/structures/fusion_core.md > Research).

## Abilities
(user, 2026-12-14; replaces "all on cooldowns, no energy" of 2026-12-11) **Disable and Preservation use energy** (systems/mechanics/energy_and_effects.md > Energy pools: the Psion has an energy pool); **Phase Anchor / Phase Shift keeps its cooldown** (systems/mechanics/ability_cooldowns.md). Disable and Preservation have **no cooldown** now (designer reading of the user's split). The Psion is the first unit with both: each ability follows its own rule. **Psionic Resonance** (Psionic Amplifier one-off) raises its MaxEnergy. **Groupable false** (designer reading: abilities used one Psion at a time, the caster rule; systems/controls/selection.md > No smart-casting).

### Disable
(user, 2026-12-11) Uses **Disable (tether)** (systems/mechanics/disable.md): a targeted unit cast on one enemy **ground vehicle** (wheeled, tracked, hover, Mech, DrillUnit on the surface; not infantry, not aircraft). For its duration the vehicle **can't move or fire** (fully shut down). It **breaks early** if the two are farther apart than the **leash**; the Psion is free to act meanwhile but must stay within it. It **holds while the Psion is in Preservation**.

### Phase Anchor and Phase Shift
(user, 2026-12-11) Uses **Anchored Teleport** (systems/mechanics/anchored_teleport.md): **Phase Anchor** launches a projectile toward a clicked point; it flies over everything. While it flies, **Phase Shift** teleports the Psion to wherever it is at that moment. If Phase Shift isn't used before the flight ends, it **fizzles**. Two abilities with two names (user); one cooldown, started by Phase Anchor.

### Preservation
(Renamed from "Preserve" by the user, 2026-12-14.) **Tech gate: Preservation** (user, 2026-12-14; the Psionic Amplifier's one-off of the same name; checked continuously, so existing Psions gain it: core/tech_and_research.md > Tech Gates). Greyed "Requires Preservation" until researched.
(user, 2026-12-11) Puts the **Psion itself** in **stasis** (systems/mechanics/stasis.md: the same stasis as the Shield Battery's Stasis Shield): it can't act and nothing can affect it, for a short fixed time, **no early release**. A **Disable** it cast **holds** through it (user). Instant cast, no target.
- **Shift-queueable** (user, 2026-12-12): Shift + Preservation adds a Preservation step to the order queue, used when its turn comes (if it has enough energy; else dropped with the refusal feedback). **When it goes off, the orders queued behind it are dropped**, with the unavailable-command feedback, **because the Psion is now in stasis** and can't carry them out (user, 2026-12-12; Q0253; the general stasis rule: systems/mechanics/stasis.md > Orders are dropped). The Psion is idle when the stasis ends.
- **Pressed without Shift**, likewise (user, 2026-12-12): the Psion's orders are dropped as it enters stasis, and orders given during the stasis are refused (stasis.md > Orders are dropped). Preservation always leaves the Psion **idle** when the stasis ends. No longer an exception: every stasis drops orders.

**Placeholder stats** (designer, 2026-12-11, user's standing permission; tune in the numbers pass):
- **Upgrades per level**: **+4 Damage** (Energy Weapons; user, 2026-12-16; 25 → 37 at level 3; was +3, designer placeholder, 2026-12-14; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research; confirmed by the user, 2026-12-16).
- Silhouette near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was 36x36, before that the designer's 32x32); MaxHP **90** (user, 2026-12-16: the Legionnaire's 80 + 10; was 50); MaxShields **25** (user, 2026-12-16: personal shields; was 50, above the user's rule against handing out a lot of Shields: factions/colonists/overview.md); PointArmor **0**, FullArmor **0**; SightRange **7 grid units**; **Groupable false**; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HeavyInfantry]: TurnRate 90°/frame and the default stride (systems/units.md > StrideMovement; 2026-12-15); MaxSpeed **192 su/s** (3 grid units per second; **tier 1, the Grenadier's and Agent's**, faster than the Legionnaire's 176: user, 2026-12-16, "because he's only carrying 1 weapon"; systems/units.md > Infantry relationships > Base range and speed tiers; was 5 su/frame at 16 fps).
- **Energy** (designer placeholders, 2026-12-14): **MaxEnergy 200** (**250** with Psionic Resonance); starts at **50**; regenerates **0.75 per second** (as the Shield Battery and Transporter; **0.9375** with Psionic Resonance (user, 2026-12-16: max-energy upgrades raise regeneration by the same 25%: systems/mechanics/energy_and_effects.md > Energy pools)). No regeneration while in stasis, its own Preservation included (systems/mechanics/stasis.md > Energy in stasis).
- **Disable** (hotkey **R**): **50 energy** (user, 2026-12-14, placeholder); cast range **5 grid units**; duration **5 s (80 frames)**; LeashRange **8 grid units** (centre to edge, as weapon Range); no cooldown.
- **Phase Anchor** (hotkey **F**, then left-click a point): projectile speed **16 su/frame**; MaxDistance **8 grid units** (512 su: a full flight takes 32 frames, 2 s); Cooldown **15 s (240 frames)**.
- **Phase Shift** (hotkey **F** again: while a projectile is in flight, the F button **becomes Phase Shift**, so the player presses F, clicks, then F to jump; designer reading).
- **Preservation** (hotkey **D**): **75 energy** (user, 2026-12-14, placeholder); **3 s (48 frames)** of stasis; no cooldown.
- Attack: Damage **25 per hit** (user, 2026-12-16: "30 is a bit excessive"; was 30); Range melee (8 su reach); **cycle 1 s** (user, 2026-12-16), so **25 damage per second** before armor (Legionnaire (Sabre): 12 every 0.875 s, about 13.7 per second). **Phase split** (user, 2026-12-16): **more of the cycle in Reload rather than Cooldown than the Sabre's** (the Sabre's is half Cooldown); **Aim 0.156 s** (5/32), **Firing 0.125 s** (4/32), **Cooldown 0.3125 s** (10/32), **Reload 0.406 s** (13/32) (user, 2026-12-16: the designer's proposal; Aim and Firing as the Sabre's; systems/units.md > Infantry relationships > Phase splits; was Aim 4, Firing 4, Cooldown 2, Reload 6 frames at 16 fps).
- Cost: Bio Portal, **50 Essence + 150 Flux** (types: user, 2026-12-25, no Space Crystals; amounts: designer's proposal, accepted by the user, 2026-12-25; provisional: its 50 Space Crystals became 50 Essence; was **50 Space Crystals + 150 Flux**), **15 s** (user, 2026-12-17; was 150 Space Crystals, 25 s). **The first unit to cost Flux** (psionic weaponry needs Flux: factions/colonists/overview.md > Flux). Designer arithmetic: Flux is refined 1 Alloy + 1 Essence → 2 Flux, each from 1 Space Crystal, so 150 Flux is about 150 Space Crystals of raw crystals, plus the refinery chain (Alloy Furnace, Essence Refinery, Flux Reactor) and the Drones hauling between them; hotkey **E** (greyed "Requires a Psionic Amplifier" until one stands).
- ObjectInterfaceState: **BasicCombatUnitInterfaceState** (Q Move, E Hold Position, A Attack, S Patrol, X Stop; no W Reverse, no D Attack Ground), plus **R: Disable**, **F: Phase Anchor / Phase Shift**, **D: Preservation** (D is free: a melee attack has no Attack Ground). Right-click: as a combat unit (Attack on an enemy; Move otherwise).
