# 1061 — Subterranean Transport: lore and look

- **Date**: 2026-12-25T07:55:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (new Lore and Look paragraphs)

## What changed and why
The user gave the Subterranean Transport's lore and look. This starts its treaded-vehicle numbers pass.

**Lore** (not its gameplay use):
- It is one of the **most advanced technologies available to the Syndicate**.
- It is the **leadership's getaway vehicle** when a retreat from the established tunnel system is necessary.
- It is also a way to **travel stealthily to new territories** and develop a new tunnel network.

**Look**:
- **Large treads**, used both above ground and underground.
- A **leading drill bit** at the front that it burrows with.
- **Infantry enter and exit from the back.**

## Implementation impact
- No gameplay change from the lore.
- **For the Art Director**: the Transport now has a look: big treads, a drill bit at the nose, and a rear hatch for the infantry. Its size is still the 72 × 48 placeholder and is set later in its pass, so the model's proportions should wait for it.
- Whether the rear hatch also affects gameplay (where passengers come out, where they get in) is being decided with the user. Until then, Unload All still places them around it (`systems/mechanics/carrying.md`).

## Verification
- The Transport reads as a heavy tracked vehicle with a drill bit at the front and a rear hatch.
