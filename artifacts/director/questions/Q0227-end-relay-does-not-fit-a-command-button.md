# Q0227 — "End Relay" doesn't fit a command button: what should the button show?

- **Date**: 2026-11-29T12:47:56-05:00
- **Blocking**: no. Proceeding with the built placeholder label "Halt"; the hint shows "Stop Relaying". The rest of 0516 (the Relay pointer) is built.
- **Docs**: `factions/syndicate/units/laser_battery.md > While relaying` (0516's label)

## Question
The Stop Relaying button's label is to read "End Relay", nine characters. A command button's label fits six characters at 720p. What should the button show?

## Context
- **How the panel is built** (the design gives no rule for labels):
  - every label is drawn at one size, a share of the screen's height;
  - a button is one cell of the command grid;
  - at 720p, a seventh character runs past the button's edge.
- **So every built label is six characters or fewer** ("PK", "Adv.", "Place", "Cancel", "Drones", "Halt"), and the full name is in the hint.
- **The check:** a test checks every label at seven screen sizes from 800×600 to 3840×2160, and "End Relay" fails it at 720p.

## Options
1. **A label of six characters or fewer:** for example "End", "Unlink" or "Unrel.". The panel is unchanged, and the hint keeps the full name.
2. **Labels on two lines where needed** ("End" over "Relay"): a change to the panel's look for every long label, and the label drawn smaller to fit two lines in the button.
3. **A smaller font for a long label only:** it fits, but stands out from its neighbours.
