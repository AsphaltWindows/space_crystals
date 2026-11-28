# Q0205 — The Relay's ranges: how they are measured, and which Prism a Battery locks onto

- **Date**: 2026-11-28T09:36:18-05:00
- **Blocking**: no — proceeding as built in SRa: (1a) centre to centre, marked as a placeholder; (2b) the nearest Prism that leads to the target
- **Docs**: `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)` and its Placeholder stats (Battery-to-Prism range 8 GU, Prism-to-Prism link range 8 GU); `systems/combat.md > Range Measurement`

## Question
1. Are the Relay's two ranges, Battery to Prism and Prism to Prism (8 GU each), measured centre to centre, or edge to edge like weapon ranges?
2. "Each selected Battery **locks onto its nearest Prism**": what if that Prism isn't on a chain that leads to the target Prism, while another Prism in the Battery's range is?

## Context
SRa built the Relay in the sim. The Relay section says a Prism is "in range of the Batteries themselves" or joined to one by "a contiguous chain" of Prisms, but not how those ranges are measured. Weapon ranges are edge to edge (`systems/combat.md > Range Measurement`). A Battery and a Prism are both large, so the two readings differ by about their half sizes on every link. SRa measured centre to centre and marked it as a placeholder.

On point 2: the gate accepts the Relay when the target can be reached from every selected Battery, through some Prism in its range. SRa locks each Battery onto the nearest Prism among those that lead to the target. The text's "its nearest Prism" could also mean the nearest Prism of all.

## Options
1. **(a)** Centre to centre, as built: one number per link, whatever the sizes. **(b)** Edge to edge, as weapon ranges are: links reach about half a Battery's or a Prism's size further.
2. **(a)** The nearest Prism of all. A Battery whose nearest Prism doesn't lead to the target can't take part, and the gate refuses the Relay for it. **(b)** As built: the nearest Prism that leads to the target.
