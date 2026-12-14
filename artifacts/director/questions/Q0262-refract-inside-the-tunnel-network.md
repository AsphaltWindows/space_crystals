# Q0262 — Refract (and ability cooldowns) inside the Tunnel Network

- **Date**: 2026-12-14T23:49:44Z
- **Blocking**: no — proceeding on assumption: a refracted unit's remaining Refract time, like its ability cooldowns, pauses while it is inside the Tunnel Network, and runs again once it is out.
- **Docs**: `systems/mechanics/refract.md > Rules`; `systems/mechanics/ability_cooldowns.md`; `systems/mechanics/stealth_and_detection.md > Hidden`; `factions/syndicate/tunnels.md`

## Question
What happens to a unit's running Refract when the unit enters the Tunnel Network: does its duration keep running, pause until it comes out, or end at once? And do its ability cooldowns (Refract's 30 s among them) run while it is inside?

## Context
Refract (0615, 0636) is being built for the Assault Bike and the Shadebringer; both can enter the Tunnel Network. The Rules say what ends Refract (its duration, firing, another ability) and that stasis pauses its duration and cooldown, but say nothing about the network. The game currently pauses ability cooldowns for units held inside the network (only units on the map count them down); nothing in the design states that either.

## Options
1. **Pauses inside, both** (as built now): the unit comes out with the Refract time it had left, and its cooldowns resume where they were. A player can keep a unit refracted indefinitely by parking it in the network and bring it out invisible anywhere, and can't wait out a cooldown inside.
2. **Runs inside, both:** time passes in the network as outside; a Refract may expire inside; a unit can wait out its cooldowns inside. A small change: the network's units count their timers down too.
3. **Entering the network ends Refract** (cooldowns as 1 or 2): no invisibility carried through the network.
