# 0953 — Inspire lasts 15 s; one energy regeneration for every unit: 0.75 per second

- **Date**: 2026-12-24T01:55:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/energy_and_effects.md > Energy pools` (new rule); `factions/cults/units/prayer_mobile.md > Placeholder stats` (Inspire, Energy); `factions/cults/units/disciple.md > Energy`, `> Shroud numbers`; `factions/cults/structures/temple.md > Fervor`

## What changed and why
- **Inspire lasts 15 s** (was 10). The user first said 20 s, then settled on 15.
- **One base energy regeneration for every unit** (user: "all energy regeneration should be the same"): **0.75 per second**, or 0.9375 with the faction's max-energy upgrade.
  - The Colonists' Psion, Shield Battery and Transporter already had 0.75.
  - The Cults' **Disciple and Prayer-mobile go up from 0.5**, so Fervor now gives them 0.9375.
  - Timed boosts such as the Shrine's Empowerment (+1 per second) still add on top.
- **Still open**: whether the **Shrine**, a structure that regenerates per Recruit inside, keeps its own rule. It's unchanged for now.

Effect on the Prayer-mobile:
- it starts at 50 energy;
- Inspire (75) is ready about 33 s after it's built, then every 100 s;
- Suppress (100) is ready after about 67 s.

Effect on the Disciple's Shroud: the net drain is now 4.25 per second, about 47 s from full.

## Implementation impact
- Disciple and Prayer-mobile regeneration rises to 0.75 per second, or 0.9375 with Fervor.
- Inspire's buffs last 15 s.

## Verification
- A new Prayer-mobile shows 50 energy and reaches 75 in about 33 s.
- Inspired infantry keep their speed and attack-speed buff for 15 s.
