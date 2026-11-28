//! Attackers blocked by their own side (`systems/controls/command_behaviors.md > AttackingObject > Blocked by its own
//! side`, design change 0223; `docs/movement.md > 6.5`, rule 2). In two test programs:
//! - here, **the way round** (slice M3-G2, `movement::round`): a unit behind its owner's units that stand firing
//!   gets into range, by `systems/units.md > UnitCollision > Ground Collision`, "Moving units must pathfind around
//!   occupied space", for a unit that approaches the target of its attack (`systems/controls/command_behaviors.md >
//!   AttackingObject`, `systems/controls/command_behaviors.md > AttackMovingToLocation`);
//! - `no_room`, **no way round** (slice M3-G3, design change 0223, answering question Q0057): the Failure rule, with
//!   no indefinite wait behind the blockers, and 0223's Verification, in the `reach_inset` program.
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

/// Guards are half as wide again and reach a grid unit less far, so their row is longer and nearer. Four in a
/// column, and eight under an Attack. (Of eight Guards on an AttackMove the last one is still on its way round the
/// row's far end when the building falls, in 1 of 12 layouts: there is no room nearer.) Measured: 143 and 188
/// ticks at most.
#[test]
fn guards_in_a_column_all_fire_on_the_building() {
    assert_all_fire(GUARD, 4, Formation::Column, false, 220);
    assert_all_fire(GUARD, 4, Formation::Column, true, 220);
    // Eight Guards under an Attack: all eight fire in each of the 12 layouts, going round the row by a whole width at
    // a time (`docs/movement.md > 6.3`).
    assert_all_fire(GUARD, 8, Formation::Column, true, 320);
}

/// A line of units has nobody in its way, and fires as it comes into range: the detour is no part of it.
#[test]
fn a_line_of_units_fires_as_it_arrives() {
    for (kind, bound) in [(PK, 100), (GUARD, 180)] {
        assert_all_fire(kind, 4, Formation::Line, false, bound);
        assert_all_fire(kind, 8, Formation::Line, false, bound + 80);
        assert_all_fire(kind, 8, Formation::Line, true, 60);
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
