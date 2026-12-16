# Q0289 — At a slant, a unit stepping toward the side it isn't on

- **Date**: 2026-12-16T06:25:16Z
- **Blocking**: yes. Merging the contact step straight across the heading (M15-CS1) waits on this as well as on Q0288. Other work goes on.
- **Docs**: `systems/units.md > UnitCollision > Ground Collision` (Which side; switching sides after 1 s; the contact step; At a slant)

## Question
At a slant, a unit whose straight-sideways step would push into the blocker's face slides along that face toward the side it's on. What should it do when the step is toward the **other** side? That happens when:
- the unit is still committed to a side from an earlier step, since the side is kept for 1 s;
- it has switched sides after 1 s;
- it is passing a moving blocker the way it leans, where there's no "side it's on" at all.

## Context
As first built, the slide applied to whichever side the unit was stepping toward. After Q0288 we narrowed it to the design's words: only toward the side the unit is on, and only at a standing blocker. Under the narrowed rule, a unit committed to the other side has nowhere to step. It waits at contact until its 1 s commit runs out, then steps to its own side. The design's "no stall" covers the side the unit is on, not this case.

Crowd tests (each passes with the old step along the face):

| Test | First build: slide either side | Narrowed: slide only on the side it's on |
|---|---|---|
| 40 Guards entering one Tunnel (needs 30) | 20 get in | 9 get in; 1072 of 1640 contact waits are units waiting out a commit to the side they aren't on; 31 give up |
| 10 Guards out of a Tunnel's exit (Q0288) | 6 come out | 7 come out; four Guards wait 65 ticks, each committed to the side it isn't on |
| Agents at a Tunnel's hatch | one layout fails (an Agent 1343 ticks without delivering) | another layout earns nothing at all |
| Four Recruits on one patch | one stands | one goes 457 ticks without delivering |

So the slide on either side jams less than the narrowed one, though not as little as the old step. Two of the five backward steps in Q0288's trace were such slides, toward the Tunnel.

## Options
- **A: slide along the face toward whichever side it's stepping**, as first built. Nothing stalls, and the unit keeps its commit. At a moving blocker it slides the way it leans. It slides more often, sometimes back toward an exit or a crowd's edge.
- **B: switch to the side it's on at once, and slide that way.** Nothing stalls; at a slant, the side it's on overrides the commit. Its sides change more often, which may cost it the 1 s steadiness the commit is there for.
- **C: wait out the commit**, as the narrowed build does now. The unit stands up to 1 s at each such contact, and crowds jam as in the table.
