# Q0291 — Where is the rally point for units ejected from a Tunnel set?

- **Date**: 2026-12-16T13:20:00Z
- **Blocking**: no. Until this is answered, the exit-stream test stands in for a rally point by ordering each ejected Guard 5 grid units out the tick after it appears.
- **Docs**: `factions/syndicate/tunnels.md > Tunnel > Side A` (A crowd at the exit may stall the stream); `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState` (DefaultState commands; EjectMenu, "Ejected units with no rally point"); `systems/controls/hud.md` (a production building's Move sets its rally point; Rally points); `factions/syndicate/structures/README.md > Rally Point Behavior`

## Question
How does a player give a Tunnel's ejected units a rally point?

## Context
The design accepts that units ejected with no rally point, or rallied right outside the exit, may stall the stream. It says a rally point farther out avoids this. The EjectMenu says that to keep the exit clear, the player should set a rally point. The verification for this case (all ten Guards come out) ejects them with a rally point several grid units out.

But no rally point is defined for a Tunnel:
- The Tunnel's commands are Upgrade, Expand, Eject and Cancel. None of them sets a rally point.
- In `hud.md`, a rally point is set by a **production building's** Move. A Tunnel doesn't produce units; it ejects them from the network.
- The Hideout's surface rally point only applies to the units the Hideout produces (`structures/README.md > Rally Point Behavior`).
- In the sim, an Eject is queued with no rally order.

So the build has no way to eject with a rally point. The exit-stream test fakes one by ordering each Guard on as it appears.

## Options
- **A. A Tunnel takes a rally point the way a production building does.** With the Tunnel selected, Move (right-click on the ground or an object) sets it. Each ejected unit's first order is to go there, and the HUD shows the rally line while the Tunnel is selected. Implementation: a rally point on the Tunnel, set by the same command as a production building's, and given as the first order to units it ejects; the client draws it. The exit-stream test then uses it.
- **B. Each Eject carries its own destination.** For example, after clicking a unit type in the EjectMenu, the player clicks where it should go. Implementation: a target step in the EjectMenu, and an Eject command that carries a destination.
- **C. A Tunnel has no rally point.** The player orders the ejected units on once they are out. The EjectMenu's advice to set a rally point and the Side A note would then speak of moving the units out instead. Implementation: none; the test's stand-in becomes the player's own orders.
