# 0610 — Grenadier: Sonic Grenade

- **Date**: 2026-12-13T16:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`, placeholders, ObjectInterfaceState; `factions/syndicate/structures/vault.md` (intro); READMEs

## What changed and why
(user) The Grenadier gets a **Sonic Grenade**: a targeted throw within its normal Range (4 GU) whose burst **slows every infantry unit** in the area (movement speed and attack speed). It **carries one**, rearmed at a **Vault**. The user thinks it may be **unlocked by a technology**: marked **Tech gate: possible** (build ungated, switchable).

## Implementation impact
- New ability R (targeted area cast with a single charge): walk into range if needed, throw the slow 8 su/frame grenade at the spot; burst affects infantry (Light/Heavy) in a 64 su radius: movement ×0.6, attack speed ×0.67 (cycle ×1.5) for 5 s; timed debuff (restarts, no self-stack), combines per systems/combat.md > AttackSpeed. All placeholders.
- Designer readings: starts with its grenade; affects infantry of **every owner** (as area damage's friendly fire); no damage; Vault rearm free, 80 frames, uses a Vault place, network-wide; greyed "No sonic grenade" when empty; Groupable: every selected Grenadier with a grenade throws (no smart-casting).
- Tech gate: possible: build as a switchable gate; the tech is decided in the Syndicate research pass.

## Verification
- A Grenadier throws R at a clump of enemy infantry 4 GU away: on the burst they move at 60% speed and fire 1.5× slower for 5 s; vehicles in the circle are unaffected; own infantry in the circle are slowed too.
- Its button greys out after the throw; after entering a Tunnel with a Vault in the network, it is rearmed after 5 s (when a Vault place is free).
