# 0564 — The relay reroutes on any chain break

- **Date**: 2026-12-07T23:20:00-05:00
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Relay > Chain breaks`

## What changed and why
User: rerouting (0563) applies to **every chain break**, not only stasis. If a link Prism is **destroyed**, a link goes **out of range**, or a link Prism is put in **stasis**, the Batteries automatically take an alternative path to the same target Prism if one exists (each re-locks onto its nearest Prism leading to the target); only with no alternative path do they stop relaying. The target Prism destroyed or in stasis stops the relay. (The user recalls seeing rerouting in the build already.)

## Implementation impact
Extends 0563: replaces "Chain breaks → stop relaying" (2026-11-25) with "reroute if possible, else stop", for destroyed links and links out of range as well. If the build already reroutes on these, it now matches the design.

## Verification
- Relay through A → B → T with a second chain A → C → T. Destroy B, or move B out of link range: the beam switches to A → C → T and keeps firing.
- No second chain: the Batteries stop relaying.
- Destroy T: relay stops.
