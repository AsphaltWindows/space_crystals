# Q0243 — A Syndicate Prism put in stasis while part of a Laser Battery relay

- **Date**: 2026-12-07T22:50:00-05:00
- **Blocking**: no. Proceeding on option 1: a Prism in stasis is no part of a relay.
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield` (it can't move, turn, attack or use abilities; Frozen in time); `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`; `factions/syndicate/units/prism.md`

## Question
A Prism is an Air-domain unit, so a Shield Battery's Stasis Shield can target it. If the Prism is a **link** in a running relay (Battery → Prism → Prism → armed Prism), or the **armed target Prism** itself, what happens to the relay during its 8 seconds of stasis, and after?

## Context
The Stasis Shield's doc says a unit in stasis "can't move, turn, attack or use abilities", and "frozen in time" pauses anything under way. The Relay section says the Batteries' beams are reflected as one beam along the chain to the armed Prism, which attacks at will. Neither doc says whether a frozen Prism still reflects a beam (a passive link) or whether an armed Prism in stasis stays armed. As built today, a Laser Battery in stasis doesn't relay, but a Prism in stasis still passes a beam on as a link (a gap in the build, not a decision).

## Options
1. **No part of a relay while in stasis** (my working assumption): a frozen link breaks the chain, and a frozen armed Prism doesn't fire. The relay is paused, not ended, and goes on by itself when stasis ends, as other orders resume (the Batteries keep their Relay order).
2. **The relay ends:** as if the chain had been broken for good (the Batteries' Relay order ends, the target Prism disarmed); the player relays again afterwards.
3. **A link still reflects** (a passive mirror isn't an action), but an armed Prism in stasis doesn't fire: the relay holds, the shots wait.

Implementation: each is a check in the relay's step (`relay::step`) and its chain search; option 2 also needs the relay's end path.
