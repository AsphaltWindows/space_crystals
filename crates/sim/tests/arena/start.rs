//! The start an Arena scenario gives (`core/arena.md > Setup`, `core/arena.md > Vision and energy`): each piece, read
//! at tick 0 unless the test runs on.

use super::*;
use sc_sim::augmentation::Augmentation;
use sc_sim::defs::Footprint;
use sc_sim::object::Rotation;
use sc_sim::riot_shield::{self, ShieldMode};
use sc_sim::{Banks, OrderKind, SimEvent, Tech, TilePresetId, aircraft, combat, energy, landing};

/// A GDO side and a lone enemy Recruit far from it.
fn gdo_vs_recruit(one: Vec<ArenaObject>) -> Scenario {
    fight(
        side(Faction::Gdo, one),
        side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, 3500.0, 3500.0)]),
    )
}

#[test]
fn the_ground_is_flat_open_and_empty_but_for_what_is_placed() {
    let ground = arena::ground();
    assert_eq!((ground.terrain.width(), ground.terrain.height()), (64, 64));
    assert!(ground.spawns.is_empty() && ground.slots.len() == 2);
    for y in 0..64 {
        for x in 0..64 {
            let tile = TilePos::new(x, y);
            assert_eq!(
                ground.terrain.tile(tile).unwrap().preset,
                TilePresetId::PLANE,
                "{tile:?}"
            );
        }
    }
    for y in 0..=64 {
        for x in 0..=64 {
            let corner = sc_sim::CornerPos::new(x, y);
            assert_eq!(ground.terrain.corner(corner), Some(0), "{corner:?}");
        }
    }
    let t = started(gdo_vs_recruit(vec![
        unit(ObjectKind::Rocketman, 1000.0, 1000.0),
        structure(ObjectKind::MissileTurret, 10, 10),
    ]));
    let kinds: Vec<ObjectKind> = t.sim().objects().map(|o| o.kind).collect();
    assert_eq!(kinds.len(), 3, "{kinds:?}");
    assert_eq!(t.sim().tick(), 0);
}

#[test]
fn a_unit_starts_facing_as_placed() {
    let mut north = unit(ObjectKind::Rocketman, 1000.0, 1000.0);
    north.facing = Rotation::R270;
    let t = started(gdo_vs_recruit(vec![north, unit(ObjectKind::Rocketman, 1200.0, 1000.0)]));
    let facings: Vec<f32> = t
        .sim()
        .objects()
        .filter(|o| o.kind == ObjectKind::Rocketman)
        .map(|o| o.facing)
        .collect();
    assert_eq!(facings, [-std::f32::consts::FRAC_PI_2, 0.0]);
    let o = of_kind(t.sim(), ObjectKind::Rocketman);
    assert_eq!(o.prev_facing, o.facing);
}

#[test]
fn a_casters_energy_is_as_set_or_its_kinds_start() {
    let mut set = unit(ObjectKind::Disciple, 1000.0, 1000.0);
    set.energy = Some(200);
    let normal = unit(ObjectKind::Disciple, 1200.0, 1000.0);
    let cults = side(Faction::Cults, vec![set, normal]);
    let t = started(fight(
        cults,
        side(Faction::Cults, vec![unit(ObjectKind::Disciple, 3500.0, 3500.0)]),
    ));
    let points: Vec<f32> = (t.sim().objects())
        .filter(|o| o.owner == Some(P1))
        .map(|o| energy::of(o).expect("a pool").0)
        .collect();
    let start = energy::start(ObjectKind::Disciple).unwrap();
    assert_eq!(points, [200.0, energy::points(start)]);
}

#[test]
fn augmentations_start_on_the_unit_with_its_hp_at_the_raised_maximum() {
    let both = Augmentation {
        constitution: true,
        metabolism: true,
    };
    let mut gunner = unit(ObjectKind::Gunner, 1000.0, 1000.0);
    gunner.augmentation = both;
    let mut cults = side(Faction::Cults, vec![gunner]);
    cults.techs = [Tech::EnhancedConstitutionL1, Tech::ImprovedMetabolismL1].into();
    let t = started(fight(
        cults,
        side(Faction::Cults, vec![unit(ObjectKind::Gunner, 3500.0, 3500.0)]),
    ));
    let o = t.sim().objects().find(|o| o.owner == Some(P1)).unwrap();
    assert_eq!(o.augmentation, both);
    let raised = o.max_hp_with(t.sim().research()).unwrap();
    assert!(raised > o.max_hp().unwrap(), "{raised}");
    assert_eq!(o.hp, Some(raised));
    let plain = t.sim().objects().find(|o| o.owner == Some(P2)).unwrap();
    assert!(plain.augmentation.is_none());
}

