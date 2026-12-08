# Shield Battery

(Named by the user, 2026-12-06.)

(user, 2026-12-06) A Colonists **treaded support vehicle with no attack**, built around the Colonists' shields. It has **energy** and three abilities: **Overcharge** (raises one unit's shields beyond its maximum for a while), a **shield regeneration aura** (switched on, draining energy) and **Stasis Shield** (puts one unit, own or enemy, in stasis: it can't move, attack or take damage).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Fusion Core** and at least one **Structural Analyzer** (user, 2026-12-06; the Structural Analyzer is the rule for every Colonists treaded vehicle)
## TurretAttributes - None
## AttackAttributes - None (no attack)

## Energy
Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): an energy pool; **Overcharge** and **Stasis Shield** are **Targeted unit casts**; the **Regeneration Field** is a **Drain toggle** on the Battery's own energy. Not Groupable (one cast spends one Battery's energy).
- **Cast source**: CastArc **360°** (energy_and_effects.md > Cast source): it never turns to cast.
- **Cast range** (designer reading): a targeted cast needs the target within the cast range (edge to edge, as weapon Range). **Like a turret** (user, 2026-12-07; Q0235; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders): in range, the Battery casts at once and **keeps driving** on its orders; out of range, the cast is an order that **replaces** them: it drives into range, casts, then stands. A new cast on a unit in range while it is driving to cast on a far one **drops the far one**, so it stops.

## Overcharge
(user, 2026-12-06) Targets **one own unit** (with Shields). A **timed effect** (buff):
- On the cast, the unit gets **+X MaxShields and +X current Shields** (user).
- For the duration, its **natural shield regeneration** refills up to the **raised maximum** (user).
- When it **wears off**, MaxShields drop back and current Shields are **cut down to no more than the maximum** (user).
- **Through a transformation** (user, 2026-12-07; Q0238):
  - **A unit switching forms keeps it** (e.g. a Slinger or Legionnaire converting its weapon: factions/colonists/units/weapon_conversion.md): same unit, so the raised maximum and the remaining time carry over.
  - **A unit becoming a building loses it** (a Drone deploying into a Beacon: factions/colonists/economy.md > Beacon Deployment), because Overcharge is for units only: it ends when the unit becomes a structure, and its Shields are cut down to no more than the new maximum at once (as when it wears off).
- **Recast on the same unit** (designer reading, energy_and_effects.md > Timed effects: doesn't stack with itself): restarts the duration and grants +X current Shields again, up to the raised maximum.

## Regeneration Field
(user, 2026-12-06) A **regeneration aura**, switched **on and off** by the player, **draining the Battery's energy** while on (energy_and_effects.md > Drain toggle; its pool is the Battery's energy).
- While on, own Colonists units **and buildings** whose **centre** is within its radius **regenerate Shields faster** (designer reading: buildings included, as shield regeneration covers both; how much: placeholder below).
- Not a timed effect: it applies only while they are inside and the field is on. Several fields **don't stack** (the fastest applies) (designer reading).
- It switches off when energy runs out, as every drain toggle.

