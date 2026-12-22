# 0888 — Two kinds of re-path: rejoin further ahead, or full re-path; lane shifts are deviations

- **Date**: 2026-12-22T23:30:00Z
- **Answers**: Q0320 (the lane-shift half; the vehicle-turn half is 0887)
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (deviation rules: Two kinds of re-path, Small (rejoin), Lane shifts, Large)

## What changed and why
The user asked how a unit could choose its own lane without re-pathing. Picking a lane is itself a departure from the plan. So the user set **two kinds of re-path**:
1. **Rejoin.** The unit gets back onto its **original path somewhere further ahead of where it left it**, not at the point it left.
2. **Full re-path** if it wandered too far away.

This changes the small-deviation rule from 0842/0849. A unit 8 su to 1 grid unit off its route, with nothing solid in the way, heads for **a point on its original route further ahead than where it left it**, not for its next waypoint. Then it carries on as planned.

**Lane shifts** (the look-ahead sidestep around units ahead) are deviations like any other. Once past the blockers, the unit rejoins further ahead. If the shift took it more than 1 grid unit away, or something solid lies between it and the rejoin point, it re-paths in full. The thresholds are unchanged: 8 su tolerance, 1 grid unit limit.

## Implementation impact
- The rejoin targets a point further along the original route.
  - **How far ahead: to set.** A Director proposal is welcome.
  - Designer reading: past whatever pushed the unit off, e.g. the units it stepped round.
- The "solid between" check is made against that rejoin point.
- Lane shifts need no special exemption. They feed the same deviation rule.
- This supersedes the Director's working option B for lane shifts only in its rejoin target. Wide shifts still re-path in full.

## Verification
1. A unit passing a small idle group sidesteps less than a grid unit, then merges back onto its route beyond the group without a new path search.
2. A unit forced more than a grid unit aside by a wide group computes a new path.
