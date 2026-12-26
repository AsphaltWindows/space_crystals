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
    assert_all_fire(PK, 4, Formation::Column, true, 240);
}

/// Guards in a column under an Attack: a Guard's range is measured from its centre (256 su), so the row each stops in
/// is as long as the Guards are wide. Four: the first two fire in 5 ticks, and in none of the 12 layouts (how far apart
/// they walk, and their row) does one of the other two miss its shot before 220 ticks end (the last fires by tick 55,
/// as measured). Eight: in each of the 12 every one fires before the building falls (by tick 231), the last by tick
/// 207: at Range 4 a Guard's reach covers the spots its friends leave, where at Range 3 one of the six behind the
/// first two could be left without a shot.
#[test]
fn under_an_attack_at_most_one_guard_in_a_column_is_left_without_a_shot() {
    let mut left_out = Vec::new();
    for (n, bound) in [(4, 440), (8, 640)] {
        for spacing in [41.0, 45.0, 64.0] {
            for y in [288.0, 250.0, 200.0, 100.0] {
                let t = assault(GUARD, n, Formation::Column, spacing, y, true, bound);
                let shots = first_shots(&t, n);
                let none = shots.iter().filter(|s| s.is_none()).count();
                assert!(none <= 1, "{n} Guards, spacing {spacing}, y {y}: first shots {shots:?}");
                assert!(shots[0].is_some() && shots[1].is_some());
                if none > 0 {
                    left_out.push((n, spacing, y, shots));
                }
            }
        }
    }
    assert!(left_out.is_empty(), "{left_out:?}");
}

/// Four Guards in a column on an AttackMove: a Guard's reach, from its centre (Range 4, 256 su), covers the spots its
/// friends leave, and in each of the 12 layouts every one fires, the last by tick 158 as measured.
#[test]
fn four_guards_in_a_column_on_an_attack_move_all_fire() {
    assert_all_fire(GUARD, 4, Formation::Column, false, 440);
}

/// A line of units on an AttackMove has nobody in its way, and fires as it comes into range: the detour is no part of
/// it. Under an Attack the line closes up on the building's face, and the third and the fourth of eight Peacekeepers
/// go round (below). The bounds are measures: on an AttackMove 280 ticks for four Peacekeepers (Range 3), 360 for
/// four Guards (Range 4), the same and 160 more for eight; under an Attack, 240 ticks for eight Peacekeepers.
#[test]
fn a_line_of_units_fires_as_it_arrives() {
    for (kind, bound) in [(PK, 280), (GUARD, 360)] {
        assert_all_fire(kind, 4, Formation::Line, false, bound);
        assert_all_fire(kind, 8, Formation::Line, false, bound + 160);
    }
    assert_all_fire(PK, 8, Formation::Line, true, 240);
}

/// Eight Peacekeepers in a line (as far apart as one is wide) under an Attack: the range is measured from a
/// Peacekeeper's centre (192 su). Their paths end at the middle of the building's east face, the point nearest its
/// centre on their side (`docs/movement.md > 5.6`, Object goals), so the line closes up as it goes. Five stop in range
/// and fire within 27 ticks, and the sixth, round the south end of those, in tick 63. The third and the fourth find no
/// spot in range: in tick 60 the third stands 22 su out of range, its line to the building's centre crossing the
/// face aslant (3 su to the nearest point), behind two that fire, whose centres are 53 su apart, less than two
/// Peacekeepers' widths. Both are outside the 3 grid units from the target
/// within which a blocked unit counts as arrived (`systems/controls/command_behaviors.md > AttackingObject`,
/// `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`), so they go round the line's
/// south end. They are moving, not blocked: at tick 70 both still have their Attack (no give-up and re-acquire loop),
/// and they fire in ticks 111 (the fourth) and 146 (the third), as measured.
#[test]
fn the_third_and_fourth_of_eight_peacekeepers_in_a_line_go_round_and_keep_their_attack() {
    let t = assault(PK, 8, Formation::Line, 27.0, 288.0, true, 70);
    let shots = first_shots(&t, 8);
    for (i, shot) in shots.iter().enumerate() {
        assert_eq!(shot.is_none(), i == 2 || i == 3, "first shots {shots:?}");
        assert!(shot.is_none_or(|tick| tick <= 63), "first shots {shots:?}");
    }
    for n in [2, 3] {
        let unit = t.sim().object(id(FIRST + n)).unwrap();
        assert!(
            !unit.orders.as_ref().unwrap().is_idle(),
            "#{} gave up its order",
            FIRST + n
        );
    }
    let t = assault(PK, 8, Formation::Line, 27.0, 288.0, true, 160);
    let shots = first_shots(&t, 8);
    assert_eq!((shots[2], shots[3]), (Some(146), Some(111)), "first shots {shots:?}");
    let eighth = t.sim().object(id(FIRST + 7)).unwrap().pos;
    for n in [2, 3] {
        let at = t.sim().object(id(FIRST + n)).unwrap().pos;
        assert!(
            at.y >= eighth.y + 27.0,
            "#{} round the line's south end: {at}, the eighth at {eighth}",
            FIRST + n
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
            assert!(t.sim().tick() < 800, "the Guard still stands\n{}", t.ascii(None));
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
