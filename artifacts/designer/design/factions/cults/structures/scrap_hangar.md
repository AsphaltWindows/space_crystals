# Scrap Hangar

Tier 3 support building of the Tech/Weaponry branch (sits beside the Airstrip). Unlocks production of advanced aircraft at the Airstrip, and **researches Second Chance and Reliable Frames** (user, 2026-12-14; Research, below).

## Faction - TheCults
## Constructed by - Recruit
## TechPrerequisite - player owns at least one Airstrip

Size, armor and other stats: see Placeholder stats below. Space Crystals cost and construction time are listed under the Recruit's Constructs list (see Recruit > Building).

## Unlocks
Advanced aircraft at the Airstrip (TechPrerequisite on each), not yet designed:
- The **Pilgrim**, a large paratrooper plane (factions/cults/units/pilgrim.md; user, 2026-11-27)
- An airship/zeppelin

## Research
Research follows core/tech_and_research.md > Research, including the Cults exception: staffed by Recruits (right-click own Scrap Hangar with Recruits selected → Enter Scrap Hangar).

### Second Chance
(user, 2026-12-14; name from the designer's suggestions, picked by the user) A **one-off**: when a **Pilgrim is destroyed**, its **passengers survive** by **bailing out**, instead of dying with it (an exception to systems/mechanics/carrying.md > Carrier destroyed). **The Pilgrim's own crew (its pilots) still die** (user): only passengers are saved. Sparrows are not covered.
- **Destroyed in flight** (designer reading): every passenger bails out **at once** where the Pilgrim was, and falls as in a Paradrop (factions/cults/units/pilgrim.md > Carrying: an air target while falling, can't act, orders held), landing **below** on the nearest walkable spots around that point.
- **Destroyed while landed** (or taking off / landing on the runway; designer reading): the passengers come out around it at once, on the nearest free spots, as an Unload All.
- **Requires**: nothing beyond the Scrap Hangar (designer reading).
- **Placeholder** (designer, 2026-12-14): **150 Space Crystals**, BaseResearchTime **960 frames (60 s)**.

### Reliable Frames
(user, 2026-12-14; named by the user) A **one-off** raising the **MaxHP** of the **Sparrow** and the **Pilgrim**.
- Existing aircraft gain the extra MaxHP **and the same amount of HP** (designer reading, as augmentation's MaxHP rule: factions/cults/augmentation.md > HP when MaxHP changes): a full one stays full.
- **Requires**: nothing beyond the Scrap Hangar (designer reading).
- **Placeholder** (designer, 2026-12-14): Sparrow **50 → 70**, Pilgrim **600 → 800** (+40% each; user, 2026-12-14: "may be a bit much", to tune later); **150 Space Crystals**, BaseResearchTime **960 frames (60 s)**.

### Panel
(designer reading, as the Gunworks)
- **Q: Second Chance**, **W: Reliable Frames**: each queues its one-off; gone while queued and once researched.
- **A/S/D/F** release one Recruit of a kind, **V: Eject All** (README > Choosing Recruits, Release and Eject All); **X: Cancel Upgrade**.

**Placeholder stats** (designer, 2026-11-26, at the user's request: provisional numbers so the Director can implement; tune in the numbers pass):
- Size 3x3; SymmetryType **ABAC, EntranceSide B, ExitSide C** (designer, 2026-12-14, was AAAA: research buildings have an entrance and an exit, Q0116); MaxHP 450; PointArmor 1, FullArmor 9; SightRange 4 grid units; Groupable true.
- Cost and time: Recruit > Constructs (200 SC, 640 frames).
- Recruit staffing capacity **4**; research queue **5** (designer, 2026-12-14, as the Gunworks).
