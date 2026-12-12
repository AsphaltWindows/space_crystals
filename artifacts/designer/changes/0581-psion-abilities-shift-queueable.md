# 0581 — The Psion's abilities are Shift-queueable

- **Date**: 2026-12-12T16:40:00Z
- **Answers**: Q0252 (in part: the Psion's casts are now queueable; the general rule for casts that aren't queueable is still open)
- **Docs**: `systems/mechanics/anchored_teleport.md > Stage 2: teleport` (queueing); `systems/mechanics/disable.md > Rules` (Shift-queueable); `factions/colonists/units/psion.md` > intro, Preserve; `systems/mechanics/ability_cooldowns.md` (queued step); `systems/mechanics/energy_and_effects.md > Queueing` (examples)

## What changed and why
The "not Shift-queueable" for the Psion was a designer reading (blink) or default silence (Disable, Preserve), never the user's decision. The user decided all four abilities are **Shift-queueable**:
- **Phase Anchor**: Shift + F + click queues a launch.
- **Phase Shift**: queueable, but **not available until Phase Anchor has actually launched**. It can only be pressed (with or without Shift) while a projectile is in flight; a merely queued launch doesn't enable it. A queued Phase Shift teleports when its turn comes if the projectile is still flying, else it is dropped.
- **Disable**: Shift + R + click queues it. When its turn comes it is cast (approaching first if out of range) if the target is still valid and the cooldown ready.
- **Preserve**: Shift + D queues it. **When a queued Preserve goes off, every order queued behind it is dropped** (user: they wouldn't be executable). The Psion is idle when its stasis ends.
- **Designer reading** (ability_cooldowns.md): a queued step whose cooldown isn't ready when its turn comes is dropped with the refusal feedback, as the energy check for energy casts.

## Implementation impact
- **Replaces** "Neither stage is Shift-queueable" (0567) and the built "Shift is ignored" behaviour for the Psion's four casts: with Shift they now add queue steps.
- Phase Shift's button is enabled only while a projectile is in flight, whatever the queue holds.
- A queued Preserve clears the rest of the queue when it fires.
- **Still open** (Q0252's general part): what Shift does on a cast whose doc doesn't make it queueable. No Psion cast is affected any more.

## Verification
- Shift: Move to A, Disable a tank beyond A: the Psion walks to A, then approaches and Disables the tank.
- Shift: Move to a ledge, Phase Anchor over a cliff: it launches on arrival. Phase Shift is greyed until the projectile is flying; then Shift + F queues the jump after the current step, or F alone jumps at once.
- Shift: Move A, Preserve, Move B: at A it enters stasis, and Move B is gone; after 3 s it stands idle.
- A queued Disable whose cooldown isn't ready when its turn comes is dropped with the refusal feedback.
