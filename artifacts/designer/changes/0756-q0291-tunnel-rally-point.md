# 0756 — Q0291: a Tunnel has a rally point for ejected units

- **Date**: 2026-12-16T21:30:00Z
- **Answers**: Q0291
- **Docs**: `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState` (panel letters; DefaultState commands; new **Rally point** section; EjectMenu "Ejected units with no rally point"); `systems/controls/hud.md` (cursor: Move for a Tunnel; Rally points display); `factions/syndicate/structures/README.md > Rally Point Behavior`

## What changed and why
The user chose **option A**. **A Tunnel's rally point is where units ejected from it go.** Other buildings' rally points (the production expansions') still decide where **built** units go after they come out of the Tunnel.

- **Setting it**: works like a production building's. With the Tunnel selected, right-click ground or an object, or use **Set Rally Point** (panel letter **C**, a designer placeholder matching every production building's) and then left-click. RallyPoint is Coordinates | ObjectInstance | None, and starts as None.
- **Effect**: each unit ejected through this Tunnel's EjectMenu, once out, gets its default right-click command against the rally point, as a newly produced unit does.
- **Not for produced units**: units made by an expansion follow that expansion's rally point. A surface rally makes them auto-eject from the parent Tunnel and go there, as before. The Tunnel's own rally point doesn't affect them.
- **Display**: the rally point and its line show while the Tunnel is selected.

## Implementation impact
- New: a RallyPoint on each Tunnel, a SetRallyPoint command for it, and right-click with a Tunnel selected sets it. The panel gets C: Set Rally Point.
- Manual ejects take the rally order as their first order. With no rally point, the existing behaviour stays: walk 1 GU out and idle.
- The exit-stream test can use the real rally point instead of its stand-in.

## Verification
- Select a Tunnel, right-click the ground several grid units away, then eject 10 Guards: each walks out and on to the rally point, and all ten come out.
- Set a Hideout's rally on the surface, then train a Guard: it auto-ejects and goes to the Hideout's rally, not the Tunnel's.
- With the Tunnel selected, the rally line shows.
