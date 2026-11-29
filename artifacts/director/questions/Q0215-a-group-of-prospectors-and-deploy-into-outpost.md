# Q0215 — Several Prospectors selected: who takes Deploy into Outpost?

- **Date**: 2026-11-29T04:20:00Z
- **Blocking**: no. Phase GPb builds the Drones' rule as a placeholder.
- **Docs**: `factions/gdo/units/prospector.md > Placeholder stats`; `systems/controls/selection.md > SelectionGroup` ("Groupable workers used up by a build"); `systems/controls/interface.md > AwaitingTarget[CommandType]` ("Shift while placing", "Exception, Drones")

## Question
With several Prospectors selected, which of them does Deploy into Outpost (R) go to, and what does Shift-placement do?

## Context
- **The Prospector is Groupable** (its placeholder stats), and its deploy uses it up: it becomes the Outpost and can't deploy again.
- **The selection doc** makes workers used up by a build Ungroupable, as the Agent is. The one exception it names is the Colonists' Drone, which is Groupable:
  - a plain click goes to the first Drone in selection order;
  - a Shift-click goes to the first one with no Deploy queued, and placement ends once every Drone has one.
- **The Prospector is in the same case as the Drone,** but the docs don't name it.

## Options
1. **(Built as the placeholder) The Drones' rule,** applied to the Prospector:
   - a plain click sends the first Prospector in selection order;
   - Shift-clicks send the next one without a deploy each time;
   - placement ends once every Prospector has one.
2. **Ungroupable,** as the Agent is. Each Prospector is selected and placed on its own (Tab), and a group's R isn't offered.
3. **Something else,** for example every selected Prospector driving to the one site, the first to arrive deploying.
