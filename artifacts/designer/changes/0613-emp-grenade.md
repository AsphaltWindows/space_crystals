# 0613 — Guard: EMP Grenade; Sonic Grenade friendly fire confirmed

- **Date**: 2026-12-14T09:35:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/guard.md > EMP Grenade (ability)`, placeholders, ObjectInterfaceState; `factions/syndicate/units/grenadier.md > Sonic Grenade` (friendly fire confirmed); `factions/syndicate/structures/vault.md` (intro); READMEs

## What changed and why
(user) The Guard gets an **EMP Grenade**: a thrown area blast that **disables every ground vehicle** in it (systems/mechanics/disabled.md, 0612), with **no tether**, for a fixed time. Delivered like the Sonic Grenade: carries one, rearmed at a Vault, thrown within its Range (3 GU). **Both grenades hit every owner** (user: "both can friendly fire").

## Implementation impact
- New ability R on the Guard: same throw/charge/Vault-rearm machinery as the Sonic Grenade; burst radius 64 su; disables ground vehicles (incl. surfaced DrillUnits, hidden ones) of any owner for 4 s; no damage. Placeholders.
- Tech gate: possible (designer reading, as the Sonic Grenade).
- Sonic Grenade's "whoever owns it" is now user-confirmed (no change).

## Verification
- A Guard throws R at an enemy tank group 3 GU away: on the burst every ground vehicle in 1 GU stops dead for 4 s, its turret frozen and a deploy under way paused; own vehicles in the circle too; infantry and aircraft unaffected.
- The button greys out; it is rearmed after 5 s inside the network with a Vault.
