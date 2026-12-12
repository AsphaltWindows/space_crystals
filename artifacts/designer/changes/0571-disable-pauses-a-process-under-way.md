# 0571 — Disable pauses a process under way

- **Date**: 2026-12-12T14:00:00Z
- **Answers**: Q0245
- **Docs**: `systems/mechanics/disable.md > Rules` (new bullet "A process under way pauses")

## What changed and why
When Disable lands on a ground vehicle in the middle of a process (deploying or undeploying, transforming, a DrillUnit burrowing or surfacing, a carrier unloading), the process **pauses where it is and resumes when the Disable ends**, as in stasis (user). Disable means fully shut down: a tethered vehicle can't complete a deploy, and a burrowing DrillUnit can't escape underground where Disable can't reach it. Rejected: finishing (lets a burrower escape), cancelling, refusing the Disable (gives vehicles windows of immunity).

## Implementation impact
- The Director's stated fallback (pause, as stasis) is the answer: reuse stasis's pause points for these processes.
- The Disable is not refused on a vehicle mid-process.
- On release, the process continues from where it paused, then the vehicle's kept orders resume.

## Verification
- Disable an Artillery Rig mid-deploy: it stays half-deployed for the duration, then finishes deploying.
- Disable a DrillUnit while it is burrowing: it stays at the surface, stuck mid-burrow, and can be attacked; once released it finishes burrowing.
- Disable a carrier mid-unload: no more passengers come out until it is released, then unloading continues.
