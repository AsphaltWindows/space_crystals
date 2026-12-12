# Q0251 — Can a surfacing DrillUnit be disabled?

- **Date**: 2026-12-12T16:10:00-05:00
- **Blocking**: no — proceeding on assumption: a DrillUnit that is surfacing is still underground until its surfacing completes, so a Disable can't target it; the "surfacing" case of a paused process never comes up in a game (the code would still pause it).
- **Docs**: `systems/mechanics/disable.md > Rules` (Which targets; A process under way pauses); `systems/mechanics/modes.md` (Deploy archetype); `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing work like vehicle deploy`; `systems/mechanics/stasis.md > Rules`

## Question
Does a DrillUnit count as "on the surface" (so a Disable can target it) while it is surfacing, or only once its surfacing has completed?

## Context
Implementing what a Disable pauses (0571). `disable.md > Rules` lists "a DrillUnit burrowing or surfacing" among the processes a Disable pauses where they are. But the same section's **Which targets** allows "a DrillUnit on the surface (never underground)". Burrow and Surface use the Deploy archetype, where "the unit changes mode only when the process completes" (`subterranean_transport.md`). So a surfacing DrillUnit is still in its underground mode, can't be targeted, and the surfacing case can't happen. A DrillUnit that is burrowing is still on the surface and can be disabled. That case is built: it stays on the surface, can be attacked, and finishes burrowing once released.

A related reading, built in the same phase: a carrier that is disabled (`disable.md`: it "can't … load or unload") **or in stasis** (`stasis.md`: "nothing can affect it") takes no passenger in. A unit ordered to board waits beside it and boards once it is released.

## Options
1. **Only once surfaced** (our assumption): nothing to build. `disable.md`'s "or surfacing" could be dropped, or kept as a note for any later way a Disable might reach it.
2. **Targetable from the start of surfacing**: a surfacing DrillUnit becomes a valid Disable target (and, perhaps, a valid target for Ground attacks, a separate question for `systems/combat.md`'s "surfaced Underground units"). Implementation: the targeting check treats "surfacing" as surfaced; the pause is already built.
