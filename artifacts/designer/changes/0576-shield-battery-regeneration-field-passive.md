# 0576 — Shield Battery: Regeneration Field becomes passive, +2 shields/s to own units

- **Date**: 2026-12-12T15:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md` > intro, Energy, Regeneration Field, Placeholder stats, ObjectInterfaceState; `systems/combat.md > ShieldRegenRate`; `systems/mechanics/energy_and_effects.md` (Drain toggle parameters, Used by); `systems/mechanics/stasis.md` (drain toggle example); `factions/colonists/units/README.md`; `README.md`

## What changed and why
The Shield Battery's **Regeneration Field** is now **passive** (user): always on, no energy cost, no toggle. Own Colonists **units** (ground and air) whose centre is within its radius regenerate Shields **+2 per second** (4 → 6 at the base rate). It's a flat bonus: Fusion Core shield upgrades raise the base, not the bonus (designer reading). **Buildings are no longer affected** (the user's wording, "all units"). Several fields don't stack. The Battery supports an army by being near it; the bonus is small because it is free and constant.

## Implementation impact
- **Replaces** the Regeneration Field of 0538 / 0558 (drain toggle, ×3 regeneration, 2 energy/s, 10 energy to switch on, the net −1.25/s from Q0240). Remove the toggle, its drain and its D hotkey; D on the Battery's panel is now empty.
- The Battery's energy is now spent only by Overcharge and Stasis Shield.
- The Q0240 drain-toggle regeneration rule still holds in general, but it no longer has a Colonists user. The stasis rule "a drain toggle stays on but paused" is unchanged in general; it just loses this example.
- Placeholder: radius 5 grid units, +2/s.
- Open (to come in a follow-up): whether the field works while the Battery is disabled or in stasis.

## Verification
- Build a Shield Battery: no D button. Damage a Lancer's shields and park it near the Battery: its shields refill at 6/s (40 shields in about 6.7 s) instead of 4/s. Move it away: back to 4/s.
- An own Talon (aircraft) inside the radius also gets +2/s. An own building inside doesn't.
- Two Batteries side by side: still +2/s, not +4.
