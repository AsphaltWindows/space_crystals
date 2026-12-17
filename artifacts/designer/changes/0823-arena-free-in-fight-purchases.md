# 0823 — Arena: in-fight purchases are free

- **Date**: 2026-12-17T18:05:00Z
- **Answers**: —
- **Docs**: `core/arena.md > Setup` (In-fight purchases are free), `core/arena.md > After a fight > Results`

## What changed and why
Sides start with no resources, but the user wants things bought during combat to be usable and testable: a Field Engineer's Bunker or First Aid Tent, Buy Mine, Build Drone. The user accepted either a free rule or a per-side budget. The designer's recommendation, free, was taken:
- Anything bought or built during a fight **costs nothing** and takes its **normal time**.
- The results show what each side **would have spent** in the fight.
- A side can **build only what the Arena lets you place**. A Field Engineer can build a Bunker or Tent mid-fight, but not a Barracks.

## Implementation impact
- In the Arena, purchases skip the resource check and deduction, but keep their build or purchase time.
- Building mid-fight is limited to the Arena's placeable kinds.
- Track the would-be spending per side and show it in the results.
- This completes the open point noted in 0822.

## Verification
1. In a fight, a Field Engineer builds a Bunker. It takes its normal 20 s and costs nothing.
2. The same Field Engineer can't start a Barracks.
3. A Twister buys a mine (5 s).
4. The results list 100 + 25 Space Crystals as would-be spending.
