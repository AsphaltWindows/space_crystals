# 0492 — Prism: queued thrusts can't exceed the charges left

- **Date**: 2026-11-28T16:45:00-05:00
- **Answers**: Q0198
- **Docs**: `factions/syndicate/units/prism.md > Placeholder stats` (new line after Thrust)

## What changed and why
The user chose option (b). Charges never come back, so a thrust beyond the charges left could never happen. Each thrust given or queued **claims** one remaining charge.
- Once every charge left is claimed, **R greys out**, and further Shift-clicks are refused with the unavailable-command feedback.
- A charge is still **spent only when its thrust starts**.
- A queued thrust that is cancelled releases its claim, by a new order without Shift or by Stop.

0434's "three thrusts, then R greys out" now happens once three are queued, not once three have been spent.

## Implementation impact
- **Greying out:** R greys when the claimed count equals the charges left.
- **Releasing claims:** claims are released when the queue is cleared.
- **Removed:** the "thrust with no charge ends at once" path. It can no longer happen.

## Verification
1. With 3 charges, R + Shift-click three points. R greys at once, and a fourth Shift-click is refused.
2. Press Stop after the first burst. R is available again, with 2 charges left.
