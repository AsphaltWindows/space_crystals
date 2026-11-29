# 0520 — Obstacles are discovered by sight only

- **Date**: 2026-11-29T13:40:00-05:00
- **Answers**: Q0224
- **Docs**: `systems/controls/behaviors.md > PathKnowledge`

## What changed and why
The user chose option 1, as built. Bumping into an obstacle the player can't see teaches the pathfinder nothing. The case is an unseen enemy structure inside smoke, where units see nothing.
- The unit re-plans on its owner's knowledge.
- It runs into the obstacle again.
- Its Move ends as failed once its re-plans run out.

The smoke itself is visible, so the player sees the unit stuck in it and steers it round. Nothing hidden leaks.

## Implementation impact
None.

## Verification
Hide an enemy structure in smoke and Move a unit through it. The unit bumps, re-plans, then stops after about 104 ticks with its Move failed.
