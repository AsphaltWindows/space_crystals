# 1062 — Subterranean Transport: no reversing while burrowed

- **Date**: 2026-12-25T07:56:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/subterranean_transport.md > No reversing underground` (new)
  - `systems/units.md > DrillUnit > CanReverse`
  - `systems/controls/commands.md > Reverse`

## What changed and why
The user ruled that the Subterranean Transport **can't reverse while underground**. Above ground it reverses like any tracked vehicle. It is the only DrillUnit, so the DrillUnit base now reads "CanReverse: true, above ground only".

## Implementation impact
- While burrowed, the **Reverse order is not available** to the Transport. It drives forwards only, including its turning law and the blocked-turn push (1049).
- Surfaced, Reverse works as for every tracked vehicle (0992, 1007).
- Its panel (`Q Move, X Stop, R Burrow / Surface, F Unload All`) doesn't list Reverse yet. That gap is being raised with the user.

## Verification
- With a burrowed Transport selected, no Reverse order can be given: the command is absent or unavailable, using the usual unavailable-command feedback.
- After surfacing, a Reverse order backs it up.
