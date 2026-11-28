# Q0207 — An idle unit shot from beyond its acquisition reach

- **Date**: 2026-11-28T11:59:39-05:00
- **Blocking**: no. Proceeding as the design reads now: the unit stays idle and doesn't respond.
- **Docs**: `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle` (the Acquisition reach and its rationale); `systems/controls/behaviors.md > Core principle: predictable, not optimal`

## Question
An idle unit is shot by an enemy that stands outside its acquisition reach. Should being attacked make it respond?

## Context
- **What happens now:** the unit never fires back, and dies standing.
- **Where it showed:** the recorded game `syndicate_vs_gdo`, after the acquisition reach was built.
  - Peacekeepers (Range 4 GU) shot 4 idle Guards from about 290 su. That is beyond the Guards' reach of 256 su (5 GU sight − 1 GU), and beyond their own weapon range.
  - All 4 Guards died, and no Peacekeeper was hit. Before the reach, the Guards acquired the Peacekeepers at that distance and charged.
  - The recorded game now sends the Guards forward with an explicit AttackMove.
- **What the design covers:** the reach's rationale says "a unit never sits idle with a visible enemy it can hit". An enemy that outranges it isn't covered. No rule speaks of an idle unit's response to being attacked.
- **Who it affects:** any unit outranged by an enemy it doesn't reach: Guards against Peacekeepers, and short-range units against artillery.

## Options
- **(a) As now: no response.** The player must react. It is simple and predictable, but units die standing while the player looks elsewhere.
- **(b) Damage from a seen enemy makes an idle unit acquire its attacker,** wherever the attacker is. It chases within the usual leash (IdleLeashDistance from its IdleOrigin), then returns.
- **(c) As (b), but only for an attacker within the unit's own SightRange.**

For (b) or (c), the sim needs each unit's last attacker, which its attack events already give, and one more check in the idle scan. That is a small mechanic phase. Recorded games where units are shot from afar would move.
