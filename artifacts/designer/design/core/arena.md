# Arena

(user, 2026-12-17) A **test mode for fights**: the player sets up an army for each of two sides by hand, chooses which research each side has, then plays one side against a **combat AI** controlling the other. Its purpose is to **test units and numbers without playing out whole games**. Reached from the menus (core/game_flow.md > Main Menu; the user suggested putting it with the game setup, "maybe under skirmish", i.e. Custom Game; where exactly is open).

## Setup
- **Two sides.** Each side has a **faction** (designer reading: any of the four, both sides may be the same faction).
  - **A side's objects must be of its faction** ("at this point", user, 2026-12-17; Q0304: mixed factions may come later).
  - **Changing a side's faction clears that side's placed objects and research** in the same step; **Undo** brings back the faction and everything with it (user, 2026-12-17; Q0304).
- **No map** (user, 2026-12-17; Q0299; replaces "the player chooses a map"): the fight takes place on **an open combat arena**, a segment of open ground **outside any map**, not a game started on a map. It starts as flat, open ground with nothing on it (designer reading; its size is the Director's choice). **The player can shape its terrain** (user, 2026-12-17), e.g. raise high ground, to test elevation.
- **Tools: the map editor's** (user, 2026-12-17, option C): the Arena **reuses the map editor's terrain and placement tools** (core/map_editor.md) on its own blank ground, rather than having its own simpler set. It **stays separate from maps**: Arena setups are saved as Arena setups, not as maps, and the map editor has no test-fight mode.
- **Placement by hand** (user): the player **places each side's units and structures on the arena**, as in the map editor (core/map_editor.md). Designer reading: the normal placement rules apply; objects can be moved and removed during setup. **Facing** (Q0299): placed objects are turned as structures are in the map editor; a new one faces east until turned.
- **What can be placed** (user): **units and defensive structures**, with **occupants** for structures that hold units.
  - **Defensive structures** (user, 2026-12-17; Q0299): the structures that **fight**: those with a weapon of their own (turrets), those whose occupants fire from inside (Bunker, Garrison), and structures that **act on units in a fight**, with or without energy (Shield Battery, Laser Battery, Shrine, and the GDO's **First Aid Tent**, which heals: user, 2026-12-17; Q0302). Not producers, refineries, research buildings and the like.
  - **Syndicate Tunnels and their expansions** (user, 2026-12-17): **Tunnels**, with the **Null Chamber** and the **Vault**, can be placed too, so the Tunnel Network's part in a fight (transit, Insight on exit, re-arming) can be tested. Confirmed by the user (2026-12-17; designer readings): a placed Tunnel's **tier** is **chosen in the setup** (as structures are turned), and the Network's tier rules apply; units can be placed **inside the Tunnel Network** as occupants.
    - **Expansions stand as in a game** (user, 2026-12-22; Q0313): a Null Chamber or Vault must stand **inside the Tunnel Area of a placed Tunnel of its side**, and its **Tier Requirement** is met by **that Tunnel** (the one whose area it stands in). "It should be up to the player to place things correctly": the setup refuses or flags a misplaced expansion and says why.
  - **Launched and laid objects** (user, 2026-12-17; Q0303): a Drone Operator's **drones** come **only with their operator**, from its stock, as in a game; they can't be placed alone. A Twister's **mines can be placed on their own** (e.g. a pre-laid minefield), since mines stay on the map without their Twister; they still don't count toward a side having something left (After a fight > When it ends).
  - Structures are placed **complete and working**: powered where power applies (Q0299). **Syndicate structures that need a parent Tunnel need one in the Arena too** (user, 2026-12-22; replaces Q0299's "work without one"): e.g. the **Laser Turret fires only while a placed Tunnel of its side encloses it**, as in a game.
  - **Aircraft** start in the air, fully armed; with no Airfield they don't rearm (an Airfield isn't a defensive structure) (Q0299).
- **A side starts with no resources** (no Space Crystals, Supplies or others): the army is what is placed (Q0299).
- **In-fight purchases are free** (user, 2026-12-17: costs of things that can be bought during combat, such as Bunkers and First Aid Tents built by a Field Engineer, Buy Mine and Build Drone, "should be fully covered/subsidized somehow", "because these can be used during combat and could require some testing"; the user accepted either a free rule or a budget, and the designer's recommendation, free, was taken):
  - anything bought or built during a fight **costs nothing** but takes its **normal time**;
  - the **results** show what each side would have spent in the fight;
  - **repairs are free too, and counted** in the would-be spending; a **cancelled** purchase counts **net** of its refund (only what would really have been kept) (user, 2026-12-22; Q0314);
  - a side can **build only what the Arena lets you place** (e.g. a Field Engineer can build a Bunker or a First Aid Tent, not a Barracks), so a fight test doesn't turn into base building (designer's limit, part of the recommendation).
- **Research per side** (user): **everything research can change**:
  - the **level** (0–3) of every level line (weapon and armour upgrades);
  - every **one-off** research (e.g. Long Barrels, Reinforced Barrels, Fervor, Preservation), on or off;
  - for the **Cults**, each placed Cults unit has **Enhanced Constitution and Improved Metabolism on or off**; how strong they are follows the side's Temple levels in its research (factions/cults/augmentation.md; Q0299).
- **Army size limits** (Unit Control, Tunnel Space, Beacon Capacity) don't apply in the Arena (designer reading).

### Running cost totals
(user) While setting up, each side shows a **running total of what its army would cost**:
- **Army**: the units and structures placed (Space Crystals, plus **Flux**, **Recruits** and **Supplies** where something costs them, each listed as its own figure), and the price of each Cults unit's augmentations (bought per unit) (Q0299). **Placed Tunnels cost what building them in a game would** (user, 2026-12-22; Q0313): the construction scale (0, 1, 2… Supplies by Tunnels already owned) plus each tier's upgrade cost to its placed tier (factions/syndicate/tunnels.md > Cost Scaling).
- **Research**: the selected research (the Temple's augmentation levels included), **listed separately** from the army (user), not added into it.

## The fight
- **The player chooses which side to play**; the **combat AI** plays the other (designer reading: chosen in the setup).
- **Starting**: nothing moves until the player starts the fight (designer reading).
- **Combat AI modes** (user), chosen per fight:
  - **Attack-move**: its units attack-move at the player's army.
  - **Hold position**: its units hold where they were placed, e.g. to test attacking defences.
  - **Smarter micro later** (user): after playing sample fights against attack-move, the user will pick out **basic micro techniques** from how the units feel, and the combat AI is extended with them then. Not designed yet.

- **Hidden objects stay hidden** (Q0299): full vision shows every tile, but underground, burrowed and cloaked units and mines are still revealed only by detection, as in a game.
- **Leaving mid-fight** (Q0299): the in-game menu offers **Restart**, **Edit** and **Quit** during a fight too, so a stalled fight (e.g. two sides holding position out of reach) can be ended.

## After a fight
(user) **Restart**, **Edit**, **Save** and **Load**:
- **When it ends** (Q0299): when one side has **nothing left**: no units or structures, counting units inside structures. **Mirage illusions, launched drones and mines don't count** (none can win alone), so a side with only those left has lost.
- **Results**: the winner, each side's survivors with their HP (units inside structures included: Q0299), the time the fight took, and what each side **would have spent** on in-fight purchases.
- **Restart**: the same fight again from its starting setup.
- **Edit**: back to the setup, with everything kept.
- **Save** and **Load** setups **by name**, so the player can keep a set of standard test fights (designer reading: armies, placement, research, energies and AI mode are all saved).
- **Unsaved changes are protected as in the map editor** (user, 2026-12-17; Q0305): with unsaved changes, **Load** and **closing the window** take a second click (the status line explains why), and **Main Menu** asks **Save, Discard or Cancel**. Changing the side played or the AI's mode counts as a change.

## Vision and energy
- **Vision** (user, 2026-12-17): **both sides see the whole map**, "for now". So units that out-range their own sight (e.g. the Rocketman) can use their full range without a spotter in the Arena.
- **Casters' starting energy** (user, 2026-12-17): **set per caster by clicking on it** during setup (Disciples, Psions, Prayer-mobiles and the like): clicking selects it and shows its energy as a number; the player types a value from 0 to its maximum. It shows its normal starting energy until changed (Q0299, the Director's proposal).
