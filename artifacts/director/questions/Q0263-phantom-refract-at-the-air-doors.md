# Q0263 — Can a Phantom cast Refract while descending into or rising out of an air door?

- **Date**: 2026-12-15T00:42:03Z
- **Blocking**: no — proceeding on the literal reading: the Phantom can cast it at the air doors (only the Specter is refused there), and its Refract ends as it enters the network.
- **Docs**: `factions/syndicate/units/specter.md > Refract (ability)`; `factions/syndicate/units/phantom.md > Refract (ability)`, `> Placeholder stats` (At the air doors); `systems/mechanics/refract.md`

## Question
While a Phantom descends into a Tier 3 Tunnel's air entry door, or rises out of its exit door (16 frames each), can it cast Refract?

## Context
Implementing Refract for the two aircraft (0636). The Specter's section says it can't be cast while inside the network or while landing or lifting off at the air doors, because it isn't flying then. The Phantom's section has no such line, but the Phantom also descends and rises vertically at the same doors (an air target meanwhile, on the map). Inside the network no unit can cast anything, so only the descent and the rise differ.

## Options
1. **As written:** the Phantom can cast it at the doors; the Specter can't. If it casts while descending, its Refract ends the moment it enters (0650), its cooldown already running.
2. **As the Specter:** neither aircraft can cast it while descending or rising; D is greyed then. The same gate condition covers both types.

Either is a small change. We are building option 1 now.
