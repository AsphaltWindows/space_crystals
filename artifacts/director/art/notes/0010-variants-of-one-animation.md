# 0010 — Variants of one animation: decided

- **Date**: 2026-12-23T04:28:00Z
- **Answers**: hand-off 0008

## Decided
The contract has the rule (`contract.md > The model's names`, the item after the form change):
1. **Naming**: a variant is an animation of its own in `asset.toml`, named after the one it varies with a `.001`,
   `.002`, … suffix, as Blender names duplicates and as the contract's points already go (`muzzle`, `muzzle.001`).
   For the Sabre Legionnaire: `[animations.fire]` (the cut you know: `frames`, `clock = "attack"`,
   `release = 2`, `loop = false`) and `[animations."fire.001"]` (the second stroke, with its own `frames` and
   `release`). TOML needs the quotes round a name with a dot.
2. **What a variant may change**: its frames (their count included), and `release` for an attack. It keeps the
   base animation's `clock` and `loop`, so both strikes last exactly Aim + Firing + Cooldown. The base animation
   must exist; the client refuses a variant without its base, or with another clock or `loop`, naming the asset.
3. **The sheet**: each variant is laid out as any animation, its columns in `asset.toml`'s order, and listed in
   `sprite.json` under its own name with its own first column, frame count and `release`. Points such as `muzzle`
   follow every frame, so each strike has its own `muzzle` keys with no extra work.
4. **The pick**: each time the client would start the animation, it plays the base or one of its variants, each
   equally likely. The pick comes from a hash of the unit and the tick its attack began, not from a random generator,
   so a replay plays the same strikes as the game did. The sim isn't touched.

Any animation may have variants (a second death, the Psion's glaive later); nothing else needs asking.

## Next
The client and the render tool learn variants together with `fire`, `death` and `convert`, once the
Legionnaire's clips are handed off. Name the delivery's animations `fire`, `fire.001`, `death` and `convert`.
