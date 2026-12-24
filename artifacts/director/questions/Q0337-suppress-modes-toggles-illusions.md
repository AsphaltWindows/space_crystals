# Q0337 — Suppress against modes, drain toggles and illusions

- **Date**: 2026-12-24T11:11:12Z
- **Blocking**: no. Proceeding on the readings below, as built.
- **Docs**: `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)` (Suppress); `factions/cults/units/prayer_mobile.md > Abilities`; `factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)`; `systems/mechanics/energy_and_effects.md > Drain toggle`; `factions/cults/units/disciple.md`, Mirage's Shroud mirroring.

## Question
A suppressed unit can't make weapon attacks or cast abilities, and its channel ends; its other running effects carry on. Three cases that rule doesn't settle:
1. **Modes.** May a suppressed unit switch a mode: the Peacekeeper's Riot Shield (its doc calls it a toggled ability), the Legionnaires' Convert, the Hand of Heaven's Payload, the Artillery Rig's Deploy and Undeploy?
2. **Drain toggles.** May a suppressed Shadebringer switch Sludge or Cover off? Switching them on is refused.
3. **Illusions.** Should a suppressed illusion still mirror the Shroud its parent starts? Its parent isn't suppressed.

## Context
These are the Cults' energy and Suppress changes (0953 to 0955). Suppress refuses every cast at the press, with nothing spent. A queued cast is dropped at its turn. A channel in progress ends at once. Toggles already on, timed buffs and modes carry on.

1. **Modes**: built as not casts, so a suppressed Peacekeeper can still raise or lower its Riot Shield. The Peacekeeper's doc does call the shield a toggled ability, and that is the closest case.
2. **Drain toggles**: switching one on is a cast, so it is refused. Switching it off is not: it ends a running effect, which the rule otherwise leaves running.
3. **Illusions**: they can't cast. When their parent starts channelling Shroud, they play the same animation without a cloud. A suppressed illusion still does that, as built. So a watching enemy who suppressed the whole group sees channelling only on illusions: their suppressed parent couldn't channel.

## Options
1. Modes:
   - **A (as built)**: a mode isn't a cast. Suppress doesn't touch it.
   - **B**: switching a mode counts as casting an ability and is refused. Riot Shield, Convert, Payload and Deploy then wait out the 4 s. The change is small: one more check, where each mode's press is handled.
2. Drain toggles:
   - **A (as built)**: off is allowed, on is refused.
   - **B**: both are refused while suppressed. The toggle stays as it was, draining or not.
3. Illusions:
   - **A (as built)**: the mirror isn't a cast. A suppressed illusion still mirrors.
   - **B**: a suppressed illusion acts as its parent would if it were suppressed: it mirrors no Shroud started during the Suppress, and a mirror in progress ends when Suppress lands. The illusion then keeps its disguise. The change is small: the mirror checks the illusion's own Suppress.
