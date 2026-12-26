# Mechanic: Energy, Casts and Timed Effects

(Mechanics doc, 2026-11-28; Q0193. Defined independently of any unit; gathers rules previously written in the Disciple's, Prayer-mobile's, Shrine's, Null Chamber's and Augmentations docs; no rule changed in the move.)

Three parts: **energy pools** (what casters spend), **cast archetypes** (how an ability is used), and **timed effects** (buffs and debuffs that casts and services apply). A caster's doc says which it uses, with parameters and exceptions.

## Energy pools
- **Parameters**: MaxEnergy; starting energy; regeneration (a flat rate per second, or per unit inside, e.g. per Recruit in a Shrine, with none when empty).
- **One base regeneration for every unit** (user, 2026-12-23): "all energy regeneration should be the same": every unit with energy regenerates **0.75 per second** (0.9375 with its faction's max-energy upgrade), Cults and Colonists alike (the Disciple and Prayer-mobile were 0.5). Timed boosts (the Shrine's Empowerment) add on top. The **Shrine** (a structure fed by Recruits) regenerates the same **0.75 per second per Recruit inside** (user, 2026-12-23; was 0.25), so 6 per second when full of 8.
- **Regeneration continues while channelling** (user, 2026-11-26; Q0113).
- A pool can be **boosted** by a timed effect (e.g. a regeneration buff adds to the rate).
- **Max-energy upgrades raise regeneration too** (user, 2026-12-16): **for every energy user**, any research that raises a pool's MaxEnergy by 25% also raises its **regeneration by 25%**. This is a general rule and covers future energy users and upgrades too. Today the energy users are the Disciple, Prayer-mobile, Shrine, Psion, Transporter and Shield Battery, all covered by Fervor, Power Cells or Psionic Resonance (200 → 250); GDO and the Syndicate have none. Designer reading: it multiplies the pool's **own base rate** (for the Shrine, the per-Recruit rate), not timed boosts such as Empowerment's +1 per second.
- **Shown to every player** who sees the caster (bar and InfoPanel line), as HP and Shields are (placeholder M5-N4a, kept by the user).
- **One press, one caster**: casters are **not Groupable** (each press casts from one caster, Tab to the next; systems/controls/selection.md > No smart-casting).
- An ability pressed without enough energy is refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command).

