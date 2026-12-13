# Q0256 — Can the Carrier repair and charge the same Talon at once?

- **Date**: 2026-12-13T02:10:00Z
- **Blocking**: no — proceeding on assumption (a) below (M8-CA2)
- **Docs**: `factions/colonists/units/carrier.md > Service aboard` (and its `> Repair`, `> Charging`)

## Question
Repair and charging each pick their Talon by their own rule. When both rules pick the same Talon, is it repaired and charged at the same time, or does one of the services take another Talon (or wait)?

## Context
Service aboard says the two services run at the same time "on different Talons". But their pick rules can choose the same one:
- Repair takes the damaged Talon that entered first.
- Charging takes, among Talons not yet Charged, those at full HP first, then the others, earliest entry first.

Examples where both pick the same Talon:
- **One damaged Talon aboard alone:** it is both the repair's pick and the charge's pick ("the others").
- **Two damaged Talons, none at full HP:** both rules pick the one that entered first.

Making "different Talons" a hard rule also collides with "a charge under way runs to completion": a charge started on a damaged Talon B (the repair busy on Talon A) is still running when A reaches full HP, and B is now the repair's pick.

## Options
- (a) **Independent** (assumed): each service picks by its own rule, and both may serve the same Talon. "On different Talons" describes the usual case. A lone damaged Talon is repaired and charged together.
- (b) **Never the same Talon**: charging skips the Talon under repair and picks the next by its own order. A lone damaged Talon waits for its repair before its charge starts. This needs one more rule: what the repair does when its pick is the Talon being charged (wait, skip to the next damaged Talon, or take it anyway).
- (c) **Repair first**: a damaged Talon is charged only once repaired. That makes "then the others" (damaged Talons) in the charge order unreachable while the repair runs.

Implementation: (a) is two independent picks. (b) and (c) are small changes to the charge's pick, plus (b)'s extra rule.
