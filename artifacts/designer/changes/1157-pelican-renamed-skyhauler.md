# 1157 — The Pelican is renamed the Skyhauler

- **Date**: 2026-12-26T05:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/gdo/units/pelican.md` → **`factions/gdo/units/skyhauler.md`**: title and name note.
  - Every mention renamed, in the same files as 1156:
    - `factions/gdo/economy.md`, `factions/gdo/overview.md`, `factions/gdo/structures/{propulsion_labs,arsenal}.md`;
    - `factions/gdo/units/{hornet,drone_operator}.md`, `factions/cults/units/pilgrim.md`;
    - `systems/controls/{commands,hud,interface}.md`;
    - `systems/mechanics/{carrying,aircraft_landing,hp_restoration}.md`.
  - Index lines: `README.md`, `factions/gdo/units/README.md`.

## What changed and why
The user changed their mind on the name: "let's start with just Skyhauler". **This replaces 1156's name "Pelican".** Everything else in 1156 stands: its lore, its look so far, and that the Supply Tower and Supply Delivery Station keep their names.

The rename is mechanical:
- the Pelican → the **Skyhauler**;
- AttachedPelican → **AttachedSkyhauler**, LandedPelican → **LandedSkyhauler**, PelicanInstanceState → **SkyhaulerInstanceState**;
- the Supply Tower's button reads **"Q: Build Skyhauler"**.

## Implementation impact
- **Rename in the build**: unit name, UI strings, the button label and the field names. Use "Skyhauler", not "Pelican" or "Supply Chopper".
- **No behaviour change.**
- **For the Art Director**: the unit is the **Skyhauler** (formerly the Supply Chopper, briefly the Pelican).

## Verification
- The Supply Tower's button reads "Build Skyhauler".
- The unit's panel shows "Skyhauler".
- No "Supply Chopper" or "Pelican" text remains in the game.