## Cast source (like a turret)
(user, 2026-12-07; Q0235 follow-up) Every caster casts from a **cast source** that works **like a turret**, with its own **CastArc** (its turn angle, relative to the caster's facing). The caster doesn't stop or turn to cast while the cast can be aimed within the CastArc (and the cast range, if any).
- **CastArc 360°** unless the caster's doc gives a narrower one (designer reading): such a caster never turns **its body** to cast (Colonists Shield Battery, Transporter; the Shrine, a building).
- **A narrower CastArc** (e.g. the Cults Prayer-mobile, 90°): a cast aimed outside it needs the caster to **turn** (and so is an order: Targeted unit cast > Casting and the caster's orders).
- **Aiming within the arc is instant** (designer reading): the cast source has no turn rate of its own, **unless the caster's doc gives it one**.
- **A cast source with a turn rate** (user, 2026-12-25; first: the Colonists **Shield Battery's cabin**, 180° per second): it must **turn to face the target** before the cast goes off, and the cast goes off once its forward line **crosses the target's shape** (the same test as firing: systems/controls/command_behaviors.md > AttackingObject, Aiming; systems/combat.md > Range Measurement). While it turns, the caster **keeps its orders** (it carries on moving), as a turret turns on the move.
    - **At rest** (user, 2026-12-26; Q0351 option 1b): with no cast left to aim, the cast source **turns back to face the caster's front**, at its turn rate. (Unlike a weapon turret, which keeps its last facing.)
    - **The target leaves the cast range while it turns** (user, 2026-12-26; Q0351 option 2c): the cast **becomes an order**, as an out-of-range cast is (Targeted unit cast > Casting and the caster's orders). It **replaces the caster's orders**: the caster drives until the target is back in range, the cast source finishes turning, the cast goes off, and the caster then **stands**. Designer readings:
      - the replaced orders are dropped, not resumed, as with any order given without Shift;
      - this applies to every cast source with a turn rate (so far only the Shield Battery's cabin).
- Casts **around the caster** or **on itself** need no aim.

## Cast archetypes

### Instant cast
Pressed, it happens at once and spends its energy. Shape parameters:
- **Around the caster** (e.g. a circle of radius r around it) or **on itself** (e.g. creating objects beside it). (An arc in front, aimed by the caster's facing, was Suppress's shape until 2026-12-07; it is now a Targeted direction cast, below.)
- **Who it affects** (e.g. own infantry; every unit, own and enemy alike; not buildings; air included or not).
- An object is in the area when its **centre** is inside.

### Targeted area cast
Pressed, the player left-clicks a point (in vision, if the doc says so); the area there is affected at once. Same shape and "who" parameters; centre inside.

### Targeted direction cast
(user, 2026-12-07; the Cults Prayer-mobile's Suppress) Pressed, the player left-clicks **a point**; the cast's shape (e.g. an **arc of a given angle and length** from the caster) is **aimed toward that point**. The click **sets the direction only** (designer reading): a point farther than the shape reaches doesn't make the caster move; the shape keeps its own length.
- **Within the CastArc** (Cast source, above): cast at once; the caster **keeps its orders** (it carries on moving).
- **Outside the CastArc**: the cast is an **order** and, without Shift, replaces the orders: the caster **turns** toward the point, casts, then **stands**.
- Same "who" parameters as the other casts; an object is in the shape when its centre is inside.

### Targeted unit cast
(user, 2026-12-03; the Colonists Transporter's Transport) Pressed, the player left-clicks **one unit** (on the main map or the minimap, if the doc allows); the cast acts on that unit. Parameters: **which units** are valid (e.g. any own unit, anywhere on the map); the **cost** (fixed, or depending on the target, e.g. 25 × its BeaconCapacityCost), paid at the cast; a **delay** before it takes effect and what the target does meanwhile; whether the caster is free during the delay.
- **Casting and the caster's orders** (user, 2026-12-07; Q0235): the cast works **like a turret** (Cast source, above): the caster doesn't need to stop or turn to cast while the target is within its CastArc and cast range.
  - **Castable without changing its movement** (the target within the cast range, or a cast with no range such as Transport): it **casts at once and keeps going** with its current orders, as a turret fires on the move (**at once** = as soon as a cast source with a turn rate faces the target: Cast source, above; if the target leaves the cast range before that, the cast becomes an order, as below: user, 2026-12-26, Q0351).
  - **Out of range, or outside a narrower CastArc**: the cast **is an order** and, given without Shift, **replaces the orders** like any order: the caster moves until the target is in range (as an Attack approaches) and turns if it must, casts, then **stands** (no orders left).
  - **A new cast overrides an earlier cast order** (user): if the caster is still on its way to cast on a far target and is given (without Shift) another cast on a unit already in range, it casts the new one at once and the first cast order is **dropped**, so it **stops** (nothing left to do). (Designer reading: as any order given without Shift, the new cast replaces the whole queue in that case; it keeps the orders only when what the caster is doing is not a cast.)
  - With **Shift**, a cast is a queued step (Queueing, below).

### Channel
(user, 2026-11-26; the Disciple's Shroud) Pressed, the caster **keeps an effect going** while its energy **drains gradually**.
- **Parameters**: drain per second; **minimum energy to start**; what the caster can do meanwhile (e.g. can't move).
- **What ends it**: only the caster's **death**, a **cancel** (Stop, or any other order **given without Shift**; casting another of its abilities if its doc says so), or running **out of energy**, or being put in **stasis** (user, 2026-12-07; Q0241; systems/mechanics/stasis.md). **Taking damage doesn't end it.** A Shift-queued order waits and runs when the channel ends (systems/controls/commands.md > Unit Command; Q0171).
- **After it ends** the effect may **linger** for a set time (parameter; e.g. Shroud's cloud, 1.5 s, stays where it was).

### Drain toggle
(user, 2026-11-25/28; the Syndicate Shadebringer) An ability **switched on and off** by the player; while on, it **drains a charge pool** (a "tank", the energy pool's counterpart) and keeps its effect going (e.g. laying a trail).
- **Parameters**: the pool (size, starting full or not, how it refills, e.g. only inside a network with a given service; or the caster's own **energy pool**); drain per second **per toggle on** (several toggles may share one pool), or **by how much is laid** for a trail (the Shadebringer: a refresh every frame plus the distance moved; user, 2026-12-23); minimum charge to switch on.
- **On an energy pool, regeneration goes on** (user, 2026-12-07; Q0240): while a drain toggle is on, the pool still regenerates at its normal rate; the net change is regeneration minus drain.
- **An empty pool switches its toggles off**; they can't be switched on until it has some charge again.
- **Under Suppress** (user, 2026-12-24; Q0337): a suppressed unit **can switch its toggles off** but **can't switch them on**.
- A unit may have **several toggles on at once**, each draining.
- The unit's doc says what else switches them off (e.g. entering a network).

### Queueing
(user, 2026-12-12; Q0252; replaces "Shift-queueable when its doc says so") **Every unit ability is Shift-queueable unless its doc says otherwise**: instant casts, targeted direction, area and unit casts, and channels (examples: Mirage, Q0188; Transport, 2026-12-03; the Psion's four abilities, on cooldowns; Inspire, Suppress, Shroud, Overcharge, Stasis Shield). Shift + the ability (+ its target) adds it as an order step: it is used when its turn comes if there is enough energy or its cooldown is ready (and, for a targeted cast, the target is still valid), paying then; else it is dropped with the refusal feedback. A queued channel runs until it ends, then the next step starts.
- **Not queueable** (stated in their docs): **mode switches and drain toggles** (systems/mechanics/modes.md > Toggle: Weapon Conversion, Riot Shield, the Shadebringer's Sludge and Cover) and the Laser Battery's **Amplify**. **Shift on an ability that isn't queueable uses it at once**, exactly as without Shift (user, 2026-12-12; Q0252; as "holding Shift changes nothing" for mode switches); the unit's queue is untouched.
- **Buildings** have no order queue (e.g. the Shrine's casts): Shift changes nothing (designer reading).
- An ability's doc may add rules for its queued use (e.g. the Psion's Preservation drops the orders behind it; Phase Shift needs its projectile in flight).

## Timed effects (buffs and debuffs)
- **Applied at the moment of casting** (Shrine rule, user, 2026-11-26): units in the area when it is cast receive it for its duration and **keep it** even if they leave; units entering afterward don't get it.
- **Recasting restarts the duration**; an effect **doesn't stack with itself** (Q0118).
- **Different sources combine**: percentage speed effects follow systems/combat.md > AttackSpeed (augmentations add, then buffs multiply).
- **A buff never changes how a unit behaves** (user, 2026-11-27; Q0187/Q0190): e.g. extra sight widens vision only, not target scans (which use the unbuffed acquisition reach: systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle).
- **Buff marks** (user, 2026-11-27; Q0145): a buffed unit shows a small mark beside its HP bar to **every player who sees it**, enemies included.
- **Copies** (Q0188): a copy of a unit (e.g. a Disciple's illusion) gets the original's timed effects for the time each has left.
- **Debuffs** take the same rules (e.g. Suppress: affected units can't make **weapon attacks** and **can't cast abilities** for its duration, and a **channel** in progress **ends** (other running effects carry on) (user, 2026-12-23; was: only abilities that use a weapon); factions/cults/units/prayer_mobile.md > Abilities). Under Suppress (user, 2026-12-24; Q0337): mode switches are still allowed (they aren't casts); drain toggles can be switched **off but not on**; illusions still mirror their parent's Shroud, whether the mirror starts during the Suppress or was already running (Q0341).
- **Services** that apply an effect on leaving (e.g. the Syndicate Null Chamber's exit buff, Insight) give it at the moment the unit leaves, with the full duration; leaving again refreshes it.

## Ground fields
Effects laid **on the ground** for a time: a channelled cloud (Shroud), a trail (sludge, smoke).
- **In it = its centre is in it** (user, 2026-11-26; Q0159/Q0113): an object is in a field when its **centre** is inside (as for Rugged terrain, the Shrine and the First Aid Tent); area damage still goes by overlap.
- **Duration**: each piece lasts a set time, then disappears (parameter); a field can **linger** after its source stops (parameter).
- **Who sees it**: shown to every player over the tiles that are Visible to them (Q0113, for Shroud's cloud).
  - **A field that blocks sight** (smoke; user, 2026-11-29; Q0228): it hides its own tiles, so it is shown over the tiles each player **would see but for the smoke** (inside one of their objects' sight with nothing but smoke in the way). Every player, its owner included, sees the smoke from outside as a haze where their sight ends; smoke out of their sight stays hidden.
- **Who it affects** and how: parameters (e.g. everyone, own units included; not hover or air units).

## Used by (index only)
Energy pools: Cults Disciple, Prayer-mobile, Shrine; Colonists Transporter, Shield Battery, Psion (Disable, Preservation; 2026-12-14). Instant cast: Inspire (Prayer-mobile), Mirage (Disciple). Targeted direction cast: Suppress (Prayer-mobile, CastArc 90°). Targeted area cast: Shrine's two abilities. Targeted unit cast: Transport (Colonists Transporter); Overcharge, Stasis Shield (Colonists Shield Battery); Disable (Colonists Psion, on a cooldown: systems/mechanics/disable.md). Channel: Shroud (Disciple). Drain toggle: Sludge, Cover (Shadebringer). Ground fields: Shroud's cloud, sludge and smoke trails, blight patches (systems/mechanics/blight.md). Timed effects: Inspire, Suppress, Overcharge, Stasis (systems/mechanics/stasis.md), Disable (systems/mechanics/disable.md), Shrine's Perseverance and Empowerment, Null Chamber exit buff.
