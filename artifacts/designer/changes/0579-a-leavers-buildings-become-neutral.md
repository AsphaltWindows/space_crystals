# 0579 — A leaver's buildings become neutral

- **Date**: 2026-12-12T16:00:00Z
- **Answers**: Q0250
- **Docs**: `core/game_rules.md > End of Game` (Leaving a game is a defeat)

## What changed and why
When a player leaves a game (Quit or Restart) still owning buildings, those buildings **become neutral** in the tick of leaving, as their units do under On Defeat (user, option a). They stay on the map, belong to no one, produce and research nothing, and stand as neutral obstacles until destroyed. For a Syndicate leaver, the Tunnels go neutral (and with them their expansions and Laser Turrets), and its units inside the Tunnel Network are destroyed, as for any defeated Syndicate player. Handing a leaver's things to allies is to be decided when teams exist.

## Implementation impact
- Matches the Director's stated assumption.
- Production queues and research under way at the leaver's buildings stop. Refunds are irrelevant: the player is gone (designer reading, implied by "produce and research nothing").
- In today's 1v1 the game ends in the same tick, so this shows only in a replay's last tick, and in future games of 3+ players.

## Verification
- In a 1v1, Quit with buildings standing, then open the replay: at its last tick the leaver's buildings and units show as neutral.
- (Later, 3+ players) The leaver's buildings stay on the map as neutral obstacles, idle, attackable only by explicit order.
