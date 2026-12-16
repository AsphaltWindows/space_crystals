# 0766 — Disciple: advancing an army with a chain of Disciples

- **Date**: 2026-12-16T22:50:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/disciple.md > Gameplay uses` (new)

## What changed and why
The user confirmed that **the Disciple can't move while channelling**, as written. The intended use is a **chain of Disciples** that advances an army: their clouds connect into one Shroud, as the existing rules already allow (clouds that touch or overlap share one buffer). Disciples are therefore meant to be fielded in numbers.

Two notes from the designer:
- Arithmetic: with a cloud radius of 3, Disciples up to 6 grid units apart give connected clouds.
- Reading, not yet confirmed: the chain leapfrogs, with the rearmost Disciples stopping and moving to the front.

## Implementation impact
None. Rules and numbers are unchanged. Existing behaviour that this use relies on:
- several Disciples' clouds connect;
- connecting clouds release their own buffers at once, then buffer together;
- a cloud lingers for 1.5 s after its channel ends.

## Verification
- Line up three Disciples 5 grid units apart and start Shroud on each. The clouds form one connected Shroud.
- Damage aimed at a unit under any of the three clouds is spread over all three.
- Stop the rear Disciple. Its cloud lingers for 1.5 s, then vanishes and releases its share.
