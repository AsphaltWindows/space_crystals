//! `attack_behind_friends`'s scenes whose units go for a building beyond their Range, on the inset at 0
//! (`reach_inset/main.rs`): its two AttackMove columns of Peacekeepers here, and `no_room`. The scene is
//! `attack_behind_friends/scene.rs`, which both programs include.

#[path = "../attack_behind_friends/scene.rs"]
mod scene;

mod no_room;

use super::{ScenarioBuilder, one_at_a_time};
use sc_sim::testing::TestSim;
use sc_sim::{DebugCommand, ObjectId, ObjectKind, OrderKind, SimEvent, SpawnAt, Tick, TilePos, Vec2};
use scene::*;

/// The bug: four Peacekeepers attack-move in a column onto a building, and each of them fires, in 16 layouts (how
/// far apart they walk, and which row they come along: straight at the building's east face, or past its corner).
/// Before the fix one of them never fired in 5 of the 16: the last in 3, the third in 2.
///
/// **The bound**, 200 ticks from the order: the last of them walks 450 su to where the first stopped (113 ticks at
/// 4 su), stands behind the row for `JAMMED_TICKS` (12), goes round at most half of it (three Peacekeepers, 40 su
/// each way with the leg out and the leg across: 20 ticks) and aims (4). The rest allows for a second attempt
/// when another unit took the place first. Measured: 135 at most.
#[test]
fn four_peacekeepers_in_a_column_all_fire_on_the_building() {
    // On the inset at 0 (`reach_inset/main.rs`): the way round the unit's own side does not depend on the reach.
    let _one = one_at_a_time();
    assert_all_fire(PK, 4, Formation::Column, false, 200);
}

/// Eight Guards (Range 4: at Range 3 a Peacekeeper's reach, from its centre, leaves one of the late ones without a
/// place in one of the layouts before the building falls) in a column: the row they form is longer than the building's
/// side is in reach of, and the late ones lose the place they went for to a unit that got there first. Such an attempt
/// doesn't count against the leg's three (`stuck::after_move`, rule 3), so each of them gets a place in the end, before
/// the building falls (it stands about 300 ticks under eight Peacekeepers). Measured: 255 ticks at most for an
/// AttackMove, 206 for an Attack.
#[test]
fn eight_peacekeepers_in_a_column_all_fire_on_the_building() {
    // On the inset at 0 (`reach_inset/main.rs`): the way round the unit's own side does not depend on the reach.
    let _one = one_at_a_time();
    assert_eq!(
        not_all_fire(GUARD, 8, Formation::Column, false, 320),
        [(36.0, 100.0, 283), (64.0, 100.0, 302)]
    );
    assert_all_fire(GUARD, 8, Formation::Column, true, 320);
}
