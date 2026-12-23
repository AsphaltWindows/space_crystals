# Mechanic: Refract (temporary invisibility)

(Mechanics doc, 2026-12-14; user. Users: the Syndicate **Assault Bike**, **Shadebringer**, **Phantom** and **Specter**.)

An **instant, self-cast ability on a cooldown** (systems/mechanics/ability_cooldowns.md: no energy) that makes the unit **invisible for a short time**.

## Rules
- **The same for every unit** (user, 2026-12-23): **duration 4 s** (user: 5 s was "a bit much"; was 5 s, designer placeholder, 2026-12-14); **cooldown 30 s** (designer placeholder, 2026-12-14, unchanged). Every Refract unit (Assault Bike, Shadebringer, Phantom, Specter) uses these values.
- **Cast** (user, 2026-12-14): press it; the unit becomes **invisible** at once for its **duration** (parameter), then the ability goes on **cooldown** (parameter; it starts at the cast, as every cooldown: ability_cooldowns.md > When it starts).
- **Invisible** (systems/mechanics/stealth_and_detection.md > Hidden): enemies can't target it, and see only its **refraction** where they have vision; **detectors** reveal it; **area damage** still hits it. Its owner sees it outlined.
- **Firing or using any other ability ends it** (user, 2026-12-14): Refract **ends at once** when the unit **fires** (its attack reaches the Firing phase: the shot goes out; aiming alone doesn't end it; designer reading) or **uses another ability** (e.g. switching on a Shadebringer toggle). So it is for slipping in, escaping and repositioning, with at most one surprise opening shot from hiding. Moving doesn't end it.
- **A toggle already on** (designer reading, 2026-12-14; **confirmed by the user**, 2026-12-23: "Refract should cancel the toggles"): an ability that is **in use** counts as using it, so casting Refract **switches off** the unit's active toggles (e.g. the Shadebringer's Sludge and Cover); switching one on again ends Refract.
- **Orders** (designer reading): an instant self-cast, not an order: the unit **keeps its orders** and carries on (energy_and_effects.md > Instant cast). An attack order carries on too, and its first shot ends Refract. Shift-queueable as every unit ability (energy_and_effects.md > Queueing).
- **Not a timed effect that stacks**: casting again needs the cooldown; nothing else refreshes it.
- **Entering the Tunnel Network ends it** (user, 2026-12-14; Q0262): a unit comes out of the network visible; invisibility is never carried through it (as the Shadebringer's toggles switch off on entering: factions/syndicate/units/shadebringer.md > Trail rules). Its **cooldown keeps running** inside (systems/mechanics/ability_cooldowns.md).
- **Aircraft at the Syndicate air doors** (user, 2026-12-14; Q0263): the Phantom and the Specter can't cast it while descending into or rising out of an air door.
- **Stasis** (systems/mechanics/stasis.md: frozen in time): the duration and the cooldown pause.
- **Disabled** (systems/mechanics/disabled.md): a disabled vehicle can't use abilities, so it can't cast Refract; a Refract already running **keeps running** (being disabled isn't firing or using an ability; designer reading).
- **Groupable** units: Refract goes to every selected unit of the group (systems/controls/selection.md > No smart-casting), each refracting itself.
- **Shown** (designer reading): a short shimmer at the cast, seen by everyone who sees the unit, then the refraction.

## Tech gate
(user, 2026-12-14) The Syndicate's Refract is unlocked by the **Refract** technology at the Optics Lab (factions/syndicate/structures/optics_lab.md > Research > Refract); until then the button is greyed.

## Hidden attackers
This is the first hidden unit with a weapon (stealth_and_detection.md > Not yet designed > Hidden attackers). For Refract the answer is the rule above: **the unit can fire, but firing ends Refract**, so the shot itself comes from a visible unit.

## Used by (index only)
Syndicate Assault Bike, Shadebringer, Phantom, Specter (factions/syndicate/units/assault_bike.md, shadebringer.md, phantom.md, specter.md; the aircraft added by the user, 2026-12-14).
