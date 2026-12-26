# Q0349 — Does a direct Artillery Rig shell still kill the Hand of Heaven at 128 × 68?

- **Date**: 2026-12-25T23:55:44Z
- **Blocking**: no. Proceeding as written: MaxHP 240, so a direct Rig shell leaves it at about 14 HP. The test of that kill is ignored until this is answered.
- **Docs**: `factions/cults/units/hand_of_heaven.md > Attributes` (MaxHP 240 and its arithmetic); `factions/gdo/units/artillery_rig.md` (the deployed attack: 750 over a 96 su radius); `systems/combat.md > AoEDamage`

## Question
At its current Silhouette, 128 × 68 su, a direct Artillery Rig shell does about **225.5** damage to the Hand of Heaven. Its MaxHP is 240. Should a direct shell kill it, as the doc's arithmetic says?

## Context
The MaxHP note says that "a direct Artillery Rig shell, the whole vehicle inside the blast, does about 265 and kills it". That figure fits the 128 × 80 Silhouette: 750 × 10,240 / (π × 96²) ≈ 265.3. 1102 narrowed the vehicle to 128 × 68 (8,704 su²). The whole vehicle still fits inside the 96 su blast: its half-diagonal is about 72.5 su. But its share is now 750 × 8,704 / 28,953 ≈ **225.5**. With PointArmor 0 nothing reduces it further, so the shell leaves it at about 14.5 HP.

## Options
- **A — keep 240 HP**: a direct shell no longer kills it, and a second hit of any kind finishes it. The doc's arithmetic needs correcting. No code change: the ignored test is rewritten to expect survival.
- **B — lower MaxHP to 225 or less** (for example 220): a direct shell kills it again. One value changes. The other figures in the note shift: a Rocketman's centred missile does the full 100, so 3 still kill it.
- **C — something else**, such as a different width or blast.
