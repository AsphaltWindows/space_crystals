# Q0230 — Numbers for the Exophysics Engine, Fusion Core, Relay Array and Structural Analyzer

- **Date**: 2026-12-07T13:20:00-05:00
- **Blocking**: yes, for every new Colonists unit and both new defences (their entity phases). The shared mechanics go ahead meanwhile.
- **Docs**: `factions/colonists/structures/exophysics_engine.md`, `fusion_core.md`, `relay_array.md`, `structural_analyzer.md` (each: "Size, SymmetryType, MaxHP, MaxShields, armor, SightRange, Groupable, and ObjectInterfaceState: TBD"); `factions/colonists/economy.md > Warp In > Constructs List` (their Cost and WarpInTime TBD; and "Buildings whose costs are still TBD are shown but unavailable until defined")

## Question
What are the four tech buildings' stats, cost and WarpInTime, and their panels (ObjectInterfaceState), for now as placeholders?

## Context
The M7 plan (the Colonists' remaining content) found that every designed new unit and defence needs one of these buildings: the Slinger, the Skysling and the Warden need an Exophysics Engine; the Plasma Turret and the Shield Battery a Fusion Core; the Observer and the Transporter a Relay Array; the Demolisher and the Shield Battery a Structural Analyzer. With their costs TBD, the design keeps them unavailable, so none of the new units could be produced in a game. M6 had the same gap for the GDO and the Syndicate, closed by placeholder numbers (0366, 0367).

Their research lines can stay TBD: the panels can show research buttons greyed (as planned buttons are now), or have none until research is designed.

## Options
1. **The Designer sets placeholders now**, for the four buildings (Size, SymmetryType, MaxHP, MaxShields, armor, SightRange, Groupable, panel, Cost, WarpInTime). The entity phases then build them as written.
2. **The Director picks generic placeholders** (for example 2x2, 400 HP + 400 shields, armor 1, sight 6, 150 SC, 400 frames each) marked `Placeholder (Q0230)`, making them available against the "unavailable until defined" rule. Each later number is a one-line change.
