# 1076 — W: Reverse on the Prospector's and the Transport's panels

- **Date**: 2026-12-25T09:50:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Panel); `factions/syndicate/units/subterranean_transport.md` (Panel)

## What changed and why
The Prospector and the Subterranean Transport have custom panels that left out Reverse, though both can reverse (TrackedVehicle; DrillUnit above ground). Reversing is the player's alone (0992), so the order must be on the panel. The user accepted the designer's recommendation to add **W: Reverse** to both.
- **Prospector**: Q Move, **W: Reverse**, X Stop, R: Deploy into Outpost.
- **Subterranean Transport**: Q Move, **W: Reverse** (above ground only, not shown while burrowed, 1062), X Stop, R: Burrow / Surface, F: Unload All.

The other treaded vehicles already have W: Reverse through the BasicCombatUnitInterfaceState (`systems/controls/interface.md`).

## Implementation impact
- Both panels gain **W**, which enters AwaitingTarget[Reverse] as in `systems/controls/interface.md`.
- On the Transport the button is hidden while it is burrowed. It appears once surfacing completes; while surfacing, it is still in its underground mode.

## Verification
- Select a Prospector: W is Reverse. Click a location and it backs there.
- Select a surfaced Transport: W is Reverse. Burrow it: W is gone. Surface it: W returns.
