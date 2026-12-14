# 0624 — Sonic and EMP Grenades: Tech gate Vault (no research)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/grenadier.md > Sonic Grenade`
  - `factions/syndicate/units/guard.md > EMP Grenade`
  - `factions/syndicate/structures/vault.md` (intro)

## What changed and why
The user: "both grenades should be available as long as the Vault is complete". The Sonic Grenade (Grenadier) and EMP Grenade (Guard) are now **Tech gate: Vault**, replacing "Tech gate: possible" (0610, 0613). No research unlocks them. The Vault is already where they rearm.

## Implementation impact
- Switch on the gate built for 0610/0613: the grenade button works only **while the player owns a finished Vault** anywhere in the network.
- **Checked continuously** (designer reading of "as long as"): with no finished Vault (none built yet, or all lost), the button is greyed "Requires a Vault", even for a unit carrying its grenade. A grenade already in flight still bursts.
- New Grenadiers/Guards still start carrying their grenade (they can throw it once a Vault stands).

## Verification
- Without a Vault: a fresh Guard's R is greyed "Requires a Vault". Finish a Vault: R works; the Guard throws, and rearms inside the network.
- Lose every Vault: R greys out again for all Grenadiers and Guards, carried grenades included.
