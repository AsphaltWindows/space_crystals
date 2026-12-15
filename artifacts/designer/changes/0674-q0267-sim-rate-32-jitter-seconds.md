# 0674 — Q0267: 32 frames per second (after the tech work), then the start jitter; docs in seconds

- **Date**: 2026-12-15T00:00:00Z
- **Answers**: Q0267
- **Docs**:
  - `core/scale.md > SimulationFrame > FramesPerSecond`, `> Units in the design docs` (new)
  - `systems/units.md > StrideMovement > Rules` (Start jitter)

## What changed and why
The user:
1. **The simulation rate goes to 32 fps** (your recommendation), **but only after you've finished the tech/upgrade work in flight**, so a playable version exists during the migration. Your two-step plan (rate-independent units at 16 first, then the switch) fits that.
2. **Once the 32 fps migration is done**, infantry get the **Brood War start jitter** (option a): a random 0–2 frame delay on player-given orders, StrideMovement units only, stride from its first step. Until then, no jitter.
3. **Design docs use seconds and per-second units** from now on, so the rate is a technical constant. Until the Designer converts the existing docs, frame numbers in them are at 16 fps.

## Implementation impact
- Schedule: finish the in-flight tech/upgrade work → step 1 (rate-independent units at 16, provably no play change) → step 2 (switch to 32, re-record goldens, rate in replays) → then the start jitter (deterministic stateless draw; order marker shown at once).
- The jitter is not to be built before the switch.
- Doc conversion to seconds: the Designer will convert the docs' frame numbers over time; meanwhile read them at 16 fps. New docs may already use seconds (e.g. StrideMovement).

## Verification
- After step 1: every recorded game and test passes unchanged at 16.
- After step 2: game timings in seconds unchanged (e.g. a 60 s research still takes 60 s).
- After the jitter: a group of infantry ordered together sets off over 0–2 frames, out of step; units acquiring targets by themselves set off at once.
