# 1132 — Tier 2+ Tunnels: infantry enter and exit in pairs

- **Date**: 2026-12-25T23:10:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/tunnels.md`: Look by tier ("Infantry two abreast at Tier 2+" replaces "Still single file"); Tunnel Network > Walking in
  - `factions/syndicate/tunnel_menus.md` (ejecting)

## What changed and why
With the Tier 2 paths at 96 su (1131), the user decided that **infantry enter and exit a Tier 2 or 3 Tunnel two abreast**. Every Syndicate infantry unit is 41 su across, so two fit side by side with 14 su to spare. This replaces "still single file" (2026-12-24) for infantry.
- **Exiting**: when the next two units in the exit stream are both infantry, they walk out side by side, one on each half of the exit path. Infantry leave about twice as fast.
- **Entering**: the entry path takes two infantry abreast.
- **Vehicles still go alone**, using the whole path. An infantry unit next to a vehicle in the stream, or an odd one at the end, goes alone too.
- **Tier 1 Tunnels** (64 su paths) stay single file.

**Designer reading** on blocked spots: each half of the exit path has its own spot just outside Side A. The next infantry takes a half's spot as soon as that spot is clear. A vehicle needs the whole path's spot clear.

## Implementation impact
- **Tier 2+ exit**: infantry spawn at two spots, the left and right halves of the exit path, and the stream releases infantry two at a time.
- **Tier 2+ entry**: two infantry can occupy the entry path side by side and walk in together.
- **Unchanged**:
  - Tier 1 behaviour;
  - vehicles;
  - the order units come out in (the longest-inside of the chosen type first);
  - the stalled-stream rule (Q0288).

## Verification
- **Tier 2 exit**: eject 6 Guards from a Tier 2 Tunnel. They come out in three pairs, side by side, in about half the time 6 take from a Tier 1 Tunnel.
- **Mixed exit**: eject a Guard, a Laser Battery, then two Agents. The Guard comes out alone, then the Laser Battery, then the Agents as a pair.
- **Tier 2 entry**: order 6 Grenadiers into a Tier 2 Tunnel. They file in two abreast.
