# Q0250 — A player who leaves: what happens to the buildings they still own?

- **Date**: 2026-12-12T15:00:00Z
- **Blocking**: no — proceeding on assumption: they become neutral, as the leaver's units do (`core/game_rules.md > On Defeat`), in the tick of leaving
- **Docs**: `core/game_rules.md > End of Game` (Leaving a game is a defeat), `> On Defeat`, `> Defeat Condition`

## Question
When a player leaves a game (Quit or Restart) while they still own buildings, what happens to those buildings, and to a Syndicate leaver's units inside the Tunnel Network?

## Context
Building 0575: a leaver is "defeated, as if they had lost their last building", and "the usual On Defeat / End of Game rules follow". On Defeat covers the defeated player's remaining **units** (neutral, orders cleared, modes kept), because a player defeated by the Defeat Condition owns no building. A leaver usually still owns buildings. In today's 1v1 the game ends in that same tick (the other player wins), so the answer changes nothing a player sees now; it matters once games have three or more players (a free-for-all goes on after one player leaves) and for what a replay's last tick shows.

## Options
- **(a) Neutral, as the units** (the assumption): the leaver's buildings stay on the map, belong to no one, produce and research nothing, and stand as neutral obstacles until destroyed; a Syndicate leaver's Tunnel Network goes with its Tunnels as when they are lost, its units inside destroyed as for any defeated Syndicate player.
- **(b) Destroyed**: the leaver's buildings are removed (or destroyed, with their deaths' effects) in the tick of leaving, so nothing of theirs but neutral units remains.
- **(c) Something else** for games of three or more players (e.g. handed to an ally once teams exist).
