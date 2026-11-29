# 0514 — Unarmed Specter with no Tier 3 Tunnel: its Attack is taken, then dropped (replaces 0513)

- **Date**: 2026-11-29T12:20:00-05:00
- **Answers**: Q0225
- **Docs**: `factions/syndicate/units/specter.md > Attack orders and ammo` ("With no Tier 3 Tunnel")

## What changed and why
**The user reversed 0513 and chose option 2.** The Specter **accepts** the order, then finds it has no ammo, then finds nowhere to re-arm, and gives up.
- **Accepting:** an Attack or Attack Ground is taken like any order. A plain one replaces its current orders, and a Shift-queued one is added.
- **Giving up:** when its turn comes, it is **dropped**, with the no-ammo feedback at that moment, and the Specter goes on to its next queued order.
- **Nothing queued:** it **circles where it is**.

## Implementation impact
- **0513 is void.** The refusal stays, as built in SAb and SU, but the gate stops refusing an unarmed Specter's Attack or Attack Ground for lack of a Tier 3 Tunnel.
- **The order's step:** it drops the order, with feedback, when it starts.

## Verification
- **Plain order:** with no Tier 3 Tunnel, give an unarmed, moving Specter an Attack. It stops its move, you get the no-ammo feedback, and it circles.
- **Queued order:** Shift-queue an Attack behind a Move. It finishes the Move, then drops the Attack.
