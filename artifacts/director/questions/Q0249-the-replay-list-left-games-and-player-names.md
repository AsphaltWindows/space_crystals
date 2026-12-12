# Q0249 — The replay list: the result of a game left early, and the players' names

- **Date**: 2026-12-12T12:25:00-05:00
- **Blocking**: no — needed by M9-R1 and M9-R2; proceeding on assumption: a game left early shows "Unfinished", and the players show as "Player 1" and "Computer (rush)", each with their faction.
- **Docs**: `core/game_flow.md > Replays` (Saving, Load Replay); `core/game_flow.md > Custom Game > Players`; `core/game_rules.md > End of Game`

## Question
1. **A game left early.** The replay list shows each replay's result. What does it show for a game left before its end (Quit, or Restart)? Does leaving count as a defeat for the player who left?
2. **The players' names.** How are the two players named on the Custom Game screen and in the replay list? The design gives no player names.

## Context
Every game is saved as a replay, including one left early, which "ends where the game was left" (`game_flow.md > Replays > Saving`). End of Game knows only Victory, Defeat and Draw. The list shows "the two players with their factions".

## Options
1. (a) **"Unfinished"** (assumption), with how long it ran; (b) leaving counts as a surrender: Defeat for the human, Victory for the computer; (c) no result shown.
2. (a) **"Player 1" and "Computer (rush)"** (assumption: the profile in brackets); (b) "You" and "Computer (rush)"; (c) names to be designed later, placeholders for now.
