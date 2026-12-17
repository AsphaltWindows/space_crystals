# 0814 — Arena: a test mode for fights

- **Date**: 2026-12-17T07:20:00Z
- **Answers**: —
- **Docs**: `core/arena.md` (new); `core/game_flow.md > Main Menu`; `README.md`

## What changed and why
The user wants an **Arena**: a mode for testing fights without playing whole games. The user acknowledged it is a big request. It's reached from a new **Arena** entry in the main menu.

**Setup:**
- Two sides, each with a faction.
- The player **chooses a map** and **places each side's units and defensive structures by hand**, as in the map editor. Structures can hold occupants.
- Each side's **research is set in full**: level lines 0–3, one-offs on or off, and Cults augmentation levels per unit.
- A **running cost total** per side shows the army (Space Crystals, plus Flux and Recruits) with the research cost **listed separately**.

**The fight:**
- The player plays one side against a **combat AI** with two modes, **attack-move** and **hold position**.
- Smarter micro comes later. The user will play sample fights first, then pick out micro techniques to add.

**After a fight:** results, **Restart**, **Edit** (back to the setup), and **Save / Load** setups by name.

## Implementation impact
- New: the menu entry, the setup screen (map choice, placement editor, research panel, cost totals), the combat AI's two modes, the results screen, and saved setups.
- Designer readings (see the doc) to flag if any are unworkable:
  - structures are placed complete and powered;
  - army size limits don't apply;
  - nothing moves until the player starts the fight;
  - the fight ends when one side has nothing left.
- **Open for the user**: vision (full map or fog of war), and casters' starting energy.
- Priority is the Director's call. The user's purpose is faster testing of today's numbers.

## Verification
1. From the main menu, open the Arena, pick a map, and place 6 Peacekeepers for side 1 and 4 Guards for side 2.
2. Set side 2's Laser Weapons to level 2. The cost totals read 420 and 500, with side 2's research listed separately.
3. Play side 1 against attack-move. When the fight ends, results show.
4. Restart replays the same fight. Edit returns to the setup unchanged. A saved setup loads back identically.
