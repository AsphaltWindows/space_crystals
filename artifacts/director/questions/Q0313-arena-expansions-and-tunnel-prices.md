# Q0313 — Arena: where a placed Null Chamber or Vault may stand, and what placed Tunnels cost

- **Date**: 2026-12-22T08:40:00Z
- **Blocking**: no. Proceeding on:
  - A Null Chamber or Vault may stand anywhere on its side's ground (the parent Tunnel exception), but needs a placed Tunnel of its side at its tier.
  - Placed Tunnels cost what building them in a game would: the construction scale, plus each tier's upgrade scale.
- **Docs**: `core/arena.md > Setup` (What can be placed: Syndicate Tunnels and their expansions; Structures are
  placed complete and working); `core/arena.md > Running cost totals`; `factions/syndicate/tunnels.md > Cost Scaling`;
  `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > ExpandMenu`

## Question
1. **Where an expansion may stand.** In a game a Tunnel builds its Null Chamber or Vault inside its own Tunnel Area. In
   the Arena setup, may a placed Null Chamber or Vault stand anywhere? The Laser Turret, for example, works without a
   parent Tunnel. Or must it stand inside the Tunnel Area of a placed Tunnel of its side?
2. **Its Tier Requirement.** The Null Chamber needs tier 2. Is that met by any placed Tunnel of its side at tier 2 or
   above, or only by the Tunnel whose area it stands in?
3. **The running total of placed Tunnels.** Is a Tunnel placed at tier 2 or 3 counted at its construction cost plus
   its upgrades' costs to that tier? Do several placed Tunnels follow the Cost Scaling, so the first costs 0 Supplies,
   the second 1 and so on?

## Context
M21-F makes the Syndicate's Tunnel, Null Chamber and Vault placeable in the Arena, with a Tunnel's tier set in the
setup and units placed inside the Tunnel Network (0822, 0830).

The design says three things that bear on this:
- Placed structures are complete and working.
- Syndicate structures that need a parent Tunnel work without one.
- The Network's tier rules apply (the Null Chamber needs tier 2).

It doesn't say whether the Tunnel Area rule for building an expansion applies to placing one. Nor does it say how the
running totals price Tunnels, whose Supplies cost scales with the Tunnels already owned. The totals today price every
Tunnel as the first one, at 0 Supplies, which was harmless while a Tunnel couldn't be placed.

## Options
- **Q1, anywhere** (proceeding on this): a placed expansion is checked only against its side's Tunnels' tiers. Its
  effects reach the whole Network, so where it stands only matters for blocking ground.
- **Q1, inside a Tunnel Area**: validation reports an expansion outside every placed Tunnel's area of its side, as a
  game's placement would refuse it. The setup screen shows why it's refused.
- **Q2, any Tunnel at the tier** (proceeding on this) / **the area's Tunnel**: this follows from Q1.
- **Q3, as a game would cost them** (proceeding on this): the sum of the construction scale (0, 1, 2… Supplies) and
  each tier's upgrade scale (2, 4, 6… to tier 2, and the tier 3 scale), listed in Supplies.
- **Q3, each as the first**: every Tunnel at 0, plus its upgrades as if it were the only one.
