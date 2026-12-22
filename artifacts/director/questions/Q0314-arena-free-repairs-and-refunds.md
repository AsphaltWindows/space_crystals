# Q0314 — Arena: are repairs free in a fight, and does "would have spent" take refunds off?

- **Date**: 2026-12-22T09:40:00Z
- **Blocking**: no. Proceeding on:
  - Repairs in a fight are free and counted in the would-be spending.
  - A cancelled purchase's refund is taken off the would-be spending (net, as the bank would have shown it).
- **Docs**: `core/arena.md > Setup` (In-fight purchases are free; A side starts with no resources);
  `core/arena.md > After a fight` (Results)

## Question
1. **Repairs.** A repair pays its Space Crystals as it goes. In a fight, is a repair free like a purchase? If so, does
   it count in what the side would have spent? Or does it cost as in a game? A side has no resources in a fight, so a
   repair that costs would never progress.
2. **Refunds.** When a purchase made in the fight is cancelled (a building, a unit or an upgrade), its refund would give
   back part of its cost. Do the results show the side's spending net of refunds, or everything it started?

## Context
M21-G builds 0823: in a fight, purchases skip the resource check and the deduction but keep their time. The results
show what each side would have spent. Purchases and repairs pay through the same bank, and a cancellation credits the
bank with its refund. The design names building, Buy Mine and Build Drone; it doesn't name repairs or cancellations.

## Options
- **Repairs free, counted** (proceeding on this): a damaged structure can be repaired in a fight, and the repair shows
  in the would-be spending.
- **Repairs free, not counted**: the results list purchases only.
- **Repairs cost as in a game**: with no resources, nothing is repaired in a fight.
- **Refunds net** (proceeding on this): a cancelled purchase counts only what the bank would have kept. Cancelling at
  once shows nearly nothing.
- **Refunds gross**: every purchase started counts at its full price, cancelled or not.
