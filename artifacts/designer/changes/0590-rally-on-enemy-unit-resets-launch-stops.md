# 0590 — A rally on an enemy unit resets when it dies or leaves sight; a launch at a lost target stops

- **Date**: 2026-12-13T09:40:00Z
- **Answers**: Q0254 (revises part 2 of 0589)
- **Docs**: `systems/controls/interface.md > Rally points on enemy objects` (rewritten); `factions/colonists/units/carrier.md > Launch Talons`

## What changed and why
The user revisited the last-seen rule:
- **A rally point on an enemy unit is reset** (RallyPoint = None) when that unit **dies or leaves the owner's sight**. This replaces the rule that turned it into a ground rally at the last-seen position. Rationale: a last-seen point goes stale and sends new units where nothing may be any more. No information leaks: a unit dying in the fog had already left sight, so the reset happened when it vanished from view.
- **A rally on an enemy structure is kept** as before. It stays on the remembered structure in the fog, since structures don't move.
- **Launch Talons on an enemy lost mid-stream: the launch stops.** The Talons not yet out stay aboard, still repaired and charged, and Charged ones keep the charge. This replaces 0589's "attack-move to the last-seen position". Talons already out keep their Attack order and its usual rules.

## Implementation impact
- **Rally rule:** on an enemy unit's death or loss of sight, set RallyPoint = None. New units produced after that get no command. Enemy structure rallies are unchanged.
- **Carrier launch:** on losing the target, cancel the remaining launches; the passengers stay aboard. 0589's part 1 (snapshot at the press) still stands.

## Verification
- Rally a Barracks on a visible enemy unit, then let it leave sight. The rally marker disappears; the next unit comes out with no order.
- Rally on an enemy building, then lose sight of it. The rally stays on the remembered building.
- Launch Talons on an enemy that dies after two Talons are out. The launch stops, the other four stay aboard, and the passenger pips still show them (Charged state kept).
