# Q0208 — Queued stock purchases: when the carrier dies, and cancelling

- **Date**: 2026-11-28T22:10:00Z
- **Blocking**: no. Proceeding on the assumption that paid purchases still queued are lost with the carrier, without a refund, and that a purchase can't be cancelled.
- **Docs**: `systems/mechanics/spawned_objects.md > Stock and purchase`; `factions/gdo/units/twister.md` (Buy Mine); `systems/mechanics/production.md > Common rules`

## Question
1. A carrier whose purchases queue up to the free stock (the Twister's Buy Mine) is destroyed with purchases paid and waiting: are they refunded, including the one under way?
2. Can the player cancel a queued purchase, and if so, how, and is it refunded?

## Context
Phase R4 builds the purchase rule that the stock doc makes a parameter. With "Queues up to the free stock", three Buy Mine presses at 0 of 3 mines pay 75 Space Crystals at once and buy the mines one after another over 15 s.

The production queue's rules answer both questions for producers: Cancel (X) removes the last entry with a full refund, and a destroyed producer refunds every order as if cancelled. The stock doc says neither for purchases, and the Twister's panel has no cancel. Today's only stock, the Drone Operator's, buys one at a time, so the questions didn't come up.

## Options
- **(a) As production:** a destroyed carrier refunds every queued purchase, the one under way included, and a cancel removes the last one with a full refund. A cancel needs a panel key on the Twister.
- **(b) Refund on death only:** no cancel, and the paid purchases come back when the carrier dies.
- **(c) Neither (the assumption):** a press is final, and its money goes with the carrier. This is the simplest.
