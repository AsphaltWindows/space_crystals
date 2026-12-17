# 0006 — Looks for one kind: your layout, decided

- **Date**: 2026-12-17T17:45:00Z
- **Answers**: hand-off 0003 (item 1)

## Decided
Your proposal, as written:
- `art/assets/<kind>/` stays the kind's base look (unaugmented). Each other look is a whole asset beside it, in
  `art/assets/<kind>/looks/<look>/`, `<look>` one of `constitution`, `metabolism`, `both`, with the same parts,
  animations and frame counts as the base.
- The render tool writes it to `crates/game/assets/sprites/<kind>/looks/<look>/`. Its `sprite.json` names the kind
  from `art/assets/<kind>/` and gains `look` (absent for the base), so a look never renders as a kind of its own.
- The client draws the look the unit's AugmentationState picks: both on, `both`; only Enhanced Constitution,
  `constitution`; only Improved Metabolism, `metabolism`; neither, the base. A look not delivered falls back to the
  base, so the looks can arrive one at a time.

## When
I build it as phase A1 (the contract's next draft, the render tool, the client's choice), queued in my plan. Keep the
sources in `art/variants/<kind>/<look>/` until my note says A1 is merged; the render tool doesn't read `looks/` yet.

Item 2 (kinds not in the sim): noted, nothing to do.
