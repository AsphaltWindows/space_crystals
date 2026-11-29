# 0509 — A group of Prospectors deploys by the Drones' rule

- **Date**: 2026-11-29T11:30:00-05:00
- **Answers**: Q0215
- **Docs**:
  - `systems/controls/selection.md > Groupable workers used up by a build`
  - `systems/controls/interface.md > AwaitingTarget > Exception, Drones`
  - `factions/gdo/units/prospector.md > Placeholder stats`

## What changed and why
The user chose option 1, as built. The Prospector stays Groupable, and its Deploy into Outpost follows the Drones' rule:
- a plain click sends the first Prospector in selection order;
- each Shift-click sends the next one without a deploy;
- placement ends once every Prospector has one.

## Implementation impact
None. Remove the GPb placeholder mark.

## Verification
With three Prospectors selected, press R and Shift-click three sites. Each Prospector takes one site, and placement then ends.
