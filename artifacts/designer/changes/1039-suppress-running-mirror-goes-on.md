# 1039 — Suppress doesn't end an illusion's running mirror

- **Date**: 2026-12-24T23:00:00Z
- **Answers**: Q0341
- **Docs**: `factions/cults/units/prayer_mobile.md > Abilities` (Suppress: edge case 3), `systems/mechanics/energy_and_effects.md > Timed effects`

## What changed and why
The user chose **B**: when Suppress lands on an illusion that is already mirroring its parent's Shroud, **the mirror goes on**. An illusion's mirror isn't its own channel, so Suppress never touches it, whether the mirror starts during the Suppress (1004/1005) or was already running. A watching enemy may spot the illusion this way, which edge case 3 accepts.

## Implementation impact
**Changes the build.** Suppress must not end a running mirror. The general rule (a channel ends when Suppress lands) applies only to real channels.

## Verification
- A Disciple channels Shroud and its illusions mirror it.
- Suppress one illusion: it keeps playing the channelling animation for as long as the Disciple channels.
