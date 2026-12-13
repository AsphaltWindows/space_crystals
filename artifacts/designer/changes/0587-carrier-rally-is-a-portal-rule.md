# 0587 — Rally into the Carrier is a Colonists portal rule, not a general rally rule

- **Date**: 2026-12-12T19:00:00Z
- **Answers**: —
- **Docs**: `systems/controls/interface.md` ("Rally points on a container" removed); `factions/colonists/units/carrier.md > Rally into the Carrier` (Why it works this way); `factions/syndicate/structures/README.md > Rally Point Behavior` (pointer removed); `README.md`

## What changed and why
The user corrected 0586: "rally on a container sends units straight inside" is **not a general rule**.
- **Syndicate rally on a Tunnel**: works that way only because of how the Tunnel Network works. Unchanged.
- **Star Portal rally on a Carrier**: works that way only because of how Colonists portals work. A portal **transports** units in from the homeworld rather than building them, so it can deliver a Talon into a Carrier as well as out of its doorway.

## Implementation impact
- **Removes** interface.md's "Rally points on a container" from 0586. Don't implement a generic container-rally check.
- **Keep as two separate rules**:
  - Syndicate production rallied on a Tunnel (as before);
  - Star Portal rallied on a Carrier: the Talon appears aboard; if the Carrier is full or can't take it, the Talon comes out at the portal and flies to it.
- **Any other rally on a carrier** (e.g. a GDO Airfield or Barracks rallied on a carrier) gets the normal rule: the new unit gets its default right-click on it (Enter: it travels there and boards).

## Verification
- The Star Portal rallied on a Carrier still puts Talons straight aboard.
- A GDO Barracks rallied on a Supply Chopper: new infantry walk to it and board normally, not teleported inside.
