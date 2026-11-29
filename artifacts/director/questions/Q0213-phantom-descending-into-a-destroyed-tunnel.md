# Q0213 — A Phantom descending through an air door when its Tunnel is destroyed: does it die now?

- **Date**: 2026-11-29T02:50:00Z
- **Blocking**: no. Built as option 1 (phase R6), which changes the Phantom's behaviour from M5.
- **Docs**: `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`; `factions/syndicate/tunnels.md > Walking in > Target Tunnel gone or unsuitable`; the change entry 0474

## Question
An air unit that is descending through a Tunnel's air door (the Phantom, the Prism, now the Specter) when the Tunnel is destroyed: is it destroyed with the Tunnel, as a landing aircraft is?

## Context
Phase R6 built the Specter's rearming inside the network, and with it 0474: a Specter landing through the door of a Tunnel that is destroyed dies with it.
- **The landing doc** says, for every structure, that aircraft landed on a structure when it is destroyed are destroyed with it, and that one still landing counts as landed.
- **The tunnels doc** says that if the Tunnel a unit is heading for is destroyed, the Enter order ends and the unit idles (Q0063).
- **Until now**, a Phantom descending through the door of a Tunnel that was destroyed idled on the map: SD's reading of the tunnels doc, with a test.
- **R6 applied the landing doc's rule to every air unit at a door.** A Phantom descending into a destroyed Tunnel now dies, and that test was changed. The tunnels doc's "idles" now covers a unit still on its way, not yet descending.

## Options
1. **(Built) Every air unit descending through an air door dies with the Tunnel,** as a landing aircraft does. One still flying to the door idles, by the tunnels doc. One rising out of a door escapes.
2. **Only aircraft that land to rearm die** (the Specter); the Phantom and the Prism, entering the network by the same door, idle on the map as before.
