# Game Rules

## Defeat Condition
In a normal game, a player is **defeated when they own no buildings**. This applies to every faction. (Custom scenarios may define other objectives.) Faction notes:
- **Every structure counts**, for every faction — including GDO Extraction Plates, Colonists Beacons, and Syndicate Laser Turrets (while owned: they go neutral with their Tunnel).
- **Structures under transformation count** (user, 2026-11-24): a Beacon under deployment and a building being warped in are structures from their first frame (factions/colonists/economy.md > Beacon Deployment > A Beacon from the first frame). If a player whose only building is a Beacon under deployment cancels it, they are **defeated in that same tick**; the cancel is not refused.
- **The Syndicate**: when a Tunnel is destroyed, all of that Tunnel's expansions become neutral (no longer owned by the Syndicate player), and so do its Laser Turrets (user, 2026-11-26). So losing its last Tunnel defeats the Syndicate unless it owns some other structure. See factions/syndicate/tunnels.md > Tunnel Network > Losing Tunnels.

## On Defeat
**Everyone learns of it** (user, 2026-11-26; Q0090): when a player is defeated while the game goes on, **all players** are told.

(user, 2026-11-24)
- **Remaining units become neutral.** When a player is defeated, their remaining units stay on the map but **stop belonging to anyone** (neutral objects, like the Syndicate expansions of a destroyed Tunnel). Their orders are cleared and they stay idle where they are. **Modes are kept as they were** (user, 2026-11-24): e.g. a Peacekeeper with its Riot Shield raised stays shielded (a mode isn't an order); an attack already in its Firing/Cooldown phase finishes. **Research is kept too** (user, 2026-11-27; Q0142): the defeated player's completed research is **frozen** at the moment of defeat and keeps applying to their former units (e.g. augmentation amounts from Temple levels), so nothing changes on them.
- Being neutral, they **never attack** anyone and are **never auto-targeted** (systems/combat.md > ValidTarget; auto-targeting never picks neutral objects). Any player can still destroy them with an explicit Attack order (systems/controls/commands.md > Attack).
- They block movement like other units and never step aside (only own idle units yield), so they stay as obstacles until destroyed.
- A defeated player stays defeated: nothing they had can be commanded or build again.

## End of Game
(user, 2026-11-24) When only **one player or team** is left undefeated, it **wins**. Every player sees Victory or Defeat, the game stops, and the replay is saved (core/game_flow.md > Replays).

**Draw** (user, 2026-11-24): if the last remaining players or teams are all defeated **in the same tick** (e.g. they destroy each other's last buildings simultaneously), nobody is left undefeated: the game ends as a **draw**. Nobody wins, and every player sees "Draw".

**Leaving a game is a defeat** (user, 2026-12-12; Q0249: "in general defeat for the player who leaves"): a player who leaves a game before its end (Quit, or Restart, from the Playtest menu) is **defeated**, as if they had lost their last building. The usual results follow: in a 1v1 the other player wins (Victory), and the replay records that result (core/game_flow.md > Replays).
- **The leaver's buildings become neutral** (user, 2026-12-12; Q0250), in the tick of leaving, like their units (On Defeat): they stay on the map, belong to no one, produce and research nothing (queues and research under way stop), and stand as neutral obstacles until destroyed. A **Syndicate** leaver's Tunnels go neutral too, so their expansions and Laser Turrets go neutral with them, and its units inside the Tunnel Network are **destroyed**, as for any defeated Syndicate player (End of Game, below). Handing things to allies: to be decided when teams are designed.

**Defeated before the end (team games)** (user, 2026-11-24): a player defeated while their team is still playing keeps watching with **their team's vision only** (what their allies see), never a full map reveal, so they can't pass on information their allies couldn't have. They can't command anything.

**Defeated before the end (no team left)** (user, 2026-11-24): a player defeated while the game continues and who has **no undefeated allies** (e.g. in a free-for-all of 3 or more) **leaves to a results screen** and stops watching; the game goes on for the others. (Rejected: watching with only their own map memory, which shows nothing live; full map vision, which could leak information to the remaining players.) Results screen contents: TBD.

**A defeated Syndicate player's units inside the Tunnel Network** (user, 2026-11-25; Q0069) are **destroyed**, not turned neutral: no exit remains.

## Computer players (playtest tool)
(user, 2026-11-27; Q0147) For now, computer players are a **playtest tool**, not a player-facing feature: started from the command line, taking any player's slot. **Also chosen in the Custom Game menu** (user, 2026-12-12; core/game_flow.md > Custom Game): Player 2 is a computer player, with a **profile dropdown**. Their behavior (profiles such as standard, rush and passive; build orders) is the Director's placeholder; the Designer writes a proper design when computer players become a feature.
- **Fair knowledge**: a computer player sees only what its own objects see and remembers what it has seen, as the fog of war does for a human player (core/vision.md). It also knows the map and every player's starting location. It never sees the whole map.
- It issues the same commands a player can, under the same rules.

## Playtest menu (temporary)
(user, 2026-11-26) A simple **temporary** menu for playtests, until a real in-game menu is designed.
- **Opens** when the **game ends** (Victory, Defeat or Draw, shown with it; End of Game) and when the player presses **F10** during the game.
- **Options**:
  - **Restart**: starts the same game over from the beginning: the same map, player slots, factions and computer players (with their profiles) as the current game was started with. A **Random** faction or start position (core/game_flow.md > Custom Game) keeps what it was rolled as (designer reading, 2026-12-12).
  - **Quit**: **returns to the main menu** (user, 2026-12-12; core/game_flow.md: everything returns to the main menu; replaces "closes the game"). The game is saved as a replay (core/game_flow.md > Replays).
  - **Resume** (F10 menu only): closes the menu. **F10** again does the same.
- **While the F10 menu is open the game is paused** (designer's placeholder, 2026-11-26; playtests are local games, so nothing else runs on). The game-end menu appears over the stopped game.
- No confirmation step (designer's placeholder): the menu itself is the deliberate step.
