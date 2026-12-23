# 0906 — The Prayer-mobile has its own movement values (no longer "as the Seeker")

- **Date**: 2026-12-23T03:30:00Z
- **Answers**: Q0323
- **Docs**: `factions/cults/units/prayer_mobile.md` (placeholder stats: FixedTurnRadiusMovement)

## What changed and why
The user: the Prayer-mobile "will have its own speed and stats". They will be set in its own numbers pass, which hasn't happened yet. The "as the Seeker" link is gone, so the Seeker's new movement (0881/0883) doesn't carry over.

Until that pass, **the values as built stand**:

| Value | |
|---|---|
| MinimumTurnRadius | 64 su |
| ForwardMaxSpeed | 96 su/s |
| ForwardAcceleration and Deceleration | 256 su/s² |
| ReverseMaxSpeed | 48 su/s |
| ReverseAcceleration | 128 su/s² |

This matches the Director's option B for now.

## Implementation impact
None. Keep the built values. They're placeholders, to be replaced in the Prayer-mobile's numbers pass.

## Verification
A Prayer-mobile drives at up to 96 su/s and reverses at 48 su/s, unaffected by the Seeker's changes.
