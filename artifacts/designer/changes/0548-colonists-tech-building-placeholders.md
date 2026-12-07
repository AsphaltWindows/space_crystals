# 0548 — Placeholder numbers for the Colonists tech buildings

- **Date**: 2026-12-07T14:00:00-05:00
- **Answers**: Q0230
- **Docs**: `factions/colonists/structures/exophysics_engine.md`, `fusion_core.md`, `relay_array.md`, `structural_analyzer.md`, `navigation_spire.md`, `psionic_amplifier.md` (each: new "Placeholder stats" block replacing the TBD line); `factions/colonists/economy.md > Warp In > Constructs List`

## What changed and why
Q0230 option 1: the designer sets placeholders (user's standing permission for placeholder stats). Covered the four buildings asked about plus the Navigation Spire and the Psionic Amplifier, which had the same gap, so all six Colonists tech buildings can be warped in.

| Building | Size | MaxHP | MaxShields | Point/Full armor | Sight | Cost | WarpInTime |
|---|---|---|---|---|---|---|---|
| Exophysics Engine | 3x3 | 450 | 50 | 1 / 9 | 4 | 150 SC | 640 (40 s) |
| Fusion Core | 3x3 | 500 | 100 | 1 / 9 | 4 | 150 SC | 640 (40 s) |
| Relay Array | 2x2 | 300 | 50 | 1 / 4 | 6 | 125 SC | 480 (30 s) |
| Navigation Spire | 2x2 | 300 | 50 | 1 / 4 | 6 | 150 SC | 640 (40 s) |
| Psionic Amplifier | 3x3 | 450 | 50 | 1 / 9 | 4 | 200 SC | 800 (50 s) |
| Structural Analyzer | 3x3 | 450 | 50 | 1 / 9 | 4 | 150 SC | 640 (40 s) |

All: SymmetryType AAAA, Groupable true, armor by the Building armor rule (n = 1). Panel: no commands beyond selection until research is designed (research buttons are added then).

Costs are Space Crystals only for now; whether tech buildings cost refined resources (as the Tech Model intends) is decided in the numbers pass (user, 2026-12-07).

## Implementation impact
- The six buildings become available in the Beacon's Warp In (Advanced) menu (they are no longer "TBD, unavailable").
- 3x3 buildings follow the odd-sized Warp In placement (economy.md > Warp In > Warp In Command).
- Research stays TBD; the Navigation Spire and Psionic Amplifier unlock nothing producible yet.
- The refineries (Alloy Furnace, Essence Refinery, Flux Reactor) remain TBD (not part of this question).

## Verification
- From an established Beacon, Warp In (Advanced) offers all six; each warps in over its WarpInTime for its cost, with HP/Shields interpolating from the Beacon's.
- Once an Exophysics Engine stands, the Slinger is producible at the Bio Portal; a Relay Array unlocks the Observer and Transporter at the Robo Portal.
- Selecting any of them shows its stats and an empty command panel.
