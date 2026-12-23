# Q0325 — Does a seen enemy garrison's InfoPanel show its occupants?

- **Date**: 2026-12-23T10:17:00Z
- **Blocking**: no. Proceeding on the assumption that the default InfoPanel stands: a seen enemy Bunker shows its name, owner and live HP, and not its occupants.
- **Docs**: `core/entities.md > InfoPanel`; `core/vision.md > Visible > Objects seen by their edge`; `systems/mechanics/garrisoning.md`; `factions/gdo/structures/bunker.md`

## Question
When a player selects another player's garrison structure, such as an enemy Bunker, does its InfoPanel show who is inside?

## Context
We are implementing objects seen by their edge (0820). Its Verification 2 says that a lone Demolisher 8 grid units from an enemy Bunker's edge makes the Bunker selectable, and that the Bunker "shows live HP and occupants".

The design's default InfoPanel for another player's structure is name, owner and HP only (`core/entities.md > InfoPanel`). It allows a structure's own section to add more. Neither `systems/mechanics/garrisoning.md` nor `factions/gdo/structures/bunker.md` does. Nothing else in the design shows occupants to anyone but the owner.

As built, an enemy structure's InfoPanel shows name, owner and HP. Verification 2's live HP is being tested. The occupants have nothing to show them.

## Options
- **A. The default stands; "occupants" in 0820's Verification 2 was a slip.** No implementation beyond the current task.
- **B. A garrison shows its occupants to anyone who sees it**, live while it is seen, as an exception for garrisons written in `systems/mechanics/garrisoning.md`. This needs a small client task: the enemy-structure InfoPanel lists the occupants' icons. It also gives away what is inside a Bunker, which the default deliberately hides for production and queues.
- **C. A count only** (for example "3/4 inside"), not which units. This needs a small client task: one line in the enemy-structure InfoPanel. It reveals that the Bunker is manned and how heavily, but not with what.
