//! The Grease Pit's armour lines (`factions/cults/structures/grease_pit.md > Research`): Recruits staff it, Welded
//! Armor and Aircraft Plating raise the vehicles' and the aircraft's armour by each unit's amount
//! (`factions/cults/units/{seeker,hand_of_heaven,prayer_mobile,bastion,sparrow,pilgrim}.md`, Upgrades per level), and Aircraft Plating's Levels 2 and 3 need a Scrap Hangar
//! (`factions/cults/structures/grease_pit.md > Level requirements`).

use super::*;
use sc_sim::Armor;

const GREASE_PIT: ObjectKind = ObjectKind::GreasePit;
const WA1: Tech = Tech::WeldedArmorL1;
const WA2: Tech = Tech::WeldedArmorL2;
const WA3: Tech = Tech::WeldedArmorL3;
const AP1: Tech = Tech::AircraftPlatingL1;
const AP2: Tech = Tech::AircraftPlatingL2;
const AP3: Tech = Tech::AircraftPlatingL3;
/// Player 1's Grease Pit in [`pit`].
const PIT: ObjectId = ObjectId(1);

/// [`base`]'s map with player 1's Grease Pit (1) where the Gunworks stands there.
fn pit() -> ScenarioBuilder {
    cults(&flat(30, 22))
        .spawn(GREASE_PIT, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
}

/// The armour every hit on `id` meets now, its research's included.
fn armor(t: &TestSim, id: ObjectId) -> Armor {
    t.sim().object(id).expect("the object").armor_with(t.sim().research())
}

fn plus(point: f32, full: f32) -> Armor {
    Armor { point, full }
}

/// Two Recruits ordered into an own Grease Pit enter it; Welded Armor Level 1, queued there (its panel's Q), is paid
/// at once and completes, before its one-Recruit time.
#[test]
fn recruits_enter_an_own_grease_pit_and_research_welded_armor_1() {
    let mut t = started(pit());
    let first = next_id(&t);
    let tick = t.sim().tick() + 1;
    for i in 0..2 {
        t.spawn_unit_at(tick, RECRUIT, P1, Vec2::new(1150.0, 704.0 + 32.0 * i as f32));
    }
    run_checked(&mut t, tick);
    let recruits = [id(first), id(first + 1)];
    t.at(tick + 1, P1, enter(&recruits, PIT));
    run_checked(&mut t, tick + 1);
    while inside(&t, PIT).len() < 2 {
        assert!(t.sim().tick() < tick + 300, "{} are in", inside(&t, PIT).len());
        step_checked(&mut t);
    }
    assert_eq!(t.sim().staff(PIT), 2);

    let start = t.sim().tick() + 1;
    t.at(start, P1, research(&[PIT], WA1));
    run_checked(&mut t, start);
    let crystals = t.sim().player(P1).expect("in the game").crystals;
    assert_eq!(crystals, BANK - WA1.def().cost, "paid as it is queued");
    while completed(&t).is_empty() {
        assert!(t.sim().tick() < start + WA1.def().frames, "not done");
        step_checked(&mut t);
    }
    assert_eq!(completed(&t), [(t.sim().tick(), PIT, WA1)]);
}

/// Each of the six units reads its base armour, plus its amount once a level of its line is done, and three times it
/// at Level 3: the vehicles follow Welded Armor, the aircraft Aircraft Plating, and neither follows the other's.
#[test]
fn each_level_adds_its_units_armour() {
    let mut t = started(pit());
    let first = next_id(&t);
    let tick = t.sim().tick() + 1;
    // Each unit, its base armour (`factions/cults/units/<unit>.md > Placeholder stats`) and its amount a level.
    let rows = [
        (ObjectKind::Seeker, plus(1.0, 1.0), plus(1.0, 1.0)),
        (ObjectKind::HandOfHeaven, plus(2.0, 2.0), plus(1.0, 1.0)),
        (ObjectKind::PrayerMobile, plus(1.0, 1.0), plus(1.0, 1.0)),
        (ObjectKind::Bastion, plus(3.0, 3.0), plus(1.0, 2.0)),
        (ObjectKind::Sparrow, plus(0.0, 0.0), plus(1.0, 1.0)),
        (ObjectKind::Pilgrim, plus(2.0, 2.0), plus(1.0, 2.0)),
    ];
    for (i, (kind, ..)) in rows.iter().enumerate() {
        t.spawn_unit_at(tick, *kind, P1, Vec2::new(300.0 + 200.0 * i as f32, 1100.0));
    }
    run_checked(&mut t, tick);
    let units: Vec<ObjectId> = (0..rows.len() as u32).map(|i| id(first + i)).collect();
    let vehicles = 4;
    let at = |t: &TestSim, welded: f32, plating: f32| -> Vec<Armor> {
        (rows.iter().enumerate())
            .map(|(i, &(kind, base, per_level))| {
                assert_eq!(t.sim().object(units[i]).expect("spawned").kind, kind);
                let level = if i < vehicles { welded } else { plating };
                plus(base.point + per_level.point * level, base.full + per_level.full * level)
            })
            .collect()
    };
    let read = |t: &TestSim| -> Vec<Armor> { units.iter().map(|&u| armor(t, u)).collect() };
    assert_eq!(read(&t), at(&t, 0.0, 0.0), "before any level");

    t.grant_at(t.sim().tick() + 1, P1, WA1);
    run_for(&mut t, 1);
    assert_eq!(read(&t), at(&t, 1.0, 0.0), "after Welded Armor 1");
    assert_eq!(armor(&t, units[3]), plus(4.0, 5.0), "the Bastion");

    t.grant_at(t.sim().tick() + 1, P1, AP1);
    run_for(&mut t, 1);
    assert_eq!(read(&t), at(&t, 1.0, 1.0), "after Aircraft Plating 1");
    assert_eq!(armor(&t, units[4]), plus(1.0, 1.0), "the Sparrow");

    for tech in [WA2, WA3, AP2, AP3] {
        t.grant_at(t.sim().tick() + 1, P1, tech);
        run_for(&mut t, 1);
    }
    assert_eq!(read(&t), at(&t, 3.0, 3.0), "after both Level 3s");
}

/// With a Grease Pit and no Scrap Hangar, Welded Armor goes to Level 3 and Aircraft Plating stops at Level 1
/// (`Reject::Requires`), each level behind the one before (`Reject::RequiresTech`); once a Scrap Hangar is finished,
/// Aircraft Plating's Levels 2 and 3 can be queued.
#[test]
fn aircraft_plating_stops_at_level_1_until_a_scrap_hangar_stands() {
    let mut t = started(pit());
    for (first, second) in [(WA1, WA2), (AP1, AP2)] {
        assert_eq!(validate(&t, research(&[PIT], first)), Ok(()));
        assert_eq!(
            validate(&t, research(&[PIT], second)),
            Err(Reject::RequiresTech(first)),
            "the level before"
        );
    }
    for tech in [WA1, WA2] {
        t.grant_at(t.sim().tick() + 1, P1, tech);
        run_for(&mut t, 1);
    }
    assert_eq!(validate(&t, research(&[PIT], WA3)), Ok(()), "nothing more");

    t.grant_at(t.sim().tick() + 1, P1, AP1);
    run_for(&mut t, 1);
    assert_eq!(
        validate(&t, research(&[PIT], AP2)),
        Err(Reject::Requires(ObjectKind::ScrapHangar))
    );
    spawn(&mut t, ObjectKind::ScrapHangar, P1, tile(20, 4));
    assert_eq!(validate(&t, research(&[PIT], AP2)), Ok(()));
    t.grant_at(t.sim().tick() + 1, P1, AP2);
    run_for(&mut t, 1);
    assert_eq!(validate(&t, research(&[PIT], AP3)), Ok(()));
}
