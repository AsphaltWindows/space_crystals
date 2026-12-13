# 0584 — A unit in stasis drops its orders, with feedback

- **Date**: 2026-12-12T17:30:00Z
- **Answers**: Q0253
- **Docs**: `systems/mechanics/stasis.md > Rules` (Frozen in time; new "Orders are dropped", replacing "Orders"); `factions/colonists/units/psion.md > Preserve`; `systems/mechanics/disable.md > Rules` (parenthetical)

## What changed and why
The user reframed Q0253: the orders behind a queued Preserve aren't dropped by a special Preserve rule; they are dropped **because the unit is now in stasis and can't carry them out**. This is now the **general stasis rule**, for every source (user, option a, over Preserve only):
- When a unit is put in stasis, **all its orders (current and queued) are dropped**, with the **unavailable-command feedback** (e.g. "Cannot act in stasis"), shown once per stasis, not once per order. This matches the orders a vehicle's deploy drops.
- **Orders and commands given to it during stasis are refused** with the same feedback.
- It is **idle** when stasis ends.
- Kept, because they are not orders: **modes** (e.g. a raised Riot Shield); a **process** under way (transformation, deploy, burrow, surfacing, Weapon Conversion) pauses and resumes; a drain toggle stays on, paused. An **attack sequence** under way is abandoned with its orders.

## Implementation impact
- **Replaces**:
  - the stasis rule "current orders resume when stasis ends; orders given meanwhile are held" (a designer reading since 0538, carried into stasis.md in 0566);
  - its Preserve exception (0582).
  - Stasis Shield on a unit, own or enemy, now wipes its orders.
- **Replaces** the Director's Q0253 assumption (no feedback): play the refusal feedback once when the orders are dropped, whether Preserve was queued or pressed directly, and for Stasis Shield too. Only orders actually dropped trigger it; a unit with no orders gets none (designer reading).
- "Frozen in time" no longer resumes an attack sequence; processes still pause and resume (consistent with Q0245's pause for Disable).
- Disable is unaffected: a disabled unit keeps its orders, and orders given meanwhile are held.

## Verification
- Shift: Move A, Preserve, Move B on a Psion: at A it enters stasis, the refusal message and sound play once, and it is idle after 3 s.
- Stasis Shield an enemy tank that is attack-moving: its attack-move is gone when it is released, and it stands idle (it still auto-targets enemies in range as any idle unit).
- Try to order an own unit in stasis: refused with the feedback.
- A Legionnaire mid-conversion when put in stasis finishes converting after release. A Peacekeeper with its Riot Shield raised still has it raised.
