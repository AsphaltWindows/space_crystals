# 0991 — Artillery Rig phases

- **Date**: 2026-12-24T08:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (Deployed attack)

## What changed and why
The user set the 4 s cycle:

| Phase | Duration | Notes |
|---|---|---|
| Aim | 0.5 s | |
| Firing | 0.5 s | the shell's flight: the spot is locked at the end of Aim and the blast lands at the end of Firing. A 1 s window was "too long". |
| Cooldown | 1.5 s | the turret stays still |
| Reload | 1.5 s | |

Designer arithmetic: from near the middle of the 96 su blast, infantry can't escape in 0.5 s. Only units near the edge, or fast vehicles, get out.

## Implementation impact
New phase durations (the old ones were 16/16/8/64 frames at 16 fps).

## Verification
- The blast lands 0.5 s after the target spot is locked, and 1 s after the attack starts against a target already in the turret's arc.
- The Rig fires every 4 s.
