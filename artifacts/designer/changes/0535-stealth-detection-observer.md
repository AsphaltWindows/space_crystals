# 0535 — Stealth and detection mechanic; the Observer (always invisible detector)

- **Date**: 2026-12-03T12:40:00-05:00
- **Answers**: —
- **Docs**:
  - `systems/mechanics/stealth_and_detection.md` (new)
  - `factions/colonists/units/observer.md` (stealth, detection, placeholder stats)
  - `factions/colonists/structures/robo_portal.md > Produces` (Observer cost)
  - Cross-references to the new mechanic: `core/vision.md > Attacks from outside vision`, `systems/units.md > DrillUnit`, `systems/mechanics/spawned_objects.md > Deployed object`, `factions/gdo/units/twister.md`, `factions/syndicate/units/subterranean_transport.md`, `factions/syndicate/structures/null_chamber.md`
  - `design/README.md` (index)

## What changed and why
**Stealth and detection** (user, 2026-12-03), a shared rule for every faction:
- **Hidden and invisible are the same thing**: invisible units and underground objects (Twister mines, Syndicate expansions and lowered Laser Turrets, DrillUnits underground) are all "hidden": enemies can't see or target them, even inside their sight.
- **Detection reveals hidden enemy objects**: inside an enemy detector's **DetectionRadius** (centre of detector to edge of object, like sight) a hidden object is **visible and targetable** to the detector's owner (and anyone sharing that player's vision: designer reading) for as long as it stays inside. Leaving the radius hides it again at once (designer reading: no fog delay), and attackers lose it as a target lost from vision.
- Owners see their own hidden objects as outlines; area damage still hits hidden objects (unchanged, Q0071).

**Observer** (Colonists, Robo Portal, needs a Relay Array): **always invisible** (user; no upkeep or condition) and a **detector** whose DetectionRadius is **slightly shorter than its sight** (user). Unarmed.
- Placeholders: HoverCraft, 32x32 su, SeparationRadius 40, 40 HP + 20 shields, armor 0/0, **SightRange 11, DetectionRadius 10**, thrust 0.5 / omni 0.2 / drag 0.1 (top speed 7), TurnRate 15°/frame, BeaconCapacityCost 1; 75 SC, 320 frames; Robo Portal W; panel without attack commands.

## Implementation impact
- New: a hidden flag on objects (always, or by state: underground, lowered), and detectors with a DetectionRadius. Rendering and targeting must exclude hidden enemy objects unless revealed by one of the viewer's detectors. This applies the existing "hidden" wording of the Twister mines, Syndicate expansions, lowered Laser Turrets and burrowed Subterranean Transport, which until now had no way to be revealed.
- Still TBD: detectors for GDO, Syndicate and Cults (to be designed with the user); the Null Chamber exit buff's detection radius and duration; rules for a hidden attacker (none exists).

## Verification
- Build a Relay Array, then an Observer at the Robo Portal (W, 75 SC, 20 s, 1 Beacon Capacity).
- As the enemy, the Observer is not drawn and can't be selected or targeted, even when it is inside your units' sight; area damage centred on it still hurts it.
- Its owner sees it as an outline.
- Fly the Observer over a hidden Twister mine or a Syndicate expansion: once the object is within 10 grid units (centre to edge) it appears for the Colonists player, who can attack it; when the Observer moves away, it disappears again and attackers lose it.