/// A Bunker's occupants are inside with their shields lowered, and fire from it.
#[test]
fn a_bunkers_occupants_start_inside_and_fire() {
    let Footprint::Tiles { w, h } = ObjectKind::Bunker.def().footprint else {
        panic!("a structure")
    };
    let centre = Vec2::new((30.0 + w as f32 / 2.0) * 64.0, (30.0 + h as f32 / 2.0) * 64.0);
    let mut bunker = structure(ObjectKind::Bunker, 30, 30);
    bunker.occupants = vec![
        sc_sim::ArenaOccupant::new(ObjectKind::PeacekeeperShielded),
        sc_sim::ArenaOccupant::new(ObjectKind::Peacekeeper),
    ];
    let mut t = started(fight(
        side(Faction::Gdo, vec![bunker]),
        side(
            Faction::Gdo,
            vec![unit(ObjectKind::Peacekeeper, centre.x + 160.0, centre.y)],
        ),
    ));
    let id = id_of(t.sim(), ObjectKind::Bunker);
    let held: Vec<ObjectId> = t.sim().held_in(id).iter().map(|h| h.object.id).collect();
    assert_eq!(held.len(), 2);
    for h in t.sim().held_in(id) {
        assert!(
            matches!(
                riot_shield::mode(&h.object),
                Some(ShieldMode::Lowering { .. }) | Some(ShieldMode::Lowered)
            ),
            "{:?}",
            riot_shield::mode(&h.object)
        );
        assert_ne!(h.object.kind, ObjectKind::PeacekeeperShielded, "the shield is lowered");
    }
    for _ in 0..200 {
        if t.events()
            .iter()
            .any(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } if held.contains(attacker)))
        {
            return;
        }
        t.step();
    }
    panic!("no occupant fired from the Bunker");
}

#[test]
fn a_sides_techs_act_on_its_units_from_the_start() {
    let damage = |techs: &[Tech]| {
        let mut gdo = side(Faction::Gdo, vec![unit(ObjectKind::Rocketman, 1000.0, 1000.0)]);
        gdo.techs = techs.iter().copied().collect();
        let t = started(fight(
            gdo,
            side(Faction::Gdo, vec![unit(ObjectKind::Rocketman, 3500.0, 3500.0)]),
        ));
        let sim = t.sim();
        let o = sim.objects().find(|o| o.owner == Some(P1)).unwrap();
        let mut slots = combat::WeaponSlots::default();
        combat::weapons(o, sim.research(), &mut slots)
            .slot(0)
            .expect("a weapon")
            .damage
    };
    assert_eq!(damage(&[Tech::MissileWeaponsL1]), damage(&[]) + 20.0);
}

#[test]
fn a_raised_patch_gives_a_turret_the_reach_of_higher_ground() {
    use std::collections::BTreeMap;
    // The turret's Range, and one grid unit more from higher ground (`core/vision.md > ElevationModifier`), to the
    // Peacekeeper's edge: it is round.
    let range = ObjectKind::MissileTurret
        .def()
        .structure
        .as_ref()
        .unwrap()
        .attack
        .unwrap()
        .range;
    let turret_x = 32.0 * 64.0 + 32.0;
    let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
    let reach = |grid_units: f32, extra: f32| turret_x + grid_units * 64.0 + radius + extra;
    let plateau: BTreeMap<_, _> = (28..=33)
        .flat_map(|x| (28..=37).map(move |y| (sc_sim::CornerPos::new(x, y), 1u8)))
        .collect();
    let fires = |raised: bool, x: f32| {
        let mut ground = arena::ground();
        if raised {
            ground.terrain.set_corner_heights(&plateau);
        }
        let turret = structure(ObjectKind::MissileTurret, 32, 32);
        let mut t = started(Scenario::arena(
            ground,
            ArenaStart {
                sides: vec![
                    side(Faction::Gdo, vec![turret]),
                    side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, x, 32.5 * 64.0)]),
                ],
            },
        ));
        let peacekeeper = id_of(t.sim(), ObjectKind::Peacekeeper);
        t.order_at(1, P2, &[peacekeeper], OrderKind::Hold, false);
        for _ in 0..120 {
            t.step();
        }
        let turret = id_of(t.sim(), ObjectKind::MissileTurret);
        t.events()
            .iter()
            .any(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } | SimEvent::Hit { attacker, .. } if *attacker == turret))
    };
    assert!(fires(false, turret_x + 100.0), "in reach from level ground, close in");
    assert!(fires(true, reach(range + 1.0, 0.0)), "on the patch: one unit more");
    assert!(!fires(true, reach(range + 1.0, 1.0)), "one su further");
    assert!(!fires(false, reach(range + 1.0, 0.0)), "without the patch");
    assert!(fires(false, reach(range, 0.0)), "without the patch: its own Range");
}

