# Arena

(user, 2026-12-17) A **test mode for fights**: the player sets up an army for each of two sides by hand, chooses which research each side has, then plays one side against a **combat AI** controlling the other. Its purpose is to **test units and numbers without playing out whole games**. Reached from the main menu (core/game_flow.md > Main Menu).

## Setup
- **Two sides.** Each side has a **faction** (designer reading: any of the four, both sides may be the same faction).
- **The map**: the player **chooses a map** (designer reading: from the same map list as Custom Game, core/game_flow.md > Custom Game > Map; start positions don't matter here).
- **Placement by hand** (user): the player **places each side's units and structures on the map**, as in the map editor (core/map_editor.md). Terrain, high ground and chokepoints can be part of a test. Designer reading: the normal placement rules apply (units on Traversible tiles, structures on valid footprints); objects can be moved and removed during setup.
- **What can be placed** (user): **units and defensive structures** (turrets, Bunkers, Garrisons and the like), with **occupants** for structures that hold units. Designer reading: structures are placed complete and working (powered where power applies).
- **Research per side** (user): **everything research can change**:
  - the **level** (0–3) of every level line (weapon and armour upgrades);
  - every **one-off** research (e.g. Long Barrels, Reinforced Barrels, Fervor, Preservation), on or off;
  - for the **Cults**, the **augmentation levels of each Cults unit** placed (factions/cults/augmentation.md).
- **Army size limits** (Unit Control, Tunnel Space, Beacon Capacity) don't apply in the Arena (designer reading).

### Running cost totals
(user) While setting up, each side shows a **running total of what its army would cost**:
- **Army**: the units and structures placed (Space Crystals, plus **Flux** and **Recruits** where a unit costs them, each listed as its own figure).
- **Research**: the selected research, **listed separately** from the army (user), not added into it.

## The fight
- **The player chooses which side to play**; the **combat AI** plays the other (designer reading: chosen in the setup).
- **Starting**: nothing moves until the player starts the fight (designer reading).
- **Combat AI modes** (user), chosen per fight:
  - **Attack-move**: its units attack-move at the player's army.
  - **Hold position**: its units hold where they were placed, e.g. to test attacking defences.
  - **Smarter micro later** (user): after playing sample fights against attack-move, the user will pick out **basic micro techniques** from how the units feel, and the combat AI is extended with them then. Not designed yet.

## After a fight
(user) **Restart**, **Edit**, **Save** and **Load**:
- **Results** when one side has nothing left (designer reading, proposed to the user): the winner, each side's survivors with their HP, and the time the fight took.
- **Restart**: the same fight again from its starting setup.
- **Edit**: back to the setup, with everything kept.
- **Save** and **Load** setups **by name**, so the player can keep a set of standard test fights (designer reading: armies, placement, research, map and AI mode are all saved).

## Vision and energy
- **Vision** (user, 2026-12-17): **both sides see the whole map**, "for now". So units that out-range their own sight (e.g. the Rocketman) can use their full range without a spotter in the Arena.
- **Casters' starting energy** (user, 2026-12-17, "maybe"): **set per caster by clicking on it** during setup (Disciples, Psions, Prayer-mobiles and the like). Designer reading: a placed caster starts at its normal starting energy until changed.
