# 1064 — Subterranean Transport: burrowing and surfacing drive it forward one length

- **Date**: 2026-12-25T08:11:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length` (new)

## What changed and why
The user described how the drill bit is used.
- The Transport **digs in where it stands**: Burrow needs no run-up.
- **Once committed** to burrowing or surfacing, it **moves forward exactly one of its own lengths** while it does so, drill bit leading.
- So it ends burrowed one length ahead of where it started, and surfaces one length ahead of where it was underground.

As a designer reading, the move goes straight ahead and is spread evenly over the burrow (or surface) time. Both orders stay Deploy-archetype orders: queueable, can't be cancelled once started, and the mode changes on completion (unchanged).

## Implementation impact
- **Burrow**: during the burrow time the Transport travels one length straight forward, then is underground at the end position. It stays visible and targetable on the surface until burrowing completes (unchanged, Q0251).
- **Surface**: during the surface time it travels one length straight forward and appears at the end position. It is visible and targetable from the start of surfacing (unchanged).
- **Not yet decided: a blocked strip ahead.** Being raised with the user now:
  - which ground the forward strip must pass (buildings, terrain tracked vehicles can't cross, units);
  - whether the surfacing reservation covers the whole strip.

  Until then, the surfacing checks (`> Surface`) apply at the start position as today.
- The burrow and surface times (48 frames at 16 fps, 3 s) and the Transport's length (72 placeholder) are reviewed later in its pass.

## Verification
- Burrow a surfaced Transport in the open. Over the burrow time it creeps one body length forward, nose first, and vanishes there.
- Surface it. It rises while moving one body length forward and ends there.
