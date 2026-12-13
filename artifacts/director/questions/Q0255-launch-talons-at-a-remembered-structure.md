# Q0255 — Launch Talons on an enemy structure remembered in the fog

- **Date**: 2026-12-13T01:20:00Z
- **Blocking**: no — proceeding on the assumption below (M8-CA1b2)
- **Docs**: `factions/colonists/units/carrier.md > Launch Talons`; `systems/controls/interface.md > Rally points on enemy objects`

## Question
Launch Talons clicked on an enemy structure the player remembers but doesn't see (in the fog): do the launched Talons Attack it, and does the stream keep going while it stays out of sight? When does the launch stop for such a target?

## Context
The doc says Talons launched on an enemy Attack it, and (0590) the launch stops if that enemy dies or leaves sight mid-stream. The rally rules distinguish units from structures: a rally on an enemy unit resets when it leaves sight, but a rally on an enemy structure stays on the remembered structure in the fog, since structures don't move. A remembered structure is out of sight from the start, so read literally the stop rule would end the launch at once.

## Options
- (a) **Attack it, as any enemy** (assumed): the Talons Attack the remembered structure, flying to where it is remembered. The launch stops for it as a structure rally ends: when it is destroyed or the player sees its place without it. An enemy **unit** stops the launch when it dies or leaves sight, as 0590 says.
- (b) **Attack-move to its remembered position**: treat a target out of sight as a location; the stream runs to the end.
- (c) **Refuse a launch on a target not in sight**, or stop at once.
