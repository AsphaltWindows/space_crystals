# Q0209 — The Relay's keys, Stop Relaying's label, and the Relay's indicator and pointer

- **Date**: 2026-11-28T23:20:00Z
- **Blocking**: no. Proceeding on the assumptions below, each marked `Placeholder` in the client.
- **Docs**: `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)` and `> Placeholder stats`; `systems/controls/hud.md > PointerDisplayType`, `> CommandIndicators > Indicator assignments`

## Question
1. **Keys:** which keys do a deployed Laser Battery's **Relay** and **Stop Relaying** take? The doc gives only Amplify's (F).
2. **Stop Relaying's button:** its name doesn't fit a command button at 720p. Is a shorter button label wanted, and if so which? The hint and the controls doc show the full name either way.
3. **The Relay's indicator and pointer:** which indicator does a given Relay order show, and which pointer shows over a highlighted Prism while Relay awaits its target? `hud.md`'s tables have no Relay row.

## Context
Phase SRb built the Relay's client: Relay starts a target pick that rings every Prism the selected Batteries can reach, and a click on one gives the order. While the Batteries relay, their panel offers Stop Relaying, Relay and Amplify, as the doc's "While relaying" lists. The design names these commands but gives them no keys, and the HUD doc has no indicator or pointer for a Relay.

## Options (and what is built now)
1. **Keys:** built as **C Relay** and **V Stop Relaying**, the free slots of the deployed Battery's panel next to Amplify's F. Any other free slot is a one-line change.
2. **Label:** built as **"Halt"**. Alternatives:
   - "Unlink" or "End Relay", if either fits;
   - a two-line label;
   - the X Stop key reused, so a relaying Battery's Stop ends the relay and needs no button of its own. Its order is already a Stop.
3. **Indicator and pointer:** built as Enter's pattern: an **Object** indicator round the target Prism, **in Move's green**, and the **Move** pointer over a highlighted Prism. The alternatives are a colour of its own, or Attack's red, since the order arms the Prism.
