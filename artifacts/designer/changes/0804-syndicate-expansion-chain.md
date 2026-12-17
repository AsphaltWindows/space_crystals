# 0804 — Syndicate expansion: the 2nd Tunnel at a Supply station

- **Date**: 2026-12-17T05:40:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/tunnels.md` (Starting: 1 Supply)

## What changed and why
The user described how the Syndicate is expected to expand:
- Its starting Supply pays for the **2nd Tunnel**.
- That Tunnel goes **at a Supply Delivery Station**, so its Agents can gather the Supplies for the **3rd Tunnel** (2 Supplies).

Since one Tunnel takes in at most 12.5 Space Crystals per second, this chain of Tunnels is how the Syndicate's economy grows.

## Implementation impact
- No rules change.
- For the economy re-test (0798, 0803), the Syndicate scenario should follow this pattern:
  1. saturate the first Tunnel;
  2. build the 2nd Tunnel at a Supply Delivery Station with the starting Supply;
  3. gather 2 Supplies there for the 3rd Tunnel.

  Compare its income over time with the other factions.
- Computer players may use the same pattern.

## Verification
—
