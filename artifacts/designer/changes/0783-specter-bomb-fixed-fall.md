# 0783 — The Specter's bomb keeps its fixed fall

- **Date**: 2026-12-17T01:30:00Z
- **Answers**: Q0295
- **Docs**: `systems/combat.md > AttackAttributes > ProjectileSpeed` (exception)

## What changed and why
The user chose option A. The Specter's bomb **keeps its fixed fall time**, whatever the distance, as the Specter's own design describes. It is dropped from nearly overhead, so its flight is the vertical fall. 0781's rule (travel time = distance ÷ speed) covers shots fired across the ground and now names this exception.

## Implementation impact
None. The build already does this.

## Verification
A Specter bomb lands the same fixed time after release, whether its target is directly below or slightly off to the side.
