# Q0203 — Units told to enter a Landing carrier that is busy with its own order

- **Date**: 2026-11-28T08:55:32-05:00
- **Blocking**: no — proceeding on (a), as built in R2: the units follow it, and it lands for them once it is idle
- **Docs**: `systems/mechanics/carrying.md` (the Landing carrier's Enter); `factions/gdo/units/supply_chopper.md > Unit Transport`

## Question
Units are right-clicked onto their own Supply Chopper (Enter) while it is flying on an order of its own: a move, a supply run, or an Unload All elsewhere. What happens?

## Context
`carrying.md`: units right-clicked onto a Landing carrier "make it land where it is"; they walk to it and board on reaching it. That reads as a carrier hovering idle. The docs don't say what happens when the carrier is busy: whether the Enter interrupts its order, waits for the order to end, or is refused. R2 built the Landing carrier and marked this case as a placeholder.

## Options
- **(a)** As built: the carrier's order goes on, and the units follow it. It lands for them once it is idle.
- **(b)** The Enter interrupts the carrier's order: it lands where it is at once, and its order is dropped.
- **(c)** The Enter is refused while the carrier has an order, with the usual unavailable-command feedback.
