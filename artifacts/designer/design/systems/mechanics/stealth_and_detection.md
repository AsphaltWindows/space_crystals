# Mechanic: Stealth and Detection

(Mechanics doc, 2026-12-03; user. Defined independently of any unit or faction. First detector and first permanently invisible unit: the Colonists Observer.)

Some objects are **hidden** from enemies; **detectors** reveal them. An object's doc says whether (and when) it is hidden, and whether it is a detector, with its parameters.

## Hidden
(user, 2026-12-03) **Hidden and invisible are the same thing.** A hidden object is one that **enemies can't target**, and can't see except as a refraction (invisible units only; below), even inside their sight. It covers both:
- **Invisible units** (e.g. the Colonists Observer, always invisible);
- **Underground objects** (e.g. GDO Twister mines; Syndicate expansions and lowered Laser Turrets; a DrillUnit underground, such as the Syndicate Subterranean Transport; one that has **started surfacing** is no longer hidden: Q0251).

Rules (designer proposal, confirmed by the user, 2026-12-03):
- **Its owner always sees it**, drawn as an **outline** (as the burrowed Subterranean Transport: factions/syndicate/units/subterranean_transport.md).
- **Area damage still hits it** (user, 2026-11-25; Q0071): an AoE that overlaps it damages it like any object in the area, whether revealed or not.
- It doesn't appear for players who can't see it, on the map or the minimap (systems/controls/hud.md > Minimap), **except the refraction of invisible units** (below).
- When it is hidden is the object's own rule (always; only while underground; only while lowered; etc.).

### Invisible units show as a refraction
(user, 2026-12-07; the user's reference: StarCraft's cloaked units, as distinct from its burrowed ones) An undetected **invisible unit** appears to enemies as a **refraction**: a faint blur or distortion in the shape of the unit, drawn on the main map **wherever the enemy has vision of it**, **moving or still**. An attentive player can spot it; that is the counterplay to invisibility short of a detector.
- The refraction **can't be selected or targeted** (designer reading, from the reference): no click, box or target command picks it up; only detection makes the unit targetable.
- **Not on the minimap** (designer reading, from the reference).
- **Underground objects show nothing** (designer reading, from the reference: buried things are fully unseen): mines, Syndicate expansions, lowered Laser Turrets and burrowed DrillUnits stay completely invisible until detected.
- Once detected, the unit is drawn normally (Detection, below).

## Detection
(user, 2026-12-03) **Detection reveals hidden enemy objects.**
- A **detector** has a **DetectionRadius**, measured like sight: from the detector's **centre** to the hidden object's **edge** (core/vision.md).
- **Revealed**: a hidden enemy object inside an enemy detector's DetectionRadius becomes **visible and targetable** to the **detector's owner** (and to anyone who shares that player's vision; designer reading) for as long as it stays inside.
- **Leaving the radius** hides it again: it can no longer be seen or targeted, and a unit attacking it loses its target (as for a target leaving vision: systems/controls/command_behaviors.md > AttackingObject > Target lost from vision). It is hidden **at once** on leaving (designer reading; no fog delay).
- A detector's DetectionRadius is a parameter of its doc (the Observer's is slightly shorter than its sight, so whatever it reveals is also in its sight).

## Not yet designed
- **Detectors of the other factions** (user, 2026-12-03: to be discussed later). Decided so far (user, 2026-12-13): GDO **Missile Turret** and **Radar Station Scan**; Colonists **Skysling**; Syndicate **Prism** satellites; Cults **Garrison** and **Bastion** (always, occupied or not). The Syndicate Null Chamber's exit buff makes its units detectors for the buff's duration (DetectionRadius 4, placeholder; factions/syndicate/structures/null_chamber.md). **Every faction now has detectors** (2026-12-13).
- **Hidden attackers**: for **Refract** (systems/mechanics/refract.md; user, 2026-12-14): the unit may fire, but **firing ends its invisibility**. Otherwise no hidden object can attack while hidden today (a lowered Laser Turret rises first; a DrillUnit can't fire underground; the Observer is unarmed). Rule for one that could: TBD (core/vision.md > Attacks from outside vision).

## Used by (index only)
Hidden: Colonists Observer (always); Syndicate Assault Bike, Shadebringer, Phantom and Specter (Refract, for its duration); GDO Twister mines; Syndicate expansions, lowered Laser Turrets; DrillUnits underground (Syndicate Subterranean Transport). Detector: Colonists Observer, Skysling; GDO Missile Turret, Radar Station Scan (the scanned area, for its duration); Syndicate Prism, Null Chamber exit buff (for its duration); Cults Garrison, Bastion.
