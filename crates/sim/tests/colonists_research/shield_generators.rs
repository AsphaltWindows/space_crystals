//! The Colonists' Shield Generators (`factions/colonists/structures/fusion_core.md > Research`, its Shield Generators
//! line; `systems/combat.md > ShieldRegenRate`): +1 Shield a second per level for every object of the researcher's that
//! has Shields, units and buildings alike, with a Regeneration Field's bonus on top; the other player's objects and
//! every MaxShields unchanged. The techs are granted (`TestSim::grant_at`): their research is the other tests'.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, SpawnAt, TICKS_PER_SECOND, Tech, TilePos, Vec2};

use ObjectKind::{Guard, RifleLegionnaire, RoboPortal, ShieldBattery};

use super::{P1, P2};

/// Player 1's Robo Portal (1), Rifle Legionnaire (2), and a second Rifle Legionnaire (3) beside its Shield Battery (4);
/// player 2's Robo Portal (5) and Rifle Legionnaire (6); then the Guards (7 to 11) that shoot each target down.
const PORTAL: ObjectId = ObjectId(1);
const RIFLE: ObjectId = ObjectId(2);
const FIELDED: ObjectId = ObjectId(3);
const FOE_PORTAL: ObjectId = ObjectId(5);
const FOE_RIFLE: ObjectId = ObjectId(6);
const TARGETS: [ObjectId; 5] = [PORTAL, RIFLE, FIELDED, FOE_PORTAL, FOE_RIFLE];

fn at(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// The scenario above, both players Colonists, auto-targeting off.
fn game() -> TestSim {
    let map = vec![".".repeat(60); 30].join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(2, 3))) // 1
        .spawn(RifleLegionnaire, Some(P1), at(900.0, 320.0)) // 2
        .spawn(RifleLegionnaire, Some(P1), at(1500.0, 1400.0)) // 3
        .spawn(ShieldBattery, Some(P1), at(1500.0, 1500.0)) // 4
        .spawn(RoboPortal, Some(P2), SpawnAt::Tile(TilePos::new(2, 12))) // 5
        .spawn(RifleLegionnaire, Some(P2), at(900.0, 1000.0)) // 6
        .spawn(Guard, Some(P2), at(500.0, 320.0)) // 7: on 1
        .spawn(Guard, Some(P2), at(1100.0, 320.0)) // 8: on 2
        .spawn(Guard, Some(P2), at(1700.0, 1400.0)) // 9: on 3
        .spawn(Guard, Some(P1), at(500.0, 1000.0)) // 10: on 5
        .spawn(Guard, Some(P1), at(1100.0, 1000.0)) // 11: on 6
        .start();
    t.without_auto_targeting();
    t
}

fn shields(t: &TestSim, id: ObjectId) -> f32 {
    t.sim().object(id).and_then(|o| o.shields).expect("alive, with Shields")
}

/// With `level` levels of Shield Generators granted to player 1 (on the map from the start, so the objects already
/// there gain it), every target shot down to a few Shields by a Guard that is then removed: what each regains over the
/// next half second (so that none reaches its maximum), as a second's, in [`TARGETS`] order.
fn regained(level: usize) -> [f32; 5] {
    let mut t = game();
    let techs = [
        Tech::ShieldGeneratorsL1,
        Tech::ShieldGeneratorsL2,
        Tech::ShieldGeneratorsL3,
    ];
    for tech in techs.into_iter().take(level) {
        t.grant_at(2, P1, tech);
    }
    let orders = [
        (P2, 7, PORTAL),
        (P2, 8, RIFLE),
        (P2, 9, FIELDED),
        (P1, 10, FOE_PORTAL),
        (P1, 11, FOE_RIFLE),
    ];
    for (owner, guard, target) in orders {
        t.order_at(3, owner, &[ObjectId(guard)], OrderKind::Attack(target), false);
    }
    t.run_until(3);
    while TARGETS.iter().any(|&id| shields(&t, id) > 3.0) {
        assert!(t.sim().tick() < 600, "the Guards shoot every target down");
        t.step();
    }
    let tick = t.sim().tick() + 1;
    for guard in 7..=11 {
        t.debug_at(tick, DebugCommand::Remove { id: ObjectId(guard) });
    }
    t.run_until(tick);
    let before = TARGETS.map(|id| shields(&t, id));
    t.run(TICKS_PER_SECOND / 2);
    let after = TARGETS.map(|id| shields(&t, id));
    // MaxShields stay the defs'.
    assert_eq!(t.sim().object(PORTAL).unwrap().max_shields(), Some(20.0));
    assert_eq!(t.sim().object(RIFLE).unwrap().max_shields(), Some(10.0));
    std::array::from_fn(|i| 2.0 * (after[i] - before[i]))
}

/// After Shield Generators 1, 2 and 3 an idle damaged Colonists building regenerates 5, 6 and 7 Shields a second, and a
/// unit too; a unit within a Shield Battery's Regeneration Field has the field's 2 on top; the other player's objects
/// keep the 4 (`factions/colonists/structures/fusion_core.md > Research`; `systems/combat.md > ShieldRegenRate`).
#[test]
fn each_shield_generators_level_adds_a_shield_a_second_to_every_object_of_the_researcher() {
    for level in 0..=3 {
        let rate = 4.0 + level as f32;
        let [portal, rifle, fielded, foe_portal, foe_rifle] = regained(level);
        let near = |got: f32, want: f32, who: &str| {
            assert!(
                (got - want).abs() < 0.01,
                "level {level}, {who}: {got} a second, wanted {want}"
            );
        };
        near(portal, rate, "the building");
        near(rifle, rate, "the unit");
        near(fielded, rate + 2.0, "the unit in a Regeneration Field");
        near(foe_portal, 4.0, "the other player's building");
        near(foe_rifle, 4.0, "the other player's unit");
    }
}
