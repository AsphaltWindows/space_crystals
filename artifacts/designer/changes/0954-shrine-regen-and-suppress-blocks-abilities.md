# 0954 — Shrine regenerates 0.75 per Recruit; Suppress also blocks abilities

- **Date**: 2026-12-24T02:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/structures/shrine.md` (Energy regeneration, stats), `factions/cults/structures/temple.md > Fervor`, `systems/mechanics/energy_and_effects.md > Energy pools`, `> Timed effects` (Debuffs), `factions/cults/units/prayer_mobile.md > Abilities` (Suppress: What it stops)

## What changed and why
- **Shrine regeneration: 0.75 per second per Recruit inside** (user; was 0.25). This is the common rate from 0953, applied per Recruit. A full Shrine (8 Recruits) makes 6 per second, or 7.5 with Fervor.
- **Suppress now also blocks abilities** (user): a suppressed unit **can't cast any ability** for the 4 s. Before, it stopped only weapon attacks and abilities that use a weapon, and other abilities such as Shroud were unaffected. A Rocketman can still hold a Target Lock but can't fire.
- **Still open**: whether Suppress stops effects **already running** when it lands, such as a channelled Shroud, a Shadebringer toggle, a Target Lock being acquired, or Refract. The designer is asking the user.

## Implementation impact
- The Shrine's energy builds three times as fast.
- Suppress must block every ability cast for its duration, as well as attacks. Effects already running are unchanged until the open point is decided.

## Verification
- A full Shrine regenerates 6 energy per second.
- Suppress a Disciple: for 4 s it can't start Shroud or Mirage, and it can't attack.
