# Task AQ: The acquisition reach (0490, 0491): one radius per unit type, for every target scan

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim` only, and your budget is 110 tool calls, a hard limit.**

## Where things stand
- **The target scans** are in `crates/sim/src/orders/world/scan.rs`:
  - `Scan::Sight` serves the idle, AttackMove and Patrol scans. It measures the type's SightRange from the unit's centre to the target's nearest point, with the ElevationModifier (`World::in_sight_range`), and skips targets inside MinRange.
  - `Scan::Weapon` serves Hold Position: weapon range, edge to edge (`within_range`).
  - `World::pick` bounds its spatial query by each scan's reach.
- **`crates/sim/src/orders/engage.rs`:** `idle` runs the idle scan, and keeps or drops its target; `hold` runs Hold Position's.
- **Today's rule** (0467: every scan measures SightRange from the centre) is tested in `crates/sim/src/orders/tests/scan.rs`.

## The design
- `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`: the **Acquisition reach** paragraph, whole, and the paragraph after it. `> Active during HoldPosition` is unchanged.
- The change entries `artifacts/designer/changes/0490-acquisition-reach.md` and `0491-acquisition-radius-one-circle.md`: their Verification sections, and 0490's rule for dropping a target.
- `core/vision.md > ElevationModifier`, and the two lines on the ElevationModifier in `systems/combat.md` (`grep -n -i elevation`).

## Goal
1. **The reach** is one radius per unit type, measured from the unit's centre to the target's edge. It is the larger of:
   - the type's unbuffed SightRange − 1 GU;
   - its weapon Range + half its Silhouette's shorter side.
   
   Research that changes Range or SightRange changes the radius; no buff does. Find how research changes a type's Range and SightRange, and use the researched, unbuffed values. Prefer computing the radius when needed, from the def and the player's research, so there is no new state to hash or save.
2. **Elevation (Q0204, open):** proceed on option (b). The sight part takes the ElevationModifier. The weapon part takes it for ranged attacks only, not melee, as today's scans do. Mark this `Placeholder (Q0204)`.
3. **Where it applies:** every `Scan::Sight` scan (idle, AttackMove and Patrol; grep its users). Targets inside MinRange are still skipped. A target must still be a ValidTarget that the player sees.
4. **Dropping a target:** an auto-acquired target is dropped when it leaves the reach or is no longer seen, in place of when it leaves SightRange. The IdleLeashDistance (4 GU) is unchanged.
5. **Unchanged:** Hold Position (`Scan::Weapon`), TurretAutonomousScanning (weapon range and arc), the structures' picks (`combat/structures.rs`), and the client.
6. **Perf:** the reach of a unit whose Range exceeds its sight grows, and `World::pick`'s query with it. Measure the scan's cost against master's perf binary, `/home/iv/dev/space_crystals/target/perf/<master's hash>`, with the perf tests named in `docs/architecture/` (`grep -rln movement_perf docs`).
7. **Goldens and the computer players' games will move** (0490: "Goldens and the computer players' games will move").
   - Re-bless each moved golden, and list each one in your report with its reason, in a line.
   - Once your change is done, run the AI games in the background: `cargo test -p sc_ai --release --test ai games::ai_games -- --ignored --nocapture`, with its output in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/aq_ai_games_after.txt`. The Director has put master's results in `aq_ai_games_before.txt`, beside it. Report what changed: pairing, map, winner and time, before and after.

## Tests
- **0491's Verification:**
  - a Gunner (24 su wide, Range = Sight = R) acquires an enemy whose edge is R + 12 su from its centre, and not one just beyond;
  - the radius is the same buffed or unbuffed;
  - for a vehicle longer than it is wide, the weapon part uses half its width.
- **0490's Verification 1–4:**
  - a lone Guard engages at the same distance buffed and unbuffed;
  - a Gunner behind a firing line fires on a second-row enemy within its Range;
  - an idle Artillery Rig fires on an enemy that a Scout spots 12 GU away, inside its Range but beyond its sight;
  - a Militant notices an approaching enemy that nothing else sees once that enemy's edge is within S − 1 GU of its centre, or within the weapon part if that is further.
- **Dropping:** a target that leaves the reach is dropped, and so is one that is no longer seen.
- **Research:** a research that raises Range grows the radius. If no research changes Range or SightRange, say so and skip this test.
- **Elevation:** one test of the placeholder: high ground grows the sight part.
- Update the tests of 0467's rule in `orders/tests/scan.rs` to the new rule.

## Don't
- No client work. Don't change Hold Position, the turret scan, the structures' picks or the leash.
- Don't touch the Prism's thrust (phase A4 may run beside you) or the Laser Battery's attack cycle (A5, after you).
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines, then the goldens' list and the AI games' changes. Then **Handoff** for MQ, at most 4 lines: the reach function and where it is read, and what changed in the AI games.
