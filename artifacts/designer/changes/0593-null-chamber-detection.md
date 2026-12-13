# 0593 — Null Chamber buff detection: radius 4, for the whole buff

- **Date**: 2026-12-13T10:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/structures/null_chamber.md > Null Chamber Exit Buff`, Placeholder stats; `systems/mechanics/stealth_and_detection.md`

## What changed and why
The Null Chamber exit buff's detection, left TBD, is set (designer placeholders, accepted by the user):
- **DetectionRadius 4 GU**.
- Detection **lasts the whole buff** (20 s), like the sight bonus, so the buffed unit is a detector for the buff's duration.

## Implementation impact
- Buffed manned Syndicate units detect within 4 GU until the buff ends; re-exiting a Tunnel refreshes it, as for the rest of the buff.
- Every faction now has detectors; the detection pass is done.

## Verification
- A Syndicate Guard leaving a Tunnel with a Null Chamber owned reveals an invisible Observer or GDO mines within 4 GU for 20 s; after that they vanish again.
