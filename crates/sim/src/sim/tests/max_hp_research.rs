//! A technology raising its player's units' MaxHP (`Effect::MaxHp`; `factions/cults/structures/scrap_hangar.md >
//! Reliable Frames`): a damaged unit of the kind gains as much HP as MaxHP at its completion (`Sim::give_tech`;
//! `factions/cults/augmentation.md > Increments`), the damage kept.

use crate::defs::{ObjectKind, Tech};
use crate::ids::{ObjectId, PlayerId};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const OURS: ObjectId = ObjectId(1);
const THEIRS: ObjectId = ObjectId(2);

fn hp(t: &TestSim, id: ObjectId) -> (Option<f32>, Option<f32>) {
    let o = t.sim().object(id).expect("the unit");
    (o.hp, o.max_hp_with(t.sim().research()))
}

/// A Pilgrim at 300/600 goes to 500/800 as Reliable Frames completes; another player's at 300/600 stays so.
#[test]
fn a_damaged_pilgrim_gains_as_much_hp_as_max_hp() {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let point = |x, y| SpawnAt::Point(TilePos::new(x, y).center());
    let mut t: TestSim = ScenarioBuilder::new(&vec![".".repeat(30); 22].join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Pilgrim, Some(P1), point(4, 4))
        .spawn(ObjectKind::Pilgrim, Some(P2), point(20, 16))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 18))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 2))
        .start();
    t.without_auto_targeting();
    t.step();
    for id in [OURS, THEIRS] {
        t.sim_mut().objects.get_mut(&id).expect("a Pilgrim").hp = Some(300.0);
    }
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::ReliableFrames);
    while t.sim().tick() < tick {
        assert_eq!(hp(&t, OURS), (Some(300.0), Some(600.0)));
        t.step();
    }
    assert_eq!(hp(&t, OURS), (Some(500.0), Some(800.0)));
    assert_eq!(hp(&t, THEIRS), (Some(300.0), Some(600.0)));
}
