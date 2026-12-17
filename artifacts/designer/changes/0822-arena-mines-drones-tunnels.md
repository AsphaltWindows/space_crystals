# 0822 — Arena: mines alone yes, drones alone no; Tunnels with Null Chamber and Vault

- **Date**: 2026-12-17T17:55:00Z
- **Answers**: Q0303
- **Docs**: `core/arena.md > Setup > What can be placed`

## What changed and why
The user decided:
- **Drones**: no drones without an operator. A Drone Operator's drones come only from its stock, as in a game. A drone can't exist without its tether, so a free drone is something that never happens in play.
- **Mines**: these **can be placed on their own**, for example a pre-laid minefield. Mines stay on the map after their Twister is gone, so this is a real situation. They still don't count toward "nothing left" (0817).
- **Syndicate Tunnels**, with the **Null Chamber** and the **Vault**, can be placed. The Shrine was already allowed (0817).

**Designer readings, to be confirmed by the user:**
- A placed Tunnel's tier is set in the setup.
- Units can be placed inside the Tunnel Network.

## Implementation impact
- The placement check refuses the Drone kind. Mines stay placeable.
- Add the Tunnel, Null Chamber and Vault to the Arena palette, with a tier setting for the Tunnel and occupants inside the network.
- **Not yet decided**: the user wants in-fight costs (a Field Engineer building a Bunker or First Aid Tent, Buy Mine, Build Drone) "fully covered/subsidized somehow", since sides start with no resources. How this works will follow in its own entry.

## Verification
1. In the Arena setup, placing a Drone alone is refused.
2. Placing a mine alone works, and the mine is hidden from the other side without detection.
3. A tier-1 Tunnel with a Null Chamber can be placed, with Agents inside. In the fight, the Agents exit and gain Insight.
