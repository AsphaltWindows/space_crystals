# Mechanic: Stasis

(Mechanics doc, 2026-12-11: moved out of the Colonists Shield Battery's Stasis Shield (factions/colonists/units/shield_battery.md), no rule changed in the move, so a second source (the Colonists Psion's Preserve) can use it. Defined independently of any unit.)

A unit **in stasis** is frozen in time for a set duration: it can't act and **nothing can affect it**. What puts a unit in stasis, which units it may target and for how long is the source's doc (Used by, below).

## Rules
- **Units only**, never buildings (user, 2026-12-06).
- It **can't move, turn, attack or use abilities**, and **takes no damage** (single-target or area).
- **Nothing can affect it** (user, 2026-12-07; Q0242), good or bad: besides damage, **no healing or repair** reaches it (a healing area skips it; a repairer's work lands and does nothing, costs nothing, and its repair order stays on, so it repairs once stasis ends: systems/mechanics/hp_restoration.md), and (designer reading, from the user's "nothing can affect the unit") **no new buffs or debuffs** are applied to it (e.g. Inspire, Suppress, Overcharge, Disable, another stasis), nor any other effect (being crushed, transported or loaded: below). A **targeted cast** on a unit in stasis is refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command) and costs nothing; a Shift-queued one whose target is in stasis when its turn comes is dropped likewise. The stated exception: stasis itself breaks a channel (below).
- It **can still be targeted by attacks** (user, 2026-12-06): attacks on it land and **do nothing**. So enemies may waste fire on an own unit in stasis, and an enemy in stasis may draw an army's fire (as its targeting picks it).
- **Frozen in time** (user, 2026-12-06): no HP or Shield regeneration; its **timed effects pause** and resume afterwards with the time they had left; any attack sequence or ability under way, transformation or production progress stops where it is and resumes after (designer reading, from "frozen in time"). Its **ability cooldowns pause** too (designer reading, 2026-12-11; systems/mechanics/ability_cooldowns.md).
- **Effects it has on others keep going** unless a rule below says otherwise: e.g. a **Disable** it cast holds through its stasis (user, 2026-12-11; systems/mechanics/disable.md).
- **Orders**: its current orders resume when stasis ends; orders given to it during stasis are held and carried out after (designer reading). **Exception: the Psion's Preserve** clears the Psion's orders when it goes off (user, 2026-12-12; factions/colonists/units/psion.md > Preserve).
- **Can't be moved by anything**: a **Transport** aimed at it is refused (user, 2026-12-06), and it can't be loaded into a carrier (designer reading). It is an obstacle to other units, as an idle vehicle (doesn't yield).
- **No early release** (user, 2026-12-06): it always runs its full duration.
- **No stacking**: a unit already in stasis can't be put in stasis again (user, 2026-12-06; replaces the designer reading "recast restarts the duration").
- **Energy in stasis** (user, 2026-12-07; Q0234): a unit's energy **doesn't regenerate**. A **drain toggle** that is on **stays on but is paused**: no drain and no effect on others until stasis ends, then it resumes.
- **Passive auras stop** (user, 2026-12-12): an aura the unit gives off (e.g. a Shield Battery's passive Regeneration Field) gives nothing while it is in stasis and resumes when stasis ends. Unlike an effect already placed on another unit (a Disable it cast), an aura is produced continuously by the frozen unit.
- **Stasis on a unit being transported** (in a Transport's delay) is **refused** (user, 2026-12-07; Q0234), as a Transport aimed at a unit in stasis is.
- **A Transporter put in stasis during a Transport's delay** (user, 2026-12-07; Q0234): the unit being transported **still arrives at the end of its delay**, at the frozen Transporter's position; the delay belongs to the transported unit. The Transporter can't cast anything while in stasis.
- **Stasis breaks a channel** (user, 2026-12-07; Q0241): a unit channelling (e.g. a Cults Disciple's Shroud) **ends its channel** when put in stasis, as a cancel would; nothing resumes after (an exception to "frozen in time"). Its effect ends as at any channel's end (Shroud's cloud lingers 1.5 s where it was, then vanishes and releases its buffer). The owner must start the channel again after the stasis.
- **A Syndicate Prism in stasis** (user, 2026-12-07; Q0243) reflects nothing: frozen as the relay's target Prism, the relay is cancelled; frozen as a link, the relay reroutes around it if it can, else it is cancelled (factions/syndicate/units/laser_battery.md > Relay).
- **Not crushed** (user, 2026-12-07; Q0234): Light Infantry in stasis takes no damage, so a crushing vehicle doesn't kill it; it **blocks** like an idle vehicle (systems/units.md > Crushing).
- An aircraft in stasis stays where it is in the air (a glider included) (designer reading).
- **Look**: a visible stasis shell round the unit, seen by every player who sees it (designer reading).

## Used by (index only)
Colonists Shield Battery's **Stasis Shield** (one unit, own or enemy; factions/colonists/units/shield_battery.md); Colonists Psion's **Preserve** (on itself; factions/colonists/units/psion.md).
