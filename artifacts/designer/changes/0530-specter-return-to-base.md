# 0530 — Specter: Return to Base goes to the nearest Tier 3 Tunnel (no assignment)

- **Date**: 2026-11-30T09:30:00-05:00
- **Answers**: —
- **Docs**:
  - `systems/mechanics/aircraft_landing.md > Rearming archetypes > Network base` (Return to Base, new)
  - `factions/syndicate/units/specter.md > Placeholder stats` (Panel, new)

## What changed and why
The user reported that the Specter's Return to Base doesn't work because it "isn't assigned an airfield". The docs defined Return to Base only for the **Assigned base** archetype (GDO Airfield aircraft). The **Network base** archetype, which the Specter uses, had no Return to Base command and no assignment at all. The user's decision:
- the Specter's **F: Return to Base** flies to the **nearest own Tier 3 Tunnel** (not one mid-upgrade);
- it lands in through the air door, which is the same as an Enter on that Tunnel;
- it is re-armed inside if the network has a Vault;
- it never depends on an assigned base.

**My readings**, flagged:
- With no Tier 3 Tunnel, the command is refused with the unavailable-command feedback.
- Right-clicking a particular own Tier 3 Tunnel sends it to that one instead.

## Implementation impact
- **Fix:** the Network base must not use the Assigned base's assignment check. Return to Base picks the nearest structure it can land in when pressed.
- **New:** the Specter's panel gets F: Return to Base.

## Verification
1. With two own Tier 3 Tunnels, press F on a Specter. It flies to the nearer one and descends through its air door.
2. With a Vault in the network, it comes back armed when ejected.
3. With no Tier 3 Tunnel, F gives the refusal feedback.
