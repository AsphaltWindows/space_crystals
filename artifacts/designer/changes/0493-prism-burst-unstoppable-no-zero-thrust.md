# 0493 — Prism: bursts can't be stopped; a thrust at its own position is refused

- **Date**: 2026-11-28T16:55:00-05:00
- **Answers**: Q0200
- **Docs**: `factions/syndicate/units/prism.md > Placeholder stats` (two lines after the thrust-claims line)

## What changed and why
The user's decisions:
- **Point 1 (a), as built.** A burst always carries the Prism its full 3 GU. Move and Stop given during a burst steer only the slow drift. A new thrust, queued or not, waits for the burst to end before it starts and spends its charge. Charges are precious, so none is cut short.
- **Point 2 (b).** A thrust aimed at the Prism's own position has no direction. It is **refused** with the unavailable-command feedback, and no charge is spent or claimed. A misclick shouldn't burn one of three charges that never come back.

## Implementation impact
- **Point 1:** no change.
- **Point 2:** replace "thrust along its facing" with a refusal. It takes no claim (0492).

## Verification
1. Thrust, then press Stop at once. The Prism still travels the full 3 GU.
2. Thrust again mid-burst. The second thrust starts when the first ends.
3. Click R on the Prism itself. You get the refusal feedback, and the charge count is unchanged.
