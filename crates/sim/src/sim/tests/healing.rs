//! The Healing area (`crate::hp_restoration::healing`; `systems/mechanics/hp_restoration.md > Archetype: Healing
//! area`): the First Aid Tent's in a game, and its rules on objects taken out of one.

use std::collections::BTreeMap;

use glam::Vec2;

use crate::augmentation::Research;
use crate::construction::site::{Builder, Construction};
use crate::defs::test_defs::TestDef;
use crate::defs::{HealDef, HealRate, HealWho, ObjectKind};
use crate::hp_restoration::healing;
use crate::ids::{ObjectId, PlayerId};
use crate::network::Place;
use crate::object::Object;
use crate::player::Faction;
use crate::progress::Progress;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;
use crate::units::{TilePos, per_sec};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The Tent's centre, about (`SpawnAt::Point`).
const AT: Vec2 = Vec2::new(640.0, 640.0);
/// One grid unit, space units.
const GU: f32 = 64.0;
/// The HP the damaged units start the tick with.
const HP: f32 = 10.0;
/// The Tent's 2 HP a second, a tick: exact in an `f32`.
const TENT_TICK: f32 = per_sec(2.0);

/// A game of two GDO players on a 24 × 24 map, with `spawns` (each `(kind, owner, offset from AT)`, from id 1), every
/// unit damaged to [`HP`], after its first tick.
fn game(spawns: &[(ObjectKind, PlayerId, Vec2)]) -> Sim {
    let map = vec![".".repeat(24); 24].join("\n");
    let mut builder = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo);
    for &(kind, owner, offset) in spawns {
        // A structure's 2 × 2 tiles round its point; a unit at its point.
        let at = AT + offset;
        let spawn_at = match kind.def().structure {
            Some(_) => SpawnAt::Tile(TilePos::new((at.x / GU) as i32 - 1, (at.y / GU) as i32 - 1)),
            None => SpawnAt::Point(at),
        };
        builder = builder.spawn(kind, Some(owner), spawn_at);
    }
    let mut sim = Sim::new(&builder.build());
    sim.step(&Default::default());
    for o in sim.objects.values_mut().filter(|o| o.kind.def().unit.is_some()) {
        o.hp = Some(HP);
    }
    sim
}

/// The objects of `sim`, every structure but damaged to [`HP`] too, after one Healing area tick of their own.
fn healed_once(sim: &Sim, change: impl Fn(&mut Object)) -> BTreeMap<ObjectId, Object> {
    let mut objects = sim.objects.clone();
    for o in objects.values_mut() {
        change(o);
    }
    healing::step(&mut objects, Research::NONE, ObjectId(1000));
    objects
}

fn hp(objects: &BTreeMap<ObjectId, Object>, id: u32) -> f32 {
    objects[&ObjectId(id)].hp.unwrap()
}

/// The Tent's def (`factions/gdo/structures/first_aid_tent.md > Placeholder stats`).
#[test]
fn the_tent_heals_own_and_allied_infantry_within_3_grid_units_at_2_hp_a_second() {
    let heals = ObjectKind::FirstAidTent.def().structure.as_ref().unwrap().heals;
    let area = HealDef {
        who: HealWho::OwnAndAlliedInfantry,
        radius: 3.0,
        rate: HealRate::PerSecond(2.0),
        docked: false,
    };
    assert_eq!(heals, Some(area));
}

/// A unit whose centre is within the radius heals at the rate, in the game's tick; one out of it doesn't.
#[test]
fn a_unit_in_range_heals_at_the_rate_and_one_out_of_range_doesn_t() {
    let mut sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::Peacekeeper, P1, Vec2::new(2.5 * GU, 0.0)),
        (ObjectKind::Peacekeeper, P1, Vec2::new(6.0 * GU, 0.0)),
    ]);
    sim.step(&Default::default());
    let hp = |id: u32| sim.objects[&ObjectId(id)].hp.unwrap();
    assert_eq!(hp(2), HP + TENT_TICK, "within 3 grid units");
    assert_eq!(hp(3), HP, "6 grid units away");
}

/// Two sources in reach heal at the higher rate, not the sum.
#[test]
fn two_sources_heal_at_the_higher_rate() {
    let faster = HealDef {
        who: HealWho::OwnAndAlliedInfantry,
        radius: 3.0,
        rate: HealRate::PerSecond(4.0),
        docked: false,
    };
    let _def = TestDef::structure(ObjectKind::RadarStation, |s| s.heals = Some(faster));
    let sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::RadarStation, P1, Vec2::new(0.0, 4.0 * GU)),
        // Within 3 grid units of both centres.
        (ObjectKind::Peacekeeper, P1, Vec2::new(GU, 2.0 * GU)),
    ]);
    let objects = healed_once(&sim, |_| {});
    assert_eq!(hp(&objects, 3), HP + 2.0 * TENT_TICK, "4 HP a second, not 6");
}

