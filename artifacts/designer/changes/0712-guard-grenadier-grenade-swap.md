# 0712 — Guard and Grenadier swap ability grenades

- **Date**: 2026-12-16T04:10:17Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/grenadier.md > EMP Grenade` (was Sonic Grenade); `factions/syndicate/units/guard.md > Sonic Grenade` (was EMP Grenade); `factions/syndicate/structures/chemical_plant.md > Concussive Charges`; `systems/mechanics/disabled.md` (sources list); `systems/controls/hud.md` (targeting marker row); `systems/units.md > Infantry relationships` (Projectile speed); `design/README.md`, `factions/syndicate/units/README.md`

## What changed and why
The user swapped the two ability grenades:
- The **Grenadier** now carries the **EMP Grenade**, which disables every ground vehicle in its area for a time (friendly fire).
- The **Guard** now carries the **Sonic Grenade**, which slows the movement and attack speed of every infantry unit in its area (friendly fire).

Everything else about each grenade moves with it unchanged: its effect, the Vault tech gate, carrying one, Vault rearm, the throw as a slow projectile bursting where aimed, and its placeholders. Each unit throws its grenade within **its own** Range (the Grenadier's grenade Range; the Guard's Range). Concussive Charges still enlarges both.

## Implementation impact
- **Replaces** the carriers set in 0610 (Sonic Grenade on the Grenadier) and 0613 (EMP Grenade on the Guard); 0624 (Vault gate) and 0626 (Concussive Charges) still apply to both.
- The two abilities themselves are unchanged; only their carriers swap. Grenadier panel: **R: EMP Grenade**. Guard panel: **R: Sonic Grenade**.
- Disabled sources: the Grenadier's EMP Grenade, no longer the Guard's.
- Greyed tooltips swap accordingly: "No EMP grenade" on the Grenadier, "No sonic grenade" on the Guard.

## Verification
- A Grenadier (with a Vault owned) throws an EMP grenade that disables ground vehicles in the circle and leaves infantry untouched.
- A Guard throws a sonic grenade that slows the infantry in the circle and leaves vehicles untouched.
- Each walks into its own range before throwing, and rearms at a Vault.
