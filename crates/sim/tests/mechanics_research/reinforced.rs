//! Building armour following Reinforced Structures (`factions/gdo/structures/advanced_mechanics.md > Research >
//! Reinforced Structures`, `factions/gdo/structures/advanced_mechanics.md > Costs and values`: a level adds 1 to the building's n in `core/entities.md > Building
//! armor rule`, on every GDO building, sites included).

use super::*;

const RS1: Tech = Tech::ReinforcedStructuresL1;

/// A 2x2 Arsenal reads 1 / 4 and a Peacekeeper's 10-damage shot (single-target, PointArmor) does 9 to it; Reinforced
/// Structures 1 completes at Advanced Mechanics, and it reads 2 / 8 and the shot does 8.
#[test]
fn reinforced_structures_1_raises_a_2x2_arsenal_to_2_and_8_and_takes_1_off_a_shot() {
    let mut t = started(gdo());
    let arsenal = spawn(&mut t, ObjectKind::Arsenal, P1, tile(20, 12));
    assert_eq!(armor(&t, arsenal), Armor { point: 1.0, full: 4.0 });
    assert_eq!(next_hit(&mut t, ObjectKind::Peacekeeper, arsenal), 9.0);

    research_to_completion(&mut t, RS1, L1_FRAMES);
    assert_eq!(techs(&t), [RS1]);
    assert_eq!(armor(&t, arsenal), Armor { point: 2.0, full: 8.0 });
    assert_eq!(next_hit(&mut t, ObjectKind::Peacekeeper, arsenal), 8.0);
}

/// With Reinforced Structures 1 completed, a 1x1 Extraction Plate reads 3 / 3 (was 2 / 2), and a Bunker's site reads
/// 3 / 12 (the Bunker's 2 / 8, and 1 / 4 for its 2x2) from the tick its Field Engineer starts it.
#[test]
fn an_extraction_plate_and_a_site_have_the_bonus() {
    let mut t = started(gdo());
    let plate = spawn(&mut t, ObjectKind::ExtractionPlate, P1, tile(20, 12));
    assert_eq!(armor(&t, plate), Armor { point: 2.0, full: 2.0 });
    research_to_completion(&mut t, RS1, L1_FRAMES);
    assert_eq!(armor(&t, plate), Armor { point: 3.0, full: 3.0 });

    let engineer = spawn(
        &mut t,
        ObjectKind::FieldEngineer,
        P1,
        SpawnAt::Point(Vec2::new(1000.0, 1000.0)),
    );
    let now = t.sim().tick() + 1;
    let build = sc_sim::OrderKind::Build {
        kind: ObjectKind::Bunker,
        origin: TilePos::new(18, 16),
        orientation: BuildingOrientation::default(),
    };
    t.order_at(now, P1, &[engineer], build, false);
    let site = |t: &TestSim| t.sim().objects().find(|o| o.is_site()).map(|o| o.id);
    while site(&t).is_none() {
        assert!(t.sim().tick() < now + 800, "the Bunker's site never started");
        step_checked(&mut t);
    }
    let site = site(&t).expect("started");
    assert_eq!(t.sim().object(site).expect("the site").kind, ObjectKind::Bunker);
    assert_eq!(armor(&t, site), Armor { point: 3.0, full: 12.0 });
}

/// Reinforced Structures 2 (levels 1 and 2 granted) raises the 4x4 Deployment Center from 1 / 16 to 3 / 48
/// (`factions/gdo/structures/deployment_center.md > Upgrades per level`).
#[test]
fn reinforced_structures_2_raises_the_deployment_center_to_3_and_48() {
    let mut t = started(gdo());
    let center = ObjectId(1);
    assert_eq!(armor(&t, center), Armor { point: 1.0, full: 16.0 });
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, RS1).grant_at(now, P1, Tech::ReinforcedStructuresL2);
    run_checked(&mut t, now);
    assert_eq!(armor(&t, center), Armor { point: 3.0, full: 48.0 });
}
