# 0732 — Q0288: a crowd at a Tunnel exit may stall the stream (accepted)

- **Date**: 2026-12-16T07:15:00Z
- **Answers**: Q0288
- **Docs**: `factions/syndicate/tunnels.md > Tunnel > Side A` (new bullet: A crowd at the exit may stall the stream)

## What changed and why
User chose **option D**. Units can be ejected with no rally point, or rallied right outside the exit. The crowd that forms may then step a non-idle unit back onto the end of the exit path. That unit is not asked to clear the spot, so the rest of the stream waits. **This is accepted as the player's choice**, like a building placed against an exit. Ejecting with a rally point farther out avoids it.

The user added that **backward steps seem a little strange in general**. That remark is not a decision yet. It is being raised with Q0289, and any rule that comes out of it will get its own entry.

## Implementation impact
- There's no change to the eject check: own **idle** units on the spot still step aside, and non-idle units are not asked.
- The contact step stays as designed (0716; Q0287). Q0288 does not hold up M15-CS1, but Q0289 still does.
- Building exits are unchanged (`core/entities.md > Exit Doorway`, point 4: idle units only).
- The test `ten_guards_stream_out_of_the_exit_path` changes what it checks. With a rally point farther out, all ten Guards come out. Without one, a stall is allowed.

## Verification
- Eject 10 Guards with a rally point several grid units out: all ten come out.
- Eject 10 Guards with no rally point: some may stay inside. This is accepted.
