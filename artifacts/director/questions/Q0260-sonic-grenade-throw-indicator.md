# Q0260 — Which command indicator does the Sonic Grenade's throw show?

- **Date**: 2026-12-14T01:25:53-05:00
- **Blocking**: no — proceeding on assumption: a Location indicator at the aimed spot, green (a placeholder in the client, a one-line change either way)
- **Docs**: `systems/controls/hud.md > CommandIndicators > Indicator assignments`; `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`

## Question
When the player orders a Sonic Grenade throw (R, then a left-click on a spot), which command indicator marks the order: its type (Location at the spot, or none) and its color?

## Context
The throw is built as an order (0610): out of range, the Grenadier walks into range, then throws at the spot, and it can be Shift-queued, so the order stays on the unit for a while like a move or an Attack Ground. The indicator table names Move, Attack, AttackMove, AttackGround, Patrol, Reverse, Enter, Relay, Lay Mine, Deploy, the gathering commands and rally points, but no ability aimed at a spot. The color language: green peaceful movement, red hostile target, orange aggressive movement. The burst slows every infantry unit in the circle, the thrower's own side included, and does no damage.

## Options
- **(a) Location, red, as AttackGround**: the throw is aimed at a spot like an attack on the ground. A one-line change in the client.
- **(b) Location, green, as Lay Mine**: a spot the unit goes to act at, not damage. What the client shows now (a placeholder).
- **(c) No indicator**: as for an ability cast at once. The order would then show nothing while the Grenadier walks into range.
