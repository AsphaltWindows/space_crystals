# Q0247 — The Psion: the anchor when its Psion dies or is Transported; Preserve's cooldown in its own stasis

- **Date**: 2026-12-12T12:25:00-05:00
- **Blocking**: no — proceeding on the assumptions marked below (M8-3 builds Preserve, M8-5 the anchor); each is a small change if the answer differs.
- **Docs**: `systems/mechanics/anchored_teleport.md > Stage 1: launch`, `> Stage 2: teleport`; `systems/mechanics/ability_cooldowns.md`; `factions/colonists/units/psion.md > Preserve`

## Question
1. **The anchor without its Psion.** If the Psion dies while its Phase Anchor projectile is flying, does the projectile vanish at once, or fly on to the end of its flight and fizzle? And if the Psion is Transported (by a Transporter) during the flight, can it still Phase Shift to the projectile afterwards?
2. **Preserve's cooldown.** Preserve's 30 s cooldown starts when it is used, and the Psion then spends 3 s in stasis, during which its cooldowns pause (`ability_cooldowns.md`). Read literally, Preserve is ready again 33 s after use. Is that intended, or does Preserve's own cooldown keep running during the stasis it started?

## Context
The anchor is a warning to the opponent (`anchored_teleport.md`), so it might be meant to stay visible even with no Psion left to follow it. The docs don't cover the Psion dying or being moved mid-flight. The cooldown pause in stasis is a designer reading (0566) that meets Preserve's own stasis.

## Options
1. (a) **It vanishes with its Psion** (assumption: nothing is left to teleport), and after a Transport the Psion can still Phase Shift (assumption: nothing stops it); (b) it flies on and fizzles even after the Psion dies.
2. (a) **As written: ready after 33 s** (assumption); (b) Preserve's own cooldown runs through its own stasis: ready after 30 s.
