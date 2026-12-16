# Q0283 — Point-blank: a vehicle that faces its target never has it touching its side

- **Date**: 2026-12-16T00:57:32Z
- **Blocking**: no — proceeding on assumption: A, as written (half the attacker's shorter side).
- **Docs**: `systems/mechanics/damage_by_distance.md` (Point-blank, Smooth falloff); `factions/colonists/units/lancer.md` (attack stats)

## Question
MaxDamage applies up to half the attacker's Silhouette width (its shorter side). A Lancer (48x32 su) turns its hull to face what it beams, so a target touching it touches its **front**, 24 su from its centre, and takes 9 − 6 × 8 / 240 = 8.8, rounded down to **8**, not 9. In play it never deals its MaxDamage. Is that intended, or should a target touching the attacker anywhere take MaxDamage?

## Context
Implementing 0697 (M18-R1). The code is as written: `falloff_damage` gives MaxDamage up to half the shorter side. The entry's Verification ("a Lancer beaming a target touching its side deals the full 9") holds only for side contact, which a Lancer beaming forward doesn't get: in a sim duel the target ends touching its front and takes 8 (7 against a Peacekeeper's armor). The tests check the 9 on the falloff function directly. Round attackers (infantry) aren't affected: their radius is the same all round.

## Options
- **A (proceeding)**: as written, half the shorter side. A vehicle facing its target deals a little under MaxDamage at contact (the Lancer 8); MaxDamage is reached only by a target at its side.
- **B**: the attacker's extent along the line to the target (half its length straight ahead, half its width straight out of a side): any target touching it takes MaxDamage, whichever side. The Lancer deals 9 at contact.
- **C**: half the longer side. Any contact deals MaxDamage; a target slightly off the side, not touching, also does.
