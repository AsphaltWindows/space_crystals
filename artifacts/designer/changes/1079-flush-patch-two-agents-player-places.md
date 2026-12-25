# 1079 — Two Agents at a flush patch: the player places them (accepted jam)

- **Date**: 2026-12-25T10:50:00Z
- **Answers**: Q0345
- **Docs**: `factions/syndicate/units/agent.md > Close patches and traffic` (new bullet "Two Agents at a flush patch: placing them is the player's")

## What changed and why
The user chose **option A**: this is an accepted jam, as built.

**The case.** At a patch flush against the hatch, two Agents coming from the same side go for the same corner. The first never leaves it, so the second waits behind it, loaded, for good, while the other corner stays empty.

**The player's fix.** Move one Agent to the far corner and order it to mine. From then on each works from its own corner and they take turns at the hatch for row 0's full 12.5.

The user's reasoning:
- Placing them is a one-time bit of player micro.
- Once that patch runs out, the Agents move to farther patches, where a third Agent is needed anyway.

Option B (a blocked Agent walks to another free spot within reach) and option C (B for every reach approach) were not taken.

## Implementation impact
- No code change. The tests keep this lock-up pinned with its cause, as the Director proposed.
- Unchanged: there is still no special mining behaviour or unsticking for gathering Agents (Q0332), and the hatch serves one Agent at a time.

## Verification
- **Same side**: send two Agents from the same side to a patch flush against the hatch. Income is one Agent's worth, and the second Agent stands loaded behind the first.
- **Player fix**: move the second Agent to the far corner and order it to mine the patch. Both deliver in turns, for about 12.5 a second.
