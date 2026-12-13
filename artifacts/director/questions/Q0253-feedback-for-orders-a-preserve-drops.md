# Q0253 — Feedback for the orders a queued Preserve drops

- **Date**: 2026-12-12T20:30:00Z
- **Blocking**: no — proceeding on assumption: the dropped orders give **no feedback**. The drop is Preserve's rule, not a refusal, so no "can't" message or sound plays. Only a Preserve step that is itself dropped (its cooldown not ready at its turn) gives the refusal feedback.
- **Docs**: `factions/colonists/units/psion.md > Preserve` (Shift-queueable: a queued Preserve drops every order queued behind it); `systems/mechanics/energy_and_effects.md > Queueing` (a step that can't be used at its turn is dropped with the refusal feedback); `factions/gdo/units/artillery_rig.md > Modes` (the orders a vehicle deploy drops get the usual unavailable-command feedback)

## Question
When a queued Preserve goes off and drops the orders queued behind it, does the player get any feedback for those dropped orders?

## Context
Building the client for the Psion's Shift-queueing (0581, 0582). The sim already drops the orders behind a queued Preserve, one "order dropped" event per order. Pressing Preserve without Shift clears the orders silently.

The docs give the refusal feedback to a step that can't be used at its turn. They don't say what the orders Preserve drops get. There is one precedent: the orders an Artillery Rig's deploy drops show "the usual unavailable-command feedback".

## Options
- **(a) No feedback** (assumed): the player chose Preserve, and dropping the queue is its rule. This matches the press without Shift, which clears the orders silently.
- **(b) The usual unavailable-command feedback**, as the Artillery Rig's deploy gives: one refusal message (e.g. "Cannot act in stasis") and the error sound, once per Preserve rather than once per dropped order.
- **(c) A distinct message**, e.g. "Orders cleared", shown once.

Implementation: each option is a small client change in the feedback code. (a) is the default if nothing is added.
