# 0605 — Launch Talons on a remembered enemy structure

- **Date**: 2026-12-13T15:45:00Z
- **Answers**: Q0255
- **Docs**: `factions/colonists/units/carrier.md > Launch Talons`

## What changed and why
(user, option a) Launch Talons on an enemy structure remembered in the fog is valid: the Talons Attack it at its remembered place. The launch stops for it only when it is destroyed or the player sees its place without it, as a rally point on an enemy structure is kept. Enemy units keep 0590's rule (stop when it dies or leaves sight).

## Implementation impact
- Matches the Director's assumption; no change if built as (a).

## Verification
- Launch on a remembered enemy building in the fog: all Talons stream out and fly to it. Destroy it (or scout its spot and find it gone) mid-stream: the remaining Talons stay aboard.
