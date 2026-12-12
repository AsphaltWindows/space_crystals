# 0575 — Leaving a game is a defeat; player names

- **Date**: 2026-12-12T14:40:00Z
- **Answers**: Q0249
- **Docs**: `core/game_rules.md > End of Game` (new: Leaving a game is a defeat); `core/game_flow.md > Custom Game > Players` (Player names), `> Replays > Saving`, `> Load Replay`

## What changed and why
1. **Leaving is a defeat, in general** (user): a player who leaves before the end (Quit, or Restart) is defeated. In a 1v1 the other player wins. The replay of a game left early shows Defeat for the leaver and Victory for the other, not "Unfinished".
2. **Player names** (user): **Player 1** and **Player 2 (computer "rush")**, the computer's profile in quotes. Shown on the Custom Game screen and in the replay list.

## Implementation impact
- Replaces the Director's assumption ("Unfinished"; "Computer (rush)").
- Quit and Restart record a Defeat for the human and a Victory for the computer in the replay; the replay ends at the moment of leaving.
- The rule is general (game_rules.md), so it will apply to any future setup: the leaver is defeated, and the usual On Defeat / End of Game rules follow.

## Verification
- Start a game, press F10 → Quit: the replay list shows the new replay with Player 1 Defeat, Player 2 Victory. Same with Restart.
- Custom Game screen and replay list show "Player 1" and "Player 2 (computer "rush")" (with the chosen profile).
