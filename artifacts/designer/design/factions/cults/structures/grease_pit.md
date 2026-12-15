# Grease Pit

(Renamed by the user, 2026-12-14: **Grease Pit**, formerly the **Machine Shop**, to tell it apart from the Junkyard; a scrappy workshop for vehicle and aircraft upgrades.)

Tier 2 support building of the Tech/Weaponry branch (sits beside the Junkyard). Researches upgrades for vehicles and aircraft. **Unlocks the Bastion** at the Junkyard (user, 2026-11-28; factions/cults/units/bastion.md).

## Faction - TheCults
## Constructed by - Recruit
## TechPrerequisite - player owns at least one Junkyard

Size, armor and other stats: see Placeholder stats below. Space Crystals cost and construction time are listed under the Recruit's Constructs list (see Recruit > Building).

## Research
(user, 2026-12-14) Two **armour level lines of 3 levels** and one-offs (below). Research follows core/tech_and_research.md > Research, including the Cults exception: staffed by Recruits (right-click own Grease Pit with Recruits selected → Enter Grease Pit). Upgrades apply to existing units too.

### Welded Armor
(named by the user, 2026-12-14) **Vehicle armour**: raises PointArmor and FullArmor of every Cults **vehicle**: **Seeker**, **Hand of Heaven**, **Bastion**, **Prayer-mobile**.

### Aircraft Plating
(named by the user, 2026-12-14) **Aircraft armour**: raises PointArmor and FullArmor of every Cults **aircraft**: **Sparrow**, **Pilgrim**.

Per-level bonus: in each unit's own stats (**Upgrades per level**; core/tech_and_research.md > Upgrade stats).

### Blight Payload
(user, 2026-12-14) A **one-off** that **unlocks the Hand of Heaven's Blight Payload**, a toxin missile it can toggle to (factions/cults/units/hand_of_heaven.md > Payloads; systems/mechanics/blight.md). (The research carries the payload's name: designer reading.)
- **Requires**: nothing beyond the Grease Pit (designer reading).
- **Placeholder** (designer, 2026-12-14): **150 Space Crystals**, BaseResearchTime **960 frames (60 s)**.

### Last Resort
(user, 2026-12-14; named by the user) A **one-off** that unlocks **Last Resort** for the **Seeker** and the **Sparrow**: a targeted suicide charge that explodes on contact (systems/mechanics/suicide_charge.md; factions/cults/units/seeker.md, sparrow.md > Last Resort).
- **Requires**: nothing beyond the Grease Pit (designer reading).
- **Placeholder** (designer, 2026-12-14): **150 Space Crystals**, BaseResearchTime **960 frames (60 s)**.

### Level requirements
(user, 2026-12-14) Each level needs the previous one completed (core/tech_and_research.md > Research Prerequisites), plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Welded Armor | the Grease Pit | nothing more | nothing more |
| Aircraft Plating | the Grease Pit | a **Scrap Hangar** | a **Scrap Hangar** |

A required building counts once Recruits have finished it; checked only when the level is queued.

### Costs
**Placeholder values** (designer, 2026-12-14, as Gun Tuning; Space Crystals only; times are BaseResearchTimes, with 1 Recruit): level 1 **100 SC**, 960 frames; level 2 **175 SC**, 1200 frames; level 3 **250 SC**, 1440 frames. The same for both lines.

### Panel
(designer reading, as the Gunworks)
- **Q: Welded Armor**, **W: Aircraft Plating**: each shows its line's next level and queues it; greyed with the reason while a requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **E: Blight Payload**, **R: Last Resort**: each queues its one-off; gone while queued and once researched.
- **A/S/D/F** release one Recruit of a kind, **V: Eject All**; **X: Cancel Upgrade**.

**Placeholder stats** (designer, 2026-11-26, at the user's request: provisional numbers so the Director can implement; tune in the numbers pass):
- Size 2x2; SymmetryType ABAC, **EntranceSide B, ExitSide C** (like the Armory; user rule 2026-11-26, Q0116: research buildings have an entrance and an exit, and staff leave one at a time); MaxHP 300; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true.
- Cost and time: Recruit > Constructs (150 SC, 480 frames).
- Recruit staffing capacity 4; research queue 5. **Recruits can enter it** now that its research is designed (2026-12-14; was not enterable, Q0093/0319): panel under Research > Panel.
