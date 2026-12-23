# 0914 — Walkers may sometimes dodge the Gunner (strides count)

- **Date**: 2026-12-23T14:30:00Z
- **Answers**: Q0330
- **Docs**: `factions/cults/units/gunner.md` (FiringDuration)

## What changed and why
The user: "It's ok if they sometimes dodge." Option A: **strides count**. "Walking light infantry must not dodge the Gunner" now holds **on average** only.

A walker whose 2-frame Firing window falls in the fast part of its stride covers 14.4 su, past its 13.5 su radius, so it steps out of the shot. In the Director's test that was about one shot in two at a walker crossing the line of fire.

## Implementation impact
None. This is the working assumption. The set-aside test can be restored as a stride-aware check.

## Verification
A Peacekeeper walking across a Gunner's line of fire is hit by some shots and dodges others, depending on its stride phase when Firing ends.