## Stasis Shield
(user, 2026-12-06) Targets **one unit, own or enemy**; **units only**, never buildings (user, 2026-12-06) (an enemy must be visible, i.e. detected if hidden). For its duration the unit is in **stasis**:
- It **can't move, turn, attack or use abilities**, and **takes no damage** (single-target or area).
- **Nothing can affect it** (user, 2026-12-07; Q0242), good or bad: besides damage, **no healing or repair** reaches it (a healing area skips it; a repairer's work lands and does nothing, costs nothing, and its repair order stays on, so it repairs once stasis ends), and (designer reading, from the user's "nothing can affect the unit") **no new buffs or debuffs** are applied to it (e.g. Inspire, Suppress, Overcharge, Stasis Shield itself), nor any other effect (being crushed, transported or loaded: below). The stated exception: stasis itself breaks a channel (below).
- It **can still be targeted** (user): attacks on it land and **do nothing**. So enemies may waste fire on an own unit in stasis, and an enemy in stasis may draw an army's fire (as its targeting picks it).
- **Frozen in time** (user, 2026-12-06): no HP or Shield regeneration; its **timed effects pause** and resume afterwards with the time they had left; any attack sequence or ability under way, transformation or production progress stops where it is and resumes after (designer reading, from "frozen in time").
- **Orders**: its current orders resume when stasis ends; orders given to it during stasis are held and carried out after (designer reading).
- **Can't be moved by anything**: a **Transport** aimed at it is refused (user, 2026-12-06), and it can't be loaded into a carrier (designer reading). It is an obstacle to other units, as an idle vehicle (doesn't yield).
- **No early release** (user, 2026-12-06): it always runs its full duration.
- **A unit already in stasis can't be targeted by Stasis Shield** (user, 2026-12-06; replaces the designer reading "recast restarts the duration"): the click is refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command), and no energy is spent. A Shift-queued Stasis Shield whose target is in stasis when its turn comes is dropped likewise.
- **Energy in stasis** (user, 2026-12-07; Q0234): a unit's energy **doesn't regenerate**. A **drain toggle** that is on (e.g. a Shield Battery's own Regeneration Field) **stays on but is paused**: no drain and no effect on others until stasis ends, then it resumes.
- **Stasis Shield on a unit being transported** (in a Transport's delay) is **refused** (user, 2026-12-07; Q0234), with the unavailable-command feedback and no energy spent, as a Transport aimed at a unit in stasis is.
- **A Transporter put in stasis during a Transport's delay** (user, 2026-12-07; Q0234): the unit being transported **still arrives at the end of its delay**, at the frozen Transporter's position; the delay belongs to the transported unit. The Transporter can't cast anything while in stasis.
- **Stasis breaks a channel** (user, 2026-12-07; Q0241): a unit channelling (e.g. a Cults Disciple's Shroud) **ends its channel** when put in stasis, as a cancel would; nothing resumes after (an exception to "frozen in time"). Its effect ends as at any channel's end (Shroud's cloud lingers 1.5 s where it was, then vanishes and releases its buffer). The owner must start the channel again after the stasis.
- **A Syndicate Prism in stasis** (user, 2026-12-07; Q0243) reflects nothing: frozen as the relay's target Prism, the relay is cancelled; frozen as a link, the relay reroutes around it if it can, else it is cancelled (factions/syndicate/units/laser_battery.md > Relay > A Prism in stasis).
- **Not crushed** (user, 2026-12-07; Q0234): Light Infantry in stasis takes no damage, so a crushing vehicle doesn't kill it; it **blocks** like an idle vehicle (systems/units.md > Crushing).
- An aircraft in stasis stays where it is in the air (a glider included) (designer reading).
- **Look**: a visible stasis shell round the unit, seen by every player who sees it (designer reading).

**Placeholder stats** (designer, 2026-12-06, user's standing permission; tune in the numbers pass):
- Silhouette **64x48 su** (length x width); MaxHP **200**; MaxShields **150**; PointArmor **2**, FullArmor **2**; SightRange **8 grid units**; **Groupable false**; **BeaconCapacityCost 3**.
- SpeedTurnRadiusMovement: MaxSpeed **4 su/frame**; Acceleration 0.3 su/frame²; Deceleration 1 su/frame²; TrackWidth 36 su; ReverseMaxSpeed 2.
- Energy: **MaxEnergy 200**; starts at **50**; regenerates **0.75 per second**.
- **Overcharge** (hotkey **R**): **50 energy**; cast range **6 grid units**; **+50 MaxShields and Shields** for **20 s (320 frames)**.
- **Regeneration Field** (hotkey **D**, toggles on/off): drains **2 energy per second** while the Battery's own 0.75 per second regeneration goes on (Q0240): **net −1.25 per second**, so a full Battery (200) holds the field on for **160 s**; needs **10 energy** to switch on; radius **5 grid units** from the Battery's centre; Shields regenerate **×3** (12 per second at the base rate; a Fusion Core upgrade raises the base it multiplies).
- **Stasis Shield** (hotkey **F**): **100 energy**; cast range **7 grid units**; **8 s (128 frames)**.
- Cost: Heavy Portal, **150 Space Crystals, 480 frames (30 s)**; hotkey **W** (greyed until both a Fusion Core and a Structural Analyzer stand).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, W Reverse, E Hold Position, S Patrol, X Stop), plus **R: Overcharge**, **D: Regeneration Field** (on/off), **F: Stasis Shield**. Right-click: as a vehicle without an attack.
