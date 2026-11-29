# Q0225 — An unarmed Specter with no Tier 3 Tunnel: is its Attack refused, or taken and dropped?

- **Date**: 2026-11-29T10:40:07-05:00
- **Blocking**: no. Proceeding as built: refused when given, for the Attack and the Attack Ground alike. One already queued is dropped when its turn comes.
- **Docs**: `factions/syndicate/units/specter.md > Attack` (the bullet "With no Tier 3 Tunnel"), and the change 0510

## Question
An unarmed Specter has no Tier 3 Tunnel to re-arm in. It is given an Attack, or an Attack Ground. Is the order refused when given, or taken and then dropped?

## Context
- **The doc:** the Attack "is dropped and it goes on to its next queued order". 0510 says the Attack Ground "is dropped. It is no longer refused."
- **As built** (SAb for the Attack, and now SU for the Attack Ground, so that both match): the order is refused when given.
  - The player gets the refusal's feedback, "none of the units has ammo left", and whatever the Specter was doing goes on.
  - An Attack queued with Shift while it could re-arm, and reached after its Tunnel is gone, is dropped when its turn comes. It then goes on to its next order.
- **The difference** shows only for a plain (non-Shift) order. Refused, the Specter keeps its orders. Taken and dropped, the order first replaces them, so the Specter is left with nothing to do and circles where it is.

## Options
1. **As built, refused when given.** The player learns at once that it can't. Its current orders go on, and a Shift-queued one is never added.
2. **Taken, then dropped.** A plain order replaces its orders and is dropped, so the Specter circles where it is. A Shift-queued one is added, and dropped when its turn comes. The feedback comes when it is dropped. A small change to the gate and the order's step.
