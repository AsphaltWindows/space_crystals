# Q0231 — How a Bio Portal is upgraded to a Heavy Portal, and a Heavy Portal to a Star Portal

- **Date**: 2026-12-07T13:20:00-05:00
- **Blocking**: yes, for the portal upgrade mechanic and every Heavy Portal and Star Portal unit (Lancer, Warden, Demolisher, Shield Battery, Talon). Other work goes ahead meanwhile.
- **Docs**: `factions/colonists/structures/README.md > Portal Upgrade Line` ("Upgrade cost, upgrade time, and behavior during an upgrade (production, cancellation/refund, HP/Shields): TBD"); `factions/colonists/structures/heavy_portal.md`, `star_portal.md` (Size, SymmetryType, MaxHP, MaxShields, armor, SightRange, Groupable, exit behavior, upgrade cost/time and ObjectInterfaceState TBD); `bio_portal.md` (its panel has no Upgrade command)

## Question
How does the upgrade work, and what are the Heavy Portal's and the Star Portal's numbers?
1. The upgrade's cost and time, for each step.
2. During the upgrade: does the portal keep producing as the lower stage, or stop? Can it be cancelled, and with what refund? How do its HP and Shields go?
3. A non-empty production queue when the upgrade is ordered: refused, the queue cancelled and refunded, or finished first?
4. The Upgrade command's key on the Bio Portal's and the Heavy Portal's panels.
5. The two stages' stats (Size: is the Bio Portal's footprint kept?), their exits (which sides vehicles and aircraft leave by), and their panels.

## Context
The Heavy Portal is the only way to get the Lancer, the Warden, the Demolisher and the Shield Battery, and the Star Portal (after it) the Talon. The game already has two in-place changes to build on: a building warped in or transformed changes kind from its first frame, with HP and Shields rising as it completes (`transform`), and the Syndicate Tunnel's tier upgrade, where the tunnel stays its lower tier until the upgrade completes.

## Options
1. **Like a Warp In:** the portal becomes the new stage at once, building up over the upgrade time with its HP and Shields rising; it produces nothing meanwhile; Cancel returns it to the lower stage with a refund.
2. **Like the Tunnel's tier upgrade:** it stays the lower stage, producing as before, until the upgrade completes; paid at the start; Cancel refunds.
3. **A queue item:** the upgrade is queued like a unit and runs when the queue reaches it. This needs a new kind of queue entry.
