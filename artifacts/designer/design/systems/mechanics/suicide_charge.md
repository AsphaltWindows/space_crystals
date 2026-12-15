# Mechanic: Suicide Charge (detonate on contact)

(Mechanics doc, 2026-12-14; user. Users: the Cults **Seeker** and **Sparrow**, through the **Last Resort** ability: factions/cults/units/seeker.md, sparrow.md.)

A **targeted** ability: the unit **charges a target** and, on reaching it, **destroys itself in a blast** centred on the **point of contact**.

## Rules
- **Targeted on an object** (user, 2026-12-14): left-click a unit or building of the domain the unit's charge can reach (parameter: e.g. ground objects for a ground vehicle, air units for an aircraft). **Not a location** (user). Same validity as an Attack target (designer reading: an object the player sees, not hidden unless detected; the unit itself is not valid).
- **It is an order** (designer reading, as Attack): it replaces the current orders (Shift-queueable); the unit goes to the target, following it as it moves (systems/controls/command_behaviors.md > MovingToObject).
- **Detonation** (user, 2026-12-14): the moment the unit's shape **touches** the target's, it **detonates**: an **area hit** (systems/combat.md > AoEDamage) whose circle is centred on **the point of the target closest to the unit** (the contact point), not on the target's centre. The unit is **destroyed** by it.
  - **Friendly fire** as every area hit: everything of the blast's domain in the circle, whoever owns it, takes its share (parameter: the blast's domain).
  - With the circle on the target's edge, at most about half of it covers the target; the rest falls around it.
- **Target lost** (designer reading, as Attack): if the target dies, or leaves the player's vision (and isn't a remembered structure), the order ends and the unit stops, idle; **it doesn't detonate**.
- **Groupable** units: every selected unit of the group charges (systems/controls/selection.md > No smart-casting; user, 2026-12-14: the Seeker stays groupable).
- **Stasis, disabled**: a charger **put in stasis drops its charge** with all its orders (user, 2026-12-15; Q0269; as every order: systems/mechanics/stasis.md > Orders are dropped; replaces the designer reading "its charge waits"): it is idle when the stasis ends. A **disabled** charger keeps its orders (systems/mechanics/disabled.md), so its charge waits (designer reading). A **target** in stasis can't be affected, so the charge waits for it (designer reading).
- **Parameters**: target domain; blast Damage and AoERadius; blast domain; hotkey.

## Used by (index only)
Cults Seeker and Sparrow (Last Resort; factions/cults/structures/grease_pit.md > Research > Last Resort).
