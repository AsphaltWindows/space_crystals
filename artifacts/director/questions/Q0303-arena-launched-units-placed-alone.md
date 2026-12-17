# Q0303 — Can a Drone Operator's drones or a Twister's mines be placed on their own in the Arena?

- **Date**: 2026-12-17T07:25:00Z
- **Blocking**: no. Proceeding on the rules as built: any unit kind may be placed, and a placed drone counts toward its side, since only a launched drone is tied to its launcher.
- **Docs**: `core/arena.md > Setup` (What can be placed), `core/arena.md > After a fight` (When it ends), `factions/gdo/units/drone_operator.md`, `factions/gdo/units/twister.md`

## Question
May the setup place the objects a unit normally launches or lays on their own, without that unit: the Drone Operator's drones and the Twister's mines? If so, does a drone placed this way count toward its side, unlike a launched one?

## Context
`core/arena.md > Setup` lets the player place units and defensive structures. `> When it ends` says launched drones and mines don't count, since none can win alone.

In the build, the Drone Operator's drones are a unit kind. They come into a game only from the Drone Operator's stock, launched on a tether with a leash and a battery. The Twister's mines come only from the Twister's stock.

The Arena's validation allows any unit kind. So the setup can place a drone, or perhaps a mine, with no Drone Operator or Twister. A drone placed this way has no tether. The end-of-fight rule leaves out drones with a tether, so this drone counts, and a side with only such drones left has not lost.

## Options
- **A. As built**: anything may be placed; a placed drone counts as a unit, and a placed mine doesn't count. Implementation: none.
- **B. Not on their own**: drones and mines come only with their launcher, from its stock. Implementation: the placement check refuses those kinds, with a test.
- **C. On their own, but never counting**: a placed drone or mine is placeable but counts as a launched one. Implementation: the end-of-fight count leaves out those kinds whatever their tether.
