# Q0226 — A glider looping round to its target loses sight of it: should its Attack still end?

- **Date**: 2026-11-29T11:34:15-05:00
- **Blocking**: no. Proceeding as designed: the Attack completes once its target leaves its owner's vision, so a lone Specter that loses its target during its loop stops attacking.
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject` (its rule 6, Target lost from vision), `systems/units.md > GliderMovement`, `factions/syndicate/units/specter.md > Attack` and its placeholder stats

## Question
A glider's target lies inside its turning circle, so it must loop round to reach it. Partway round the loop, the target leaves its owner's vision. Should the glider's Attack end there, as the rule for every unit says, or should a glider on an attack run keep its target through the loop?

## Context
- **The fix:** M6's walkthrough found a Specter orbiting a target inside its turning circle for ever, never dropping its bomb. The fix being built: at max speed (`systems/units.md > GliderMovement`: given orders, it accelerates to max speed), it flies on until the target is outside its turning circle, then turns in. This is the Director's choice, since the docs don't say how a glider lines up on such a target.
- **The geometry:** a turn that ends over the target passes up to about twice the turn radius from it. With the Specter's placeholder stats, that is about 484 su (a radius of 11² / 0.5 = 242 su), while its sight is 6 grid units, 384 su.
- **The clash with the rule:** by `command_behaviors.md > AttackingObject` (rule 6), the behavior completes once the target is out of its owner's vision. So a lone Specter attacking a target that is close and off its heading loses it partway round and stops attacking. The Sparrow's strafing loops reach 400 to 600 su from their targets, so it can lose its target the same way, as built.

## Options
1. **As designed:** the Attack ends when the target leaves its owner's vision. The player attacks from farther off, head on, or with another unit's vision. Up close and off its heading, a lone glider's attack fails.
2. **A glider keeps its target through its loop:** while it loops round, a glider on an attack run keeps the target. If the target is visible again as it comes in, it attacks. If not, the Attack ends where the loop ends. A small exception, for gliders only.
3. **Tuning only:** the Specter's sight or its turn radius changes, so that the loop stays in sight. The numbers pass decides, and the rule stays as it is.
