# 0899 — Light vehicle build times

- **Date**: 2026-12-23T01:35:00Z
- **Answers**: —
- **Docs**: Cost lines in `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/colonists/units/lancer.md`; `factions/cults/structures/junkyard.md` and `factions/gdo/structures/factory.md` (production lists, which also get 0898's prices)

## What changed and why
Build times set by the user (2026-12-22):

| Vehicle | Build time | Note |
|---|---|---|
| Raptor | **15 s** | kept |
| Assault Bike | **15 s** | kept |
| Seeker | **5 s** | as the Disciple; was 20 s |
| Lancer | **15 s** | kept |

The Junkyard's and Factory's production lists now show 0898's prices too: Seeker 60 Space Crystals + 2 Recruits, Raptor 175.

## Implementation impact
- Seeker build time 20 → 5 s.
- The others are unchanged, now written in seconds.

## Verification
A Junkyard produces a Seeker in 5 s.
