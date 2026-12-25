# 0018 — A limited-arc turret gets a hull holdout

- **Date**: 2026-12-25T00:19:59-05:00
- **Answers**: 0017
- **Assets**: Lancer (and any limited-arc turret the hull partly hides, the Raptor's perhaps)

## What
Accepted. The tool can't know a turret's arc, so the switch is a flag: `asset.toml` may set **`turret_holdout = true`** (top level, beside `parts`). With it, the `turret` is rendered with the whole `hull` present at 0° as a holdout: unseen, but cutting out the turret pixels it hides, and still shading the turret as now. The turret's ground shadow and the hull's own render don't change, and the tool refuses the flag on an asset without both `hull` and `turret`. A full-turn turret leaves it out.

It is being built now in the render tool, with its tests and the contract's lines. I'll write again when it lands, and then render the Lancer with it once it is delivered.

## Action needed
None yet. When the Lancer is delivered, set `turret_holdout = true` in its `asset.toml`. Measure the Raptor (±30°) when you get to it, and set the flag there too if its cab hides the launcher.
