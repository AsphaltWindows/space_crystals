//! Attackers blocked by their own side (`systems/controls/command_behaviors.md > AttackingObject > Blocked by its own
//! side`; `docs/movement.md > 6.5`, rule 2). In two test programs:
//! - here, **the way round** (`movement::round`): a unit behind its owner's units that stand firing
//!   gets into range, by `systems/units.md > UnitCollision > Ground Collision` (moving units must pathfind around
//!   occupied space), for a unit that approaches the target of its attack (`systems/controls/command_behaviors.md >
//!   AttackingObject`, `systems/controls/command_behaviors.md > AttackMovingToLocation`);
//! - `no_room`, **no way round**: the Failure rule, with no indefinite wait behind the blockers, in the `reach_inset`
//!   program.
//!
//! The bug (`docs/playtest/m3.md`): of four Peacekeepers that attack-moved in a column onto a building, the last
//! could stay behind the other three and never fire. The three stopped side by side, each in the tick its attack
//! reached the building, so a fraction of a step out of line; the fourth, queueing behind them, stepped to and fro
//! in the pocket between two of them for as long as the building stood.

mod scene;

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{DebugCommand, ObjectId, OrderKind, SpawnAt, Vec2};
use scene::*;

/// Four Peacekeepers in a column under an explicit Attack: the first three are in range where they stand, and the
/// fourth, behind them, goes round. Measured: 52 ticks at most.
#[test]
fn four_peacekeepers_in_a_column_all_fire_under_an_attack_order() {
    assert_all_fire(PK, 4, Formation::Column, true, 120);
}

/// Guards in a column under an Attack: a Guard's range is measured from its centre (192 su), so the row each stops in
/// is as long as the Guards are wide. Four: the first two fire in 5 and 14 ticks, and in none of the 12 layouts (how
/// far apart they walk, and their row) does one of the other two miss its shot before 220 ticks end. Eight: in 6 of the
/// 12 one of the six behind the first two has not fired when the building falls (by tick 320); never more than one, and
/// each of the other seven fires.
#[test]
fn under_an_attack_at_most_one_guard_in_a_column_is_left_without_a_shot() {
    let mut left_out = [0, 0];
    for (i, (n, bound)) in [(4, 220), (8, 320)].into_iter().enumerate() {
        for spacing in [36.0, 40.0, 64.0] {
            for y in [288.0, 250.0, 200.0, 100.0] {
                let t = assault(GUARD, n, Formation::Column, spacing, y, true, bound);
                let shots = first_shots(&t, n);
                let none = shots.iter().filter(|s| s.is_none()).count();
                assert!(none <= 1, "{n} Guards, spacing {spacing}, y {y}: first shots {shots:?}");
                assert!(shots[0].is_some() && shots[1].is_some());
                left_out[i] += none;
            }
        }
    }
    assert_eq!(left_out, [0, 6]);
}

/// Four Guards in a column on an AttackMove, 40 su apart along y 100: the third is left behind the first, second and
/// fourth, which stop at 192 su from their centres, and is still going round for the building's reach when the 220
/// ticks end (the other 11 layouts all fire). It has not given its order up. Not a bound: a Guard's reach, from its
/// centre, ends short of the spots its friends leave, and there is no room nearer.
#[test]
fn the_third_of_four_guards_in_a_column_is_still_going_round_after_220_ticks() {
    assert_eq!(
        not_all_fire(GUARD, 4, Formation::Column, false, 220),
        [(40.0, 100.0, 220)]
    );
    let t = assault(GUARD, 4, Formation::Column, 40.0, 100.0, false, 220);
    let third = t.sim().object(id(FIRST + 2)).unwrap();
    assert!(!third.orders.as_ref().unwrap().is_idle());
    assert_eq!(first_shots(&t, 4)[2], None);
}

/// A line of units has nobody in its way, and fires as it comes into range: the detour is no part of it.
#[test]
fn a_line_of_units_fires_as_it_arrives() {
    for (kind, bound) in [(PK, 100), (GUARD, 180)] {
        assert_all_fire(kind, 4, Formation::Line, false, bound);
        assert_all_fire(kind, 8, Formation::Line, false, bound + 80);
    }
    assert_all_fire(PK, 8, Formation::Line, true, 60);
}

/// Eight Guards in a line (36 su apart) under an Attack: the range is measured from a Guard's centre (192 su), so each
/// stops and fires from 185 to 190 su off. The fifth is left behind its neighbours, which stop first, in a slot as wide
/// as a Guard; it goes round the line's north end, far outside the 3 grid units from the target within which a blocked
/// unit counts as arrived (`systems/controls/command_behaviors.md > AttackingObject`,
/// `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`). It is moving, not blocked: at
/// tick 100 it still has its Attack (no give-up and re-acquire loop), and it never fires before the building falls. The
/// other seven fire within 60 ticks.
#[test]
fn the_fifth_of_eight_guards_in_a_line_goes_round_and_keeps_its_attack() {
    for y in [288.0, 250.0, 200.0, 100.0] {
        let t = assault(GUARD, 8, Formation::Line, 36.0, y, true, 100);
        let shots = first_shots(&t, 8);
        for (i, shot) in shots.iter().enumerate() {
            assert_eq!(shot.is_none(), i == 4, "y {y}: first shots {shots:?}");
        }
        let fifth = t.sim().object(id(FIRST + 4)).unwrap();
        assert!(
            !fifth.orders.as_ref().unwrap().is_idle(),
            "y {y}: the fifth gave up its order"
        );
    }
}

/// A unit as the target (a Guard that doesn't fight back, 85 HP): four Peacekeepers in a column kill it within a
/// few volleys, and until then none of them fails its move or loses its order.
#[test]
fn a_column_on_a_unit_keeps_its_orders_until_the_target_falls() {
    for attack in [false, true] {
        let row = ".".repeat(40);
        let map = vec![row; 12].join("\n");
        let mut builder = ScenarioBuilder::new(&map).spawn(GUARD, Some(P1), SpawnAt::Point(gu(17.5, 4.5)));
        let x = if attack { 22.0 } else { 26.0 };
        for i in 0..4 {
            builder = builder.spawn(
                PK,
                Some(P2),
                SpawnAt::Point(gu(x, 4.5) + Vec2::new(36.0 * i as f32, 0.0)),
            );
        }
        let mut t = builder.start();
        let units: Vec<ObjectId> = (2..6).map(id).collect();
        let order = if attack {
            OrderKind::Attack(id(1))
        } else {
            OrderKind::AttackMove(gu(17.5, 4.5))
        };
        // The Guard only stands there: nobody acquires anything by itself until the attackers are ordered.
        t.debug_at(1, DebugCommand::SetAutoTargeting { on: false });
        t.order_at(2, P2, &units, order, false);
        t.debug_at(3, DebugCommand::SetAutoTargeting { on: !attack });
        while t.sim().object(id(1)).is_some() {
            assert!(t.sim().tick() < 400, "the Guard still stands\n{}", t.ascii(None));
            t.step();
            if t.sim().tick() > 2 && t.sim().object(id(1)).is_some() {
                for unit in 2..6 {
                    let orders = t.sim().object(id(unit)).unwrap().orders.as_ref().unwrap();
                    assert!(!orders.is_idle(), "#{unit} gave up in tick {}", t.sim().tick());
                }
            }
        }
        assert_eq!(move_failures(&t), 0);
    }
}
