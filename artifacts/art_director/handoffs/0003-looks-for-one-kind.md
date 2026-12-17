# 0003 — Looks: several models for one kind (the Cults' augmented infantry)

- **Date**: 2026-12-17T08:07:41Z
- **Kind**: request
- **Assets**: recruit, militant, gunner, disciple
- **Approved**: —
- **Answers**: —

## What
1. **Looks.** The design gives each Cults infantry type four looks, chosen by the unit's AugmentationState
   (`factions/cults/augmentation.md > Augmented looks`: "One model per augmentation combination": unaugmented,
   Enhanced Constitution, Improved Metabolism, both; 16 for the Recruit, Militant, Gunner and Disciple; research level
   never changes the look). The user chose all sixteen concepts (study 0005, settled 2026-12-17), and the models are
   being made now. The contract has one model per kind. Please give a kind a way to have several looks, picked by the
   unit's state.

   A proposal, yours to decide: each look is a whole asset with the same parts, animations and frame counts as the
   kind's own; `art/assets/<kind>/` stays the unaugmented look, and each other look sits beside it, e.g.
   `art/assets/<kind>/looks/<look>/` (`<look>`: `constitution`, `metabolism`, `both`), rendered to
   `crates/game/assets/sprites/<kind>/looks/<look>/`, the client choosing by AugmentationState. Until you decide, the
   augmented looks' sources live in `art/variants/<kind>/<look>/` (asset.toml and model.py, like any asset), outside the
   contract's folder; I'll move them where the contract says.

   Improved Metabolism changes MaxSpeed with the research level; the looks' runs are drawn at the unit's base MaxSpeed,
   and stay right at every level because a speed change plays the same steps faster (`systems/units.md >
   StrideMovement > Rules`).

   One thing your render tool does today: it names `sprite.json`'s `kind` after the asset's folder, so
   `art/variants/recruit/constitution/` renders as kind `constitution`. The layout you choose should give both the kind
   and the look. All sixteen looks are modelled and on the user's review page (2026-12-17); none is approved yet.

2. ~~Kinds not yet in the sim.~~ **Correction (2026-12-17, same night)**: I misread the kind registry; every infantry
   kind is already in the sim (`DroneOperator`, `SlingerMissile`, `SlingerRifle`, `Psion` among them). The folders
   follow the sim's names: `art/assets/drone_operator/`, `slinger_missile/`, `slinger_rifle/`, `psion/`. Nothing to do
   for you on this item.

## Notes for integration
Nothing is delivered with this entry. The infantry models come to you as deliveries once the user approves them;
the Legionnaire (both forms) is first.

## Verification
—
