# 0846 — Arena: expansions placed as in a game; Tunnels priced as in a game

- **Date**: 2026-12-22T11:45:00Z
- **Answers**: Q0313
- **Docs**: `core/arena.md > Setup > What can be placed` (Syndicate Tunnels and their expansions); `core/arena.md > Running cost totals`

## What changed and why
The user chose to keep the Arena faithful to the game here:
1. A **Null Chamber or Vault must stand inside the Tunnel Area of a placed Tunnel of its side**. It is up to the player to place things correctly: the setup refuses or flags a misplaced expansion and shows why.
2. Its **Tier Requirement** is met by **the Tunnel whose area it stands in**, not by any Tunnel of the side.
3. **Placed Tunnels cost what building them in a game would.** That is the construction scale (0, 1, 2… Supplies by Tunnels already owned) plus each tier's upgrade cost up to the placed tier.

## Implementation impact
- Points 1 and 2 differ from what the Director assumed (expansions anywhere, any Tunnel's tier). Validation now checks the expansion's area and that Tunnel's tier.
- Point 3 matches the Director's default.

## Verification
1. Placing a Null Chamber outside every Tunnel Area of its side is refused, with a reason shown.
2. Placing a Null Chamber in a tier-1 Tunnel's area is refused for tier, even if another Tunnel of the side is tier 2.
3. Two placed tier-1 Tunnels show 0 + 1 Supplies in the army total.