/// A unit aboard a carrier is held off the map, and isn't healed.
#[test]
fn a_unit_inside_a_carrier_isn_t_healed() {
    let mut sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::SubterraneanTransport, P1, Vec2::new(-2.5 * GU, 0.0)),
        (ObjectKind::Peacekeeper, P1, Vec2::new(2.0 * GU, 1.5 * GU)),
    ]);
    assert!(
        sim.take_off_map(ObjectId(3), Place::Carrier(ObjectId(2)), true),
        "aboard"
    );
    sim.step(&Default::default());
    assert_eq!(sim.held[&ObjectId(3)].object.hp, Some(HP));
}

/// A structure under construction heals nobody, nor one of no player's.
#[test]
fn a_site_heals_nobody() {
    let sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::Peacekeeper, P1, Vec2::new(2.5 * GU, 0.0)),
    ]);
    let site = Construction {
        progress: Progress::new(240),
        builder: Builder::Recruits,
    };
    let objects = healed_once(&sim, |o| {
        if o.id == ObjectId(1) {
            o.construction = Some(site);
        }
    });
    assert_eq!(hp(&objects, 2), HP, "a site");
    let objects = healed_once(&sim, |o| {
        if o.id == ObjectId(1) {
            o.owner = None;
        }
    });
    assert_eq!(hp(&objects, 2), HP, "nobody's");
    assert_eq!(hp(&healed_once(&sim, |_| {}), 2), HP + TENT_TICK, "complete");
}

/// Only the eligible units heal: its owner's (and allies') infantry, not an enemy's, a vehicle or a structure.
#[test]
fn only_own_and_allied_infantry_heal() {
    let sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::Peacekeeper, P1, Vec2::new(2.5 * GU, 0.0)),
        (ObjectKind::Peacekeeper, P2, Vec2::new(-2.5 * GU, 0.0)),
        (ObjectKind::ArtilleryRig, P1, Vec2::new(0.0, 2.5 * GU)),
        (ObjectKind::Rocketman, P1, Vec2::new(0.0, -2.5 * GU)),
    ]);
    let objects = healed_once(&sim, |o| {
        if o.id == ObjectId(1) {
            o.hp = Some(HP);
        }
    });
    assert_eq!(hp(&objects, 2), HP + TENT_TICK, "its owner's infantry");
    assert_eq!(hp(&objects, 5), HP + TENT_TICK, "another of its owner's infantry");
    assert_eq!(hp(&objects, 3), HP, "an enemy's");
    assert_eq!(hp(&objects, 4), HP, "a vehicle");
    assert_eq!(hp(&objects, 1), HP, "a structure, itself");
}

/// Two Tents in reach heal at one Tent's rate (`factions/gdo/structures/first_aid_tent.md`;
/// `crate::hp_restoration::healing`).
#[test]
fn two_tents_heal_at_one_tents_rate() {
    let sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::FirstAidTent, P1, Vec2::new(0.0, 4.0 * GU)),
        // Within 3 grid units of both centres.
        (ObjectKind::Peacekeeper, P1, Vec2::new(GU, 2.0 * GU)),
    ]);
    let objects = healed_once(&sim, |_| {});
    assert_eq!(hp(&objects, 3), HP + TENT_TICK, "2 HP a second, not 4");
}

/// A Peacekeeper inside a Bunker by a Tent is held off the map, and isn't healed
/// (`factions/gdo/structures/bunker.md > Garrison`).
#[test]
fn a_unit_inside_a_bunker_isn_t_healed() {
    let mut sim = game(&[
        (ObjectKind::FirstAidTent, P1, Vec2::ZERO),
        (ObjectKind::Bunker, P1, Vec2::new(-2.5 * GU, 0.0)),
        (ObjectKind::Peacekeeper, P1, Vec2::new(2.0 * GU, 1.5 * GU)),
    ]);
    assert!(
        sim.take_off_map(ObjectId(3), Place::Building(ObjectId(2)), true),
        "inside"
    );
    sim.step(&Default::default());
    assert_eq!(sim.held[&ObjectId(3)].object.hp, Some(HP));
}
