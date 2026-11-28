# 0489 — Unfinished drop-offs take no deliveries

- **Date**: 2026-11-28T16:00:00-05:00
- **Answers**: Q0199
- **Docs**: `systems/mechanics/gathering.md > Job rules > Drop Off order` (clarified)

## What changed and why
The docs already answer this, with option (a), as built. `systems/mechanics/construction.md > Common rules` says a site under construction "does nothing but Cancel (no services ...)". A drop-off is a service, so an unfinished Storage takes no deliveries, just like an Egress Node under Warp In (0116) and a Tunnel under construction (0234). The gathering doc now says this for every faction.

So a **loaded** Recruit's right-click on an unfinished own Storage is resolved as if it were empty: it **assists** and **keeps its load**.

**Correction to 0487.** Its Verification 4 ("do the same with a loaded Recruit; it delivers its load") applies only to the damaged and the complete Storage. A damaged but completed Storage still takes deliveries, and the loaded Recruit delivers rather than repairs.

## Implementation impact
None; this matches the build. The placeholder marking for Q0199 can be removed.

## Verification
1. Right-click an unfinished Storage with a loaded Recruit. It assists and still carries its 2 crystals.
2. When the Storage completes, that Recruit's next delivery there counts.
