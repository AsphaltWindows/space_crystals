# Syndicate: Overview

## TheSyndicate
The Syndicate is a covert faction that builds underground Tunnel networks and uses Agents as its worker units. Army size is limited by Tunnel Space, which comes from keeping Tunnel Area underground space unused — building more Tunnels/upgrades grows it, but building expansions inside that space consumes it.

### Look (infantry kit)
(user, 2026-12-16, in the Art Director's session; recorded through A0003; **look only, no effect on play**)
- **Weapons strap onto the arm** automatically, and can be **unclipped into a holster that is part of the exoskeleton**. The Art Director draws each weapon clamped under the right forearm, with its barrel past the fist, and holstered on the right thigh frame. Clipping it on or off is **animation only**: no delay and no unarmed state.
- **Full exoskeleton**: an **upper-body exoskeleton** that helps with **physical strength and spine integrity**, and a leg exoskeleton that is "kind of just a **leg extension with a frame and power source** to help get around faster".
- Units: the Agent (pistol; it mines with its pistol holstered), the Guard (laser), and the Grenadier (grenade launcher), each strapped to the forearm.

### Value - TheSyndicate
### Name - "The Syndicate"

### DisplayHud:
- Space Crystals: current amount
- Supplies: current amount
- Tunnel Space: current used / current available (max 200)

## SyndicateResources
The resources available to a Syndicate player.

### Space Crystals
Core resource. Gathered from Space Crystals Patches by Agents. Spent on buildings, units, and upgrades.

### Supplies
Resource necessary for expanding and teching. Gathered from Supply Delivery Stations by Agents. Spent on Tunnel construction, Tunnel upgrades, and research.

## Research
(user, 2026-12-14) Syndicate research is done at its expansions (e.g. factions/syndicate/structures/optics_lab.md > Research).
- **Level lines need Tunnel tiers** (user, 2026-12-14: "the weapon upgrades should just require appropriate tunnel tiers"; extended to the **armour** lines the same day, user): every Syndicate **weapon and armour** level line needs, besides the previous level, **level 2: a Tier 2+ Tunnel**; **level 3: a Tier 3 Tunnel**, owned anywhere in the network (designer reading of "appropriate": level n ↔ Tier n; level 1 needs only the research building). A Tunnel **still upgrading** doesn't count yet (core/tech_and_research.md > Counting Rule; designer reading).
- **Not upgraded** (user, 2026-12-14): the **Agent's pistol** gets no weapon upgrades (the Agent still gets Combat Suits armour).

### Tunnel Space
Unit control resource. Derived from unused underground space rather than a flat per-Tunnel value: Tunnel Space = floor((sum of unused tunnel-region grid units across all owned Tunnels) / 4), capped at a hard maximum of 200 (see factions/syndicate/tunnel_area_and_space.md > Tunnel Space for the full formula and definitions of tunnel-region/unused). Each Syndicate unit has a Tunnel Space cost. Units can always be queued, but a unit only starts production if its Tunnel Space cost fits within the free Tunnel Space at that moment; otherwise production waits (see factions/syndicate/tunnel_area_and_space.md > Tunnel Space > Production and Tunnel Space). Building an expansion permanently reduces available Tunnel Space by converting unused tunnel-region into occupied space.
