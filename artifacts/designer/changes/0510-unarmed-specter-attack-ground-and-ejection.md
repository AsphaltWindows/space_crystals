# 0510 — Unarmed Specter: Attack Ground re-arms first; ejected with no Vault, it stays out

- **Date**: 2026-11-29T11:40:00-05:00
- **Answers**: Q0216
- **Docs**: `factions/syndicate/units/specter.md > Attack orders and ammo`

## What changed and why
The user chose (1b) and (2b).
1. **Attack Ground while unarmed is treated as an Attack.** The Specter flies home to re-arm first, and entering the network wipes its orders. With no Tier 3 Tunnel the order is dropped. It is no longer refused.
2. **Ejected unarmed while the network has no Vault:** it **stays out**, circling where it came out, until a Vault exists or it is given orders. A deliberate eject means the player wants it out, and flying home achieves nothing without a Vault.
   - **Unchanged:** the Out of ammo rule after a bomb drop still sends it home, even with no Vault.

## Implementation impact
- **Changes from SAb:**
  - the gate no longer refuses an unarmed Specter's Attack Ground (`OutOfAmmo`) and routes it to re-arm;
  - an ejected unarmed Specter with no Vault in the network doesn't auto-return until a Vault completes.
- **Other aircraft:** they keep the unarmed refusal unless their docs say otherwise.

## Verification
1. An unarmed Specter given Attack Ground flies to a Tier 3 Tunnel and enters.
2. With no Vault, Eject an unarmed Specter. It circles outside.
3. Build a Vault. The Specter flies home to re-arm.
