# 0670 — Request for Director input: pursuit braking for attacking vehicles (no design change yet)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**: none changed. Context: `systems/controls/command_behaviors.md > AttackingObject` (step 3–4), `systems/units.md` (MovementModels; Collision Response order), `systems/controls/commands.md` (turrets fire on the move).

## What changed and why
**Nothing is decided yet.** The user asks the Director to assess two ideas before choosing. Please reply with a question file (QNNNN) giving your view: cost, edge cases, how each would look in play, and any variant you'd recommend.

**The problem** (user): a vehicle attacking a moving target stops as soon as the target is in Range. The target soon leaves Range, and the vehicle re-accelerates. Most vehicles decelerate much faster than they accelerate, so a chaser keeps losing speed at the edge of its Range ("stop-start"). Units re-accelerate from their current speed at once (they don't wait for a full stop); that's unchanged.

**Idea A — one-frame look-ahead**: each frame, the attacker brakes only if the target (assumed to keep its current velocity) would still be in Range after this frame's braking; otherwise it keeps moving toward it at full thrust. Expected result: it rides the edge of its Range, alternating brake and thrust frames, average speed near the target's (effectively speed matching), with some jitter; asymmetric accel/decel may leave it slightly behind the edge.

**Idea B — full-stop look-ahead**: each frame (braking included), the attacker predicts the gap at the moment it would come to rest if it braked now (its current speed and deceleration; the target keeping its current velocity for that time). It brakes only if that gap is within Range; otherwise it keeps full thrust. Expected result: chases at full speed until deep enough inside Range to stop cleanly; fewer, cleaner stops. The user's concern: it is **more expensive and presumptive** (the target may turn or change speed during the predicted stop).

**Tentative scope** (designer suggestion, not yet confirmed by the user): turreted units that stop to attack (they fire on the move); gliders keep strafing runs; non-turret units (infantry, hull-aimers such as the Hand of Heaven) keep today's behaviour.

## Implementation impact
None until the user decides. Don't implement either idea yet.

## Verification
—
