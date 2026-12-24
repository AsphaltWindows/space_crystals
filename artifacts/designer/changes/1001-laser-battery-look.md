# 1001 — Laser Battery look

- **Date**: 2026-12-24T10:20:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md` (new Look block)

## What changed and why
The user described the Laser Battery's look:
- the **Shadebringer's cockpit**, on **treads**;
- behind the cab, where the Shadebringer's canisters are, an **elevated rotating piece** carrying a **long, heavy laser cannon** that **extends forwards over the cockpit**, like a fire truck's ladder;
- **mobile**: it turns only a little, matching the 30° arc;
- **deployed**: it **anchors into the ground**, **raises the cannon** and **rotates it fully**.

## Implementation impact
Look only, for the Art Director:
- the mobile sprite shows the cannon forward over the cab;
- the deployed state shows it anchored, with the cannon raised and able to turn 360°.

The anchoring details and the battery's visibility are still open.

**Addendum** (user, after this entry was first written): the mobile cannon **does not stick out past the nose**, so the whole vehicle stays within its Silhouette.

## Verification
None.
