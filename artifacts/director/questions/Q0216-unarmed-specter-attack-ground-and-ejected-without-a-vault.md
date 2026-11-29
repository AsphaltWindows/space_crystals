# Q0216 — An unarmed Specter: Attack Ground, and ejected where it can't re-arm

- **Date**: 2026-11-29T05:10:00Z
- **Blocking**: no. Phase SAb built both as described under "As built".
- **Docs**: `factions/syndicate/units/specter.md > Attack orders and ammo`, its Out of ammo rule; `systems/mechanics/aircraft_landing.md > Rearming archetypes > Network base`

## Question
1. **Attack Ground while unarmed:** should an unarmed Specter ordered to Attack Ground fly home to re-arm first, as it does for an Attack, keeping the orders queued after it?
2. **Ejected with no Vault:** an unarmed Specter is ejected from a Tunnel when the network has no Vault, so it can't re-arm. Should it fly straight back in?

## Context
- **The doc covers the Attack order:** unarmed, it flies to the nearest own Tier 3 Tunnel to re-arm, and entering wipes its orders. With no Tier 3 Tunnel, it ignores Attack orders. Attack Ground isn't named in that section, though the Specter can Attack Ground.
- **The Out of ammo rule:** an idle unarmed Specter flies home. Without a Vault it waits inside, and doesn't re-arm.
- **As built:**
  - **Attack Ground:** the gate refuses an unarmed Specter's Attack Ground (`OutOfAmmo`), as it refuses every unarmed aircraft's.
  - **Ejected:** if an Attack Ground does reach it while it is unarmed (Shift-queued), it flies home in place of its orders. An ejected, unarmed and idle Specter flies straight back into the network, even when no Vault is there to re-arm it. The player can keep it out only by giving it orders.

## Options
1. **Attack Ground while unarmed:**
   - (a) **(built)** refused while unarmed;
   - (b) treated as an Attack: it flies home to re-arm and keeps the queue, and entering wipes it.
2. **Ejected with no Vault:**
   - (a) **(built)** it flies straight back in, by the Out of ammo rule;
   - (b) it stays out and circles until a Vault exists or it is given orders;
   - (c) it can't be ejected unarmed while no Vault is there.