#[test]
fn an_aircraft_starts_in_the_air_fully_armed() {
    let t = started(gdo_vs_recruit(vec![unit(ObjectKind::Hornet, 1000.0, 1000.0)]));
    let o = of_kind(t.sim(), ObjectKind::Hornet);
    assert!(!landing::down(o));
    assert_eq!(
        o.aircraft.as_ref().unwrap().ammo,
        aircraft::def_of(ObjectKind::Hornet).unwrap().max
    );
}

#[test]
fn a_side_starts_with_empty_banks() {
    let t = started(gdo_vs_recruit(vec![unit(ObjectKind::Rocketman, 1000.0, 1000.0)]));
    for p in [P1, P2] {
        assert_eq!(t.sim().player(p).unwrap().banks(), Banks::default());
    }
}

#[test]
fn a_fight_replays_to_the_same_hashes() {
    let scenario = || {
        let mut bunker = structure(ObjectKind::Bunker, 30, 30);
        bunker.occupants = vec![sc_sim::ArenaOccupant::new(ObjectKind::Peacekeeper)];
        gdo_vs_recruit(vec![bunker, unit(ObjectKind::Rocketman, 1000.0, 1000.0)])
    };
    let mut t = started(scenario());
    t.run(300);
    let replay = t.replay();
    assert_eq!(replay.run().state_hash(), t.sim().state_hash());
    let again = started(scenario()).run(300).sim().state_hash();
    assert_eq!(again, t.sim().state_hash(), "the same scenario twice");
}

/// The design's check from below (`core/vision.md > ElevationModifier`): a Peacekeeper on the low ground, on Hold and
/// ordered to attack the turret on the raised patch, fires from (its Range minus 1) grid units from the turret's edge,
/// and not 1 su further.
#[test]
fn a_raised_patch_costs_a_peacekeeper_below_a_grid_unit_of_reach() {
    use std::collections::BTreeMap;
    let range = ObjectKind::Peacekeeper
        .def()
        .unit
        .as_ref()
        .unwrap()
        .attack
        .as_ref()
        .unwrap()
        .range;
    let plateau: BTreeMap<_, _> = (28..=33)
        .flat_map(|x| (28..=37).map(move |y| (sc_sim::CornerPos::new(x, y), 1u8)))
        .collect();
    let build = |x: f32| {
        let mut ground = arena::ground();
        ground.terrain.set_corner_heights(&plateau);
        Scenario::arena(
            ground,
            ArenaStart {
                sides: vec![
                    side(Faction::Gdo, vec![structure(ObjectKind::MissileTurret, 32, 32)]),
                    side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, x, 32.5 * 64.0)]),
                ],
            },
        )
    };
    let probe = started(build(3000.0));
    let edge = combat::object_box(of_kind(probe.sim(), ObjectKind::MissileTurret)).1.x;
    let fires = |extra: f32| {
        let mut t = started(build(edge + (range - 1.0) * 64.0 + extra));
        let turret = id_of(t.sim(), ObjectKind::MissileTurret);
        let peacekeeper = id_of(t.sim(), ObjectKind::Peacekeeper);
        t.order_at(1, P2, &[peacekeeper], OrderKind::Hold, false);
        t.order_at(2, P2, &[peacekeeper], OrderKind::Attack(turret), true);
        t.run_until(120);
        t.events().iter().any(
            |(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } | SimEvent::Hit { attacker, .. } if *attacker == peacekeeper),
        )
    };
    assert!(fires(0.0), "at Range minus 1");
    assert!(!fires(1.0), "1 su further");
}
