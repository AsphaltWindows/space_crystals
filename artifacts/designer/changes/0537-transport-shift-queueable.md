# 0537 — Transport is Shift-queueable

- **Date**: 2026-12-03T13:50:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/transporter.md > Transport` (queueing)
  - `systems/mechanics/energy_and_effects.md > Cast archetypes > Queueing` (covers targeted unit casts)

## What changed and why
The user made the Transporter's **Transport Shift-queueable** (replaces my reading "not Shift-queueable" in 0536). Shift + F + click an own unit adds a Transport step to the order queue.

## Implementation impact
- A queued Transport is cast when its turn comes, **paid then** (not when queued), if there is enough energy and the target is still valid (alive, not already being transported, not a deploying Drone); otherwise the step is dropped with the refusal feedback and the queue goes on.
- Casting doesn't block the Transporter, so the step completes at the cast: consecutive queued Transports fire back to back, and following Move steps start at once while the targets' delays run.
- The queueing rule in energy_and_effects.md now covers targeted unit casts as well as instant casts.

## Verification
- Shift-queue: Move to X, Transport Drone A, Transport Drone B, Move to Y. The Transporter flies to X, pays 25 and 25 there, A and B freeze, and it flies on toward Y without waiting; each Drone arrives below the Transporter's position at the end of its 1 s delay.
- Queue a Transport with too little energy when its turn comes: it is skipped with the refusal feedback, and the next step runs.
- Queue a Transport of a unit that dies before its turn: skipped.
