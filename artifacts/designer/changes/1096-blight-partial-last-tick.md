# 1096 — Blight ticks: a partial last tick keeps damage proportional

- **Date**: 2026-12-25T14:15:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/blight.md > Poisoned` (new "Ticks" bullet)

## What changed and why
The Blight Payload's poison now ticks (3 HP every 0.75 s, 1094). The user chose **option A**: a timer that ends between ticks deals a **partial last tick** in proportion to the time left. For example, 0.2 s left of a 0.75 s, 3 HP tick deals 0.8 HP. Damage is therefore **exactly proportional to the Blight picked up**: damage per second × seconds carried.

As a designer reading, the first tick falls one tick after the timer starts. Blight picked up meanwhile only lengthens the timer.

## Implementation impact
- **Ticks**: every 0.75 s from the start of an object's blight timer, 3 HP each, plus a partial tick when the timer runs out between ticks.
- **Timer emptied and refilled**: a timer that reaches 0 and is later refilled starts its ticks afresh.
- This settles the tick detail left open in 1094.

## Verification
- An object poisoned with 1.7 s of Blight takes 3 HP at 0.75 s, 3 HP at 1.5 s and about 0.8 HP at 1.7 s: about 6.8 HP in all.
