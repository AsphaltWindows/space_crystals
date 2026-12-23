# Tech Prerequisites and Research

## Tech Prerequisites

A structure type may declare a **TechPrerequisite**: one or more structure types the player must own before construction of that structure can be started (e.g. "player owns at least one Barracks"). This applies to all factions.

### Counting Rule
A structure only counts toward a TechPrerequisite once it is **fully constructed and present on the map**:
- **GDO**: the building must have been placed. A completed building sitting in a constructor's ReadyToPlace slot does not count.
- **Syndicate**: the underground expansion must have finished construction.
- **Colonists**: the Warp In transformation must have completed. A Beacon still mid-transformation does not count. (Most Colonists buildings have no TechPrerequisites; the exceptions are defensive structures such as the Skysling and Plasma Turret — see factions/colonists/structures/README.md > Tech Model. The counting rule also applies to Colonists Unit Prerequisites.)
- **Cults**: the Recruits must have finished constructing the building.

Structures under construction (or awaiting placement) never satisfy a TechPrerequisite.

### Check Timing
The TechPrerequisite is checked only at the moment construction is **started** (queued at the constructor, Warp In begun, expansion construction begun, etc.). Options whose TechPrerequisite is not met are unavailable in the build menu.

### Losing a Prerequisite
If the player loses their last qualifying prerequisite structure:
- Already-completed structures that required it keep functioning normally.
- Constructions already started (including GDO buildings in progress or ReadyToPlace) continue and can be completed/placed normally.
- New constructions that require it cannot be started until the player again owns a qualifying (fully constructed) prerequisite structure.

### Research Prerequisites
(user, 2026-11-26; Q0117) A technology's prerequisites (previous level, required structures) follow the same rules: **checked only when it is queued**; losing a prerequisite structure afterwards **never cancels** research already queued or in progress. A next level can only be queued once the previous level has **completed**. The general principle: **losing a prerequisite never cancels or disables anything already started or finished**, for structures, units and research alike.

### Unit Prerequisites
A unit type's production option may also declare a TechPrerequisite: the structure(s) the player must own before that unit can be queued at its production building (e.g. the Cults Gunner, trained at the Armory, requires a Gunworks; Cults advanced aircraft, built at the Airstrip, require a Scrap Hangar). The unit is still produced at its normal production building — the prerequisite structure only unlocks the option. The same rules apply as for structures:
- **Counting Rule**: identical to the structure counting rule above.
- **Check Timing**: checked only when the unit is queued. Production options whose TechPrerequisite is not met are unavailable on the production building's panel.
- **Losing a Prerequisite**: units already queued or in production continue and complete normally; new ones cannot be queued until the player again owns a qualifying prerequisite structure.

## Tech Gates
(user, 2026-11-28; Q0190) A shared sub-mechanic for **an ability, effect or starting state that only works once the player has a tech** (a researched upgrade, or a structure owned). Any doc can mark something with one of:
- **Tech gate: <tech>**: unavailable until the player has that tech. A gated ability is shown greyed on the panel, naming the tech ("Requires <tech>"), as unmet TechPrerequisites are; a gated effect or starting state simply doesn't apply (e.g. without it a unit starts in its ungated state).
- **Tech gate: possible**: may be gated by a tech that isn't designed yet. **Build it ungated for now**, but as a gate that can later be switched on (no rework needed), and list it for the techs pass.
Whether the gate is checked once (e.g. when a unit is made) or continuously is stated with each gate; for starting states it is checked when the unit is made.

## Research

A structure type may offer **Research**: technologies that a player pays for once at that structure and that then apply to that player's eligible objects. The shared rules below apply to all factions. Individual factions may have exceptions, listed under Faction Exceptions.

### Shared Rules
1. **Once per player, applies everywhere**: a technology is researched once, at a specific structure type, and on completion applies to all of that player's eligible objects — both existing ones and ones created later (unless a faction exception says otherwise).
2. **Cost and time**: each technology has a resource cost and a research time. The cost is deducted when the technology is queued.
3. **Serial queue**: a research structure researches one technology at a time. Additional technologies can be queued behind it and are processed in queue order.
4. **No duplicates**: a technology cannot be queued or in progress at more than one structure at the same time. Once completed, it no longer appears in any research menu.
5. **Levels**: a multi-level research line is a chain of separate technologies, each requiring the previous level.
6. **Cancel**: cancelling a queued or in-progress technology refunds its full cost (standard **X: Cancel Upgrade** slot — removes the last entry in the research queue).
7. **Destruction**: if a research structure is destroyed, all of its in-progress and queued research is cancelled, with a full refund of each — the same as cancelling.
8. **Permanence**: completed research is permanent. Losing the structure afterward does not revoke it.

