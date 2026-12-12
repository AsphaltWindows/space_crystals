# 0573 — Phase Anchor when the Psion dies or is Transported; Preserve's cooldown pauses in its own stasis

- **Date**: 2026-12-12T14:20:00Z
- **Answers**: Q0247
- **Docs**: `systems/mechanics/anchored_teleport.md > Stage 2: teleport`; `systems/mechanics/ability_cooldowns.md` (Paused in stasis)

## What changed and why
User chose (a) on both parts:
1. **The caster dies during the flight**: the projectile **vanishes at once**. **The caster is Transported during the flight**: the projectile flies on, and **Phase Shift can still be used after arrival** while it is in flight. During the Transport's 1 s delay the caster is frozen and can't use it (as while disabled or in stasis).
2. **Cooldowns pause in stasis with no exception**, including for the ability that caused the stasis. So Preserve (30 s cooldown, 3 s stasis) is ready **33 s** after use. The number can be tuned in the numbers pass.

## Implementation impact
- Matches the Director's stated assumptions. New detail: Phase Shift is unavailable during a Transport delay (the caster is frozen).
- ability_cooldowns.md's "paused in stasis" is now a confirmed rule, not a designer reading.

## Verification
- Launch Phase Anchor and kill the Psion mid-flight: the projectile disappears at once.
- Launch Phase Anchor, then Transport the Psion: during the 1 s delay Phase Shift is greyed. After arrival, if the projectile is still flying, Phase Shift teleports the Psion to it.
- Use Preserve: its cooldown doesn't count down during the 3 s stasis; it is ready 33 s after use.
