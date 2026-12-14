# 0615 — Refract (temporary invisibility) for the Assault Bike and Shadebringer

- **Date**: 2026-12-14T10:15:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/refract.md` (new); `factions/syndicate/units/assault_bike.md > Refract (ability)`, placeholders, ObjectInterfaceState; `factions/syndicate/units/shadebringer.md > Refract (ability)`, placeholders, ObjectInterfaceState; `systems/mechanics/stealth_and_detection.md` (Hidden attackers, Used by); `systems/mechanics/ability_cooldowns.md` (Used by); READMEs

## What changed and why
(user) The Assault Bike and the Shadebringer get **Refract**: an instant self-cast on a cooldown that makes the unit **invisible** (stealth_and_detection.md > Hidden: refraction shown, detectors reveal, area damage hits) for a short time. **Firing or using any other ability ends it** (user). This also settles the "hidden attackers" question for Refract: a refracted unit may fire, but its shot ends the invisibility.

## Implementation impact
- New mechanic + ability D on both units. Placeholders: duration 5 s, cooldown 30 s (from the cast), no energy, no tank cost.
- Ends when: duration runs out; the unit's attack reaches Firing (aiming alone doesn't); it uses another ability.
- Designer readings: casting Refract switches off the Shadebringer's active toggles (a toggle on counts as using an ability); orders kept (instant cast), attack orders carry on and the first shot ends it; Shift-queueable; paused in stasis; a disabled vehicle can't cast it, but a running Refract continues while disabled; Groupable → all selected refract.

## Verification
- An Assault Bike presses D: enemies see only a shimmer and can't target it (unless a detector is near) for 5 s; a Grenadier's blast on it still damages it; when it fires its mortar it becomes visible at the shot; D is then greyed for the rest of 30 s from the cast.
- A Shadebringer laying Sludge presses D: Sludge switches off and it turns invisible; pressing R (Sludge) ends Refract.
