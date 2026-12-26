# 1156 — The Supply Chopper is renamed the Pelican; its lore, and its look so far

- **Date**: 2026-12-26T04:50:00Z
- **Answers**: —
- **Docs**:
  - `factions/gdo/units/supply_chopper.md` → **`factions/gdo/units/pelican.md`**: title, name note, new **Lore** and **Look**; every mention renamed.
  - Renamed mentions (no rule changes):
    - `factions/gdo/economy.md` (SupplyTower: Produces, On Placement, Landing and Attachment, scheduled deliveries, commands, instance state);
    - `factions/gdo/overview.md`; `factions/gdo/structures/propulsion_labs.md`; `factions/gdo/structures/arsenal.md`;
    - `factions/gdo/units/hornet.md`; `factions/gdo/units/drone_operator.md`; `factions/cults/units/pilgrim.md`;
    - `systems/controls/{commands,hud,interface}.md`;
    - `systems/mechanics/{carrying,aircraft_landing,hp_restoration}.md`.
  - Index lines: `README.md`, `factions/gdo/units/README.md`.

## What changed and why
**Name.** The user renamed the Supply Chopper the **Pelican**. "Pelican Skyhauler" was considered; the user settled on "Pelican" alone.
- The rename is mechanical: the Supply Chopper → the Pelican, SupplyChopper → Pelican.
- Instance-state fields: AttachedChopper → **AttachedPelican**, LandedChopper → **LandedPelican**, SupplyChopperInstanceState → **PelicanInstanceState**.
- The Supply Tower's button reads **"Q: Build Pelican"**.
- **Not renamed**: the Supply Tower and the Supply Delivery Station keep their names. The Hornet is still described as "a chopper", which is a generic word there.

**Lore** (user): a **standard-issue craft** the GDO uses to **supply, support and establish external bases and projects**. It is an **all-round workhorse**: **licensed deployments** can buy it outright, and it can also be **rented from sanctioned logistics services**. This is lore, not a mechanic.

**Look so far** (user): lifted by **a combination of rotors and thrusters**. Thin rotor blades may overhang the 120 × 120 Silhouette by up to 8 su (Drawn Size). The rest of its look is still to come.

## Implementation impact
- **Rename in the build**: unit name, UI strings, the build button label and the field names.
- **No behaviour change.**
- **For the Art Director**: there is a new name and lore, and its look has started (rotors plus thrusters, 120 × 120 from 1151). More look detail will follow in a later entry.
- Earlier change entries (1150–1152) call it the Supply Chopper. They mean the Pelican.

## Verification
- The Supply Tower's production button reads "Build Pelican".
- The unit's panel shows "Pelican".
- No "Supply Chopper" text remains in the game.