### Research buttons
(user, 2026-12-14; Q0265) One rule for every faction's research panels:
- **A level line with a level still to queue**: its button **shows the next level** and is **greyed** while the previous level is queued or in progress (it can't be queued until that level completes), or while a requirement is missing.
- **Nothing left to queue**: a **one-off**, or a line's **last level**, **disappears from the panel once queued**, and stays gone once completed. **Cancelling** it brings the button back. Rationale (user): a greyed button stands for the next level it will offer; a button with no next level has nothing to show.
- **Every building of that type** shows the same: while a technology is queued or in progress at one building, it is also gone from (or, for a line, shows greyed at) the others (shared rule 4).
- Unmet requirements still grey a button with its reason ("Requires …"), as before.

### Upgrade stats (every unit)
(user, 2026-12-13) **The per-level bonus of a level line is part of each unit's own stats**, not a single number for the whole line: a line's doc says **which** objects it upgrades; each of those objects lists **what it gets per level**:
- **Weapon lines**: **+x Damage per level** for **each** of its weapons the line applies to (user, 2026-12-14: a unit with more than one weapon lists a value for every weapon) (for an area weapon, the total Damage spread over the circle: systems/combat.md > AoEDamage).
- **Armour lines**: **+y PointArmor per level**; **FullArmor isn't upgraded separately**: it is **recalculated from the upgraded PointArmor** by the area rule (FullArmor = PointArmor × area ÷ light infantry area: systems/units.md > FullArmor) (user, 2026-12-22, following 0860; was **+y PointArmor / +z FullArmor per level**). Different units may get different amounts (user: e.g. some vehicles more than +1 FullArmor, and perhaps more PointArmor).
- Each level adds the bonus again (level 3 = 3 × the per-level bonus).
- Written in the unit's stats as e.g. "**Upgrades per level**: +2 Damage (Missile Weapons); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Vehicle Plating)".
- **In the stat templates** (user, 2026-12-14): it is a field of every Object Type, **UpgradesPerLevel** (core/entities.md > Object Type; systems/units.md > Unit), so every faction's units and buildings carry it once their faction's lines are designed.
- **Buildings too** (user, 2026-12-13: "same with the GDO building upgrades"): each building a line upgrades lists its own per-level bonus in its stats. (Starting placeholders follow the building armor rule, +1 to its n: +1 PointArmor, with FullArmor recalculated by the area rule (user, 2026-12-22; was +1 FullArmor per grid square of its size; core/entities.md > Building armor rule). A building may be given more or less.)

### Faction Exceptions

The Colonists have no exceptions: they follow the shared rules exactly.

#### Syndicate — Reserve Boosters is for new Prisms only
(user, 2026-12-14) The Orbital Command's **Reserve Boosters** (more thrust charges) applies only to Prisms **whose production completes after it is researched**, not to existing ones (factions/syndicate/structures/orbital_command.md > Research). Every other Syndicate technology follows shared rule 1.

#### Cults — no exception for retroactivity
(user, 2026-11-26; replaces "Cults stat upgrades are not retroactive") **All Cults stat upgrades apply to existing units**, as for every faction (shared rule 1), including augmentation improvements (factions/cults/augmentation.md > Research applies to everyone).

#### Cults — research is staffed by Recruits
A Cults research building only makes research progress while Recruits are inside it. Only Recruits can staff research (other Cults infantry cannot), mirroring the rule that only Recruits build.
- **BaseResearchTime**: each Cults technology's research time is defined as the time with exactly 1 Recruit inside.
- **Linear scaling**: effective research time scales down linearly with the number of Recruits inside — 2 Recruits halve it, 3 reduce it to a third, and so on (limited only by the building's staffing capacity). Same rule as Cults BaseConstructionTime Scaling.
- **Not consumed**: staffing Recruits are not used up by research.
- **Pauses when empty**: if no Recruits are inside, the in-progress technology pauses at its current progress (no decay) until Recruits return. Queued research waits likewise.
- Cost is still deducted on queue (shared rule 2); cancel and destruction refund in full (shared rules 6–7).
