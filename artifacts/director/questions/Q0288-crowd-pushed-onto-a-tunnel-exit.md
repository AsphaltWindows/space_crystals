# Q0288 — A crowd outside a Tunnel's exit gets stepped back onto it and stops the stream

- **Date**: 2026-12-16T06:02:26Z
- **Blocking**: yes. Merging the contact step straight across the heading (M15-CS1) waits on this. With it, 4 of 10 Guards ejected from a Tunnel never come out. Other work goes on.
- **Docs**: `systems/units.md > UnitCollision > Ground Collision` (the contact step; At a slant); `factions/syndicate/tunnels.md > Tunnel` (Side A: the exit path; infantry stop at the path's end and yield); `core/entities.md > Exit Doorway` (point 4: own idle units step aside for a unit walking out)

## Question
Ten Guards are ejected from a Tunnel with no rally point. Each walks off the end of the exit path to the default stop point, 1 grid unit out. The ones that arrive first stand there and step aside for the later ones. With the new contact step, the later Guards keep stepping round that crowd, and some of those steps carry them back onto the exit spot. There they stand, still walking to the taken point, so nobody asks them to move, and the stream stops with four Guards still inside. What should happen?

## Context
We traced it in the test (`ten_guards_stream_out_of_the_exit_path`). The exit spot is held without a break from tick 171 to tick 232, by one Guard and then another. Neither is idle, so the Tunnel's "ask the unit on the spot to clear it" check never fires: today that check covers idle units only, as `Exit Doorway` point 4 and the tunnel's yielding rule describe.

They get there by contact steps that end at the Tunnel's face:
- A Guard heading north-north-west steps straight across its heading, which here is west-south-west, back toward the Tunnel. The step is cut short where it meets the Tunnel, which leaves the Guard on the exit spot.
- Another, heading north-east, steps south-east the same way.
- Two more steps are slides along a blocker's face toward the Tunnel. These happen on a side the unit isn't on: after it switched sides, and at a moving blocker. The design's slide is for the side it's on at a standing blocker, so we will narrow the code to match that. That alone doesn't clear the exit.

Comparison with the old step along the blocker's face, after tick 140:
- New step: 9 of 18 contact steps go back toward the Tunnel, and 4 end against it.
- Old step: 5 of 41 go back, and 1 ends against it. The stream completes.

The rule itself is doing what it says. A step straight across a slanted heading has a part pointing away from where the unit is going, so a crowd round one point spreads outward. Next to an exit, outward includes the exit spot.

The same cause may be behind some of the other crowd tests that now fail: forty Guards entering one Tunnel, Agents at a hatch, Recruits at one patch, a line closing up, and units in a corridor. We are checking those next. If they need something different, we'll add to this question.

## Options
- **A: whoever comes out clears the spot.** A unit coming out asks any of its own units standing on the end of the exit path to step aside, whether that unit is idle or still moving but blocked. The stream always completes. This is a small change to the eject's check and leaves the contact step as designed. Whether Exit Doorway point 4 changes the same way for buildings would need saying too.
- **B: exits stay clear of contact steps.** No contact step ends on an exit path's end or in a doorway's way out: for other units' steps those spots count as blocked, so the unit takes the other side or waits. This adds a small rule to the contact step, and exits stay clear in every crowd.
- **C: a contact step never goes back from the goal.** Where the step across the heading would carry the unit farther from where it's going, it steps along the blocker's face instead, as the old step did. This is the broadest fix: crowds round one point stay tighter, the exit stays clear, and every crowd test sees fewer backward steps.
- **D: accept it.** Rallying straight out of the exit, or not rallying at all with a crowd, can stall a stream, and that is the player's choice, like a building placed against an exit. The test's point changes: ten Guards with a rally point farther out all come out, and a stall without one is allowed.
