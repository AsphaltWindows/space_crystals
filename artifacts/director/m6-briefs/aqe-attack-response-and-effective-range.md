# Task AQe: Idle units respond to being attacked (0499), and the reach's weapon part uses the current effective Range (0497)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim`. Your budget is 90 tool calls, a hard limit.**

## Where things stand
- **The acquisition reach** (phases AQ to AQd2, merged) is `orders::world::scan::Acquisition` (`crates/sim/src/orders/world/scan.rs`).
  - **The rule:** the larger of the unbuffed SightRange − 1 GU and the weapon Range + half the Silhouette's shorter side, from the unit's centre to the target's edge. Elevation applies to each part.
  - **Where it is read:** `World::within` and `gap_within` (`Scan::Sight`), the idle scan (`engage::idle`, `crates/sim/src/orders/engage.rs`, near line 600), the `acquire` scans in `orders/travel.rs`, and `World::pick`.
  - **The drop rule:** an auto-acquired target is dropped when it leaves the reach or is no longer seen. The idle leash, IdleLeashDistance, still ends a chase.
- **Range:**
  - `combat::max_range(attrs, source, target)` (`crates/sim/src/combat/targeting.rs:104`) adds elevation;
  - research is in the attack's attrs;
  - a garrison occupant's attrs get its kind's bonus in `crates/sim/src/combat/occupants.rs`, near line 83 (`OccupantFire::range_bonus`; the Garrison's +1 GU, `defs/cults/structures/garrison.rs`).
- **Attacks** raise `SimEvent::Attacked` (`crates/sim/src/events.rs:50`). Attackers firing from the fog are revealed when they hit (`crates/sim/tests/attack_reveal.rs`).
- **The tests' reach helpers** are in `sc_sim::testing` (`crates/sim/src/testing/reach.rs`): `acquisition_reach`, `acquisition_reach_on` and `at_reach`. Eight scenes run with the inset at 0, in their own program, `crates/sim/tests/reach_inset/`.
- **The golden `syndicate_vs_gdo`** (`crates/sim/tests/golden/syndicate.rs`, `CHARGE`): its four Guards are sent at the Peacekeepers that outrange them by an AttackMove. Without it they stood idle beyond their reach and died without firing back. That case is Q0207, which 0499 answers.

## The design
- `systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle` (new), and `> Active during Idle` (the Acquisition reach, its weapon part).
- `artifacts/designer/changes/0499-idle-units-respond-to-attack.md` and `0497-acquisition-reach-elevation-and-effective-range.md`, each with its Verification section.

## Goal
1. **0499, the attack response.** An idle unit damaged by an enemy its player sees acquires that attacker, wherever it is, even beyond the reach.
   - **The record:** keep the attacker in a new `Object` state from the damage to the unit's next idle scan. Use hash tag 37, saved and hashed only while present.
   - **The scan:** with no current target, the idle scan acquires a recorded attacker that is alive, seen and a ValidTarget for the unit.
   - **What the unit ignores:**
     - an attacker that isn't a ValidTarget for it (an aircraft hitting a ground-only unit);
     - damage while it isn't idle (Hold Position, AttackMove, Patrol and every order are unchanged);
     - a new attacker while it already has an auto-acquired target, which it keeps.
   - **The chase:** it chases within IdleLeashDistance of its IdleOrigin, then returns, as for any auto-acquired target.
     - **The drop rule** must not drop this target at once for being outside the reach. Keep it while it is alive, seen and within the leash. This is the Director's reading of "engages like any auto-acquired target", and the only one under which 0499's Verification 1 holds.
     - **Say so in a comment** citing the design section.
2. **0497, the effective Range.** The reach's weapon part reads the same effective Range as the weapon: research, elevation for ranged attacks, and every range bonus. Then a future range buff moves the reach too.
   - **Garrison occupants:** find whether they acquire through the reach or through the occupant fire's own pick (`combat/occupants.rs`).
   - **0497's Verification 3:** a Militant in a Garrison auto-fires at an enemy at its Range + 1 GU from the Garrison's edge. If the occupant fire already does so, test it and leave the occupant fire as it is.
3. **The goldens:**
   - remove `syndicate_vs_gdo`'s `CHARGE` AttackMove if its Guards now charge by themselves, and re-bless it;
   - re-bless every other golden the response moves, each with a one-line reason;
   - never weaken a check;
   - the golden count doesn't change: 38 on master. Phase A5, running beside you, adds `syndicate_relay` and re-blesses `syndicate_lasers`; a golden you both move is re-blessed by the Director when he merges the second.

## Tests
- **0499's Verification:**
  - idle Guards shot by Peacekeepers from 290 su charge them, chasing up to 4 GU from where they stood;
  - if the Peacekeepers stay out of reach after that, the Guards return;
  - idle ground-only infantry bombed from the air don't move.
- **And:**
  - a unit with an auto-acquired target keeps it when another enemy hits it;
  - a unit on Hold Position, or attack-moving, doesn't respond this way;
  - the record is gone after the scan.
- **0497's Verification 3** (the Garrison occupant), and 4: a Null Chamber sight buff leaves the engagement distance unchanged (`crates/sim/tests/null_chamber/buff.rs` may already cover it).
- **By 60% of your budget, run the full gate:**
  - fmt;
  - clippy with `-D warnings`;
  - `cargo test --workspace --no-fail-fast` to the end;
  - the seed sweep.

## Don't
- Don't change the reach's rule beyond the effective Range.
- Don't change Hold Position, AttackMove or Patrol.
- No client work.
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines:
- where the record lives, and when it is cleared;
- how the drop rule spares the attacker;
- what the effective Range is now, and the occupants' path;
- the tests;
- the goldens re-blessed, each with its reason.
