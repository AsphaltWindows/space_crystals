# Q0309 — Start jitter: what does a unit that is already walking do while it waits?

- **Date**: 2026-12-18T08:40:00Z
- **Blocking**: no. Proceeding on option A: it carries on as it was (walking its old path, standing or turning) for
  the 0, 1 or 2 frames, then takes its new path; nothing stops it.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter; Stopping; Turning)

## Question
An infantry unit already walking is given a new order by the player. During its start jitter of 0, 1 or 2 frames,
does it keep walking its old path, stop where it is and wait, or set off on the new path at once (no jitter for a unit
already walking)?

## Context
The rule says the unit waits before setting off on its new path, so that a group ordered together doesn't step in
lockstep. For a unit that stands, waiting is standing still. For a unit that walks, "waiting" can be read two ways,
and a group re-ordered while walking is common (a player redirecting an army).

At 32 frames a second the wait is at most 0.0625 s, a stride's fraction. Stopping mid-stride for it would show as a
stutter on every redirect; walking on for it would carry the unit up to two frames' steps along its old path before it
turns.

## Options
- **A. Carry on, then switch** (proceeding on this): for the wait, the unit's movement goes on as before the order
  (old path, standing, turning); then the new path starts. The new order is the unit's at once (its marker, the
  commands that read it). Implementation: the switch to the new path is delayed, not the order.
- **B. Stop and wait**: the unit stops at once (as on reaching its destination) and stands for the wait, then sets off.
  Implementation: the wait is a pause before the new path, for walking and standing units alike.
- **C. No jitter for a unit already walking**: only units standing when ordered wait. Implementation: the wait is
  drawn only for a unit that stands.
