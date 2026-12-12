# Q0245 — A vehicle's process under way when Disable lands

- **Date**: 2026-12-12T12:25:00-05:00
- **Blocking**: no — needed by M8-4b (Disable's interactions), several phases away; the phases before it proceed. If unanswered by then: a process under way pauses and resumes on release, as in stasis.
- **Docs**: `systems/mechanics/disable.md > Rules`; `systems/mechanics/stasis.md`; `factions/colonists/units/transporter.md > Transport`

## Question
When the Psion's Disable lands on a ground vehicle in the middle of a process (deploying or undeploying, such as an Artillery Rig; transforming; a DrillUnit burrowing or surfacing; a carrier unloading), does that process pause, finish, or get cancelled, or is the Disable refused?

## Context
`disable.md` says a disabled vehicle can't deploy, transform, burrow, load or unload, and that an attack under way is abandoned as on a cancel. It doesn't say what becomes of a process already under way. Two built rules point different ways: stasis pauses a process under way, while the Transport's freeze lets a Weapon Conversion under way finish (Q0234).

## Options
1. **Pause, resume on release** (as stasis). The vehicle stays mid-process for the 5 s. Reuses stasis's pause points; the most code.
2. **Finish** (as the Transport's freeze). The vehicle ends deployed, burrowed or unloaded, then stays held. A DrillUnit that finishes burrowing is underground, where Disable can't reach: the Disable would then end. Little code.
3. **Cancel** (as the attack under way). The process reverts as on a Cancel order, wherever each process's cancel rule leaves it. Moderate code.
4. **Refuse the Disable** on a vehicle mid-process, as the Transport refuses a Drone deploying into a Beacon. The Psion waits for the process to end. The least code.
