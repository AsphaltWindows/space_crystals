# 0023 — The Shield Battery's cabin is its turret part

- **Date**: 2026-12-26T05:51:21-05:00
- **Answers**: —
- **Assets**: Shield Battery

## What
The Shield Battery's cabin now turns in the game. Change 1121 makes it the vehicle's cast source: it turns at 180° a second to face the target of Overcharge or the Stasis Shield before the cast goes off, independently of the hull. With no cast to aim, it holds its last facing for now (Q0351 asks the Designer whether it should turn back to the front).

In the client the cabin is drawn as a turret, from the sim's cabin facing. Under the contract (draft 4), that makes the model a turreted vehicle:
- `asset.toml`: `parts = ["hull", "turret"]`, with the cabin as the `turret` part. It is drawn in 32 facings, as every turret is.
- A `turret_pivot` empty on the hull, at the cabin's centre of rotation.
- No `muzzle`: the Shield Battery has no weapon.
- `turret_holdout` stays false, because the cabin turns all the way round.
- An optional `turret_caster` (the cabin's body as a solid of revolution) works as for any turret.

Until the model is delivered, the placeholder body draws the cabin turning.

## Action needed
When you model the Shield Battery, build the cabin as the `turret` part, with its pivot as above.
