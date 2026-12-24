//! The Battery's numbers (`factions/syndicate/units/laser_battery.md > Placeholder stats`) as the design's checks:
//! its size against gaps, its armour, its movement, its HP and its Range at the ground and at the air
//! (`systems/combat.md > Range Measurement`: centre to edge).

use super::*;

/// A map 30 tiles wide with a column of mountains at x = 15 and one tile open in it at y = 6.
fn gap_map() -> String {
    let rows: Vec<String> = (0..12)
        .map(|y| (0..30).map(|x| if x == 15 && y != 6 { 'M' } else { '.' }).collect())
        .collect();
    rows.join("\n")
}

/// The centre of tile (`x`, `y`).
fn tile_centre(x: f32, y: f32) -> Vec2 {
    Vec2::new(x + 0.5, y + 0.5) * sc_sim::SU_PER_GU
}

/// Player 1's `kind` at tile (10, 6), ordered to a point east of the gap; its x after `ticks`.
fn through_the_gap(kind: ObjectKind, faction: Faction, ticks: u32) -> f32 {
    let mut t = ScenarioBuilder::new(&gap_map())
        .faction(P1, faction)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(tile_centre(10.0, 6.0)))
        .spawn(ObjectKind::Hornet, Some(P2), SpawnAt::Point(tile_centre(28.0, 1.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[UNIT], move_to(tile_centre(22.0, 6.0)), false);
    t.run(ticks);
    object(&t, UNIT).pos.x
}

/// A one-tile gap is 64 su wide: the Battery, wider than that, doesn't pass it, and a unit 64 su wide or less does.
#[test]
fn it_cannot_pass_a_one_tile_gap_and_a_narrower_unit_can() {
    let wall = 15.0 * sc_sim::SU_PER_GU;
    let narrow = ObjectKind::HandOfHeaven.def().silhouette().expect("a vehicle");
    assert!(narrow.min_element() <= 64.0, "a unit 64 su wide or less: {narrow}");
    assert!(
        through_the_gap(ObjectKind::HandOfHeaven, Faction::Cults, 600) > wall + 64.0,
        "the narrower one passes"
    );
    assert!(
        through_the_gap(BATTERY, Faction::Syndicate, 600) < wall,
        "the Battery stays west of the wall"
    );
}

/// It shows 250 HP, mobile and deployed.
#[test]
fn it_shows_its_max_hp() {
    for kind in [BATTERY, DEPLOYED] {
        let t = field(kind, |b| b);
        assert_eq!(object(&t, UNIT).hp, Some(250.0), "{kind:?}");
    }
}

/// A rifle shot against it loses 1 to armour (`systems/units.md > FullArmor`: PointArmor 1; a single-target hit
/// reads the point armour only, and a hit from the side has no directional multiplier): a Guard's laser rifle deals 8
/// to a bare target.
#[test]
fn a_rifle_shot_loses_1_to_its_armour() {
    let mut t = field(BATTERY, |b| {
        b.faction(P2, Faction::Syndicate)
            .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(from_home(0.0, gu(2.0))))
    });
    let guard = ObjectId(2);
    t.order_at(t.sim().tick() + 1, P2, &[guard], attack(UNIT), false);
    t.run(60);
    let hit = t.events().iter().find_map(|(_, e)| match *e {
        SimEvent::Hit {
            attacker,
            target,
            damage,
            ..
        } if attacker == guard && target == UNIT => Some(damage),
        _ => None,
    });
    assert_eq!(hit, Some(7.0), "8 less 1");
}

/// The unit's speed along x (su a tick) in each of the next `ticks` ticks.
fn speeds(t: &mut TestSim, ticks: u32) -> Vec<f32> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        let was = object(t, UNIT).pos.x;
        t.step();
        out.push(object(t, UNIT).pos.x - was);
    }
    out
}

/// From a standstill it reaches 160 su/s (5 su a tick) in about 1 s and, ordered to stop, stops in about 0.5 s.
#[test]
fn it_reaches_full_speed_in_about_a_second_and_stops_in_about_half_that() {
    let mut t = field(BATTERY, |b| b);
    give(&mut t, order(move_to(from_home(2000.0, 0.0)), false));
    let ramp = speeds(&mut t, 60);
    let top = ramp.iter().cloned().fold(0.0, f32::max);
    assert!((top - 5.0).abs() < 1e-3, "160 su/s: {top}");
    let reached = ramp.iter().position(|&s| s >= top - 1e-3).expect("it reaches it") + 1;
    assert!((30..=34).contains(&reached), "full speed after {reached} ticks");
    give(&mut t, order(OrderKind::Stop, false));
    let braking = speeds(&mut t, 40);
    let stopped = braking.iter().position(|&s| s.abs() < 1e-4).expect("it stops");
    assert!((14..=19).contains(&stopped), "stopped after {stopped} ticks");
}

/// Ordered to Reverse it backs up at up to 160 su/s, and keeps firing at a target within its arc.
#[test]
fn it_reverses_at_full_speed_and_keeps_firing_at_a_target_in_its_arc() {
    let mut t = field(BATTERY, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(12, 14)))
    });
    let factory = ObjectId(2);
    t.debug_at(t.sim().tick() + 1, sc_sim::DebugCommand::SetAutoTargeting { on: true });
    t.run(10);
    let start = t.sim().tick();
    give(&mut t, order(OrderKind::Reverse(from_home(-500.0, 0.0)), false));
    let (mut top, mut moving) = (0.0f32, Vec::new());
    for _ in 0..80 {
        let was = object(&t, UNIT).pos.x;
        t.step();
        let d = was - object(&t, UNIT).pos.x;
        top = top.max(d);
        if d > 0.0 {
            moving.push(t.sim().tick());
        }
    }
    assert!((top - 5.0).abs() < 1e-3, "backs up at 160 su/s: {top}");
    assert!(object(&t, UNIT).pos.x < HOME.x - 300.0, "it backed up");
    let fired_while_reversing = surges_on(&t, factory, ARMOR)
        .iter()
        .any(|(tick, _)| *tick > start && moving.contains(tick));
    assert!(fired_while_reversing, "a surge while it moved backwards");
}

/// Mobile, it engages a ground target whose edge is within 6 grid units of its centre, and not one beyond.
#[test]
fn mobile_it_engages_a_ground_target_whose_edge_is_within_6_gu() {
    // The Factory's west face is at x = 1024 (tile 16).
    let fires = |centre_x: f32| {
        let mut t = ScenarioBuilder::new(&flat(50, 30))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .spawn(BATTERY, Some(P1), SpawnAt::Point(Vec2::new(centre_x, HOME.y)))
            .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(16, 14)))
            .start();
        t.run(200);
        !surges_on(&t, ObjectId(2), ARMOR).is_empty()
    };
    assert!(fires(1024.0 - gu(6.0) + 4.0), "its edge 6 GU less 4 su away");
    assert!(!fires(1024.0 - gu(6.0) - 4.0), "its edge 6 GU and 4 su away");
}

/// Deployed, it engages an aircraft at up to 7 grid units, centre to edge.
#[test]
fn deployed_it_engages_an_aircraft_within_7_gu() {
    let half = ObjectKind::Hornet.def().silhouette().expect("a unit") / 2.0;
    let fires = |dist: f32| {
        let mut t = ScenarioBuilder::new(&flat(50, 30))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .spawn(DEPLOYED, Some(P1), SpawnAt::Point(HOME))
            .spawn(ObjectKind::Hornet, Some(P2), SpawnAt::Point(from_home(dist, 0.0)))
            .start();
        t.run(200);
        !surges_on(&t, ObjectId(2), HORNET_ARMOR).is_empty()
    };
    assert!(fires(gu(7.0) + half.min_element() - 4.0), "its edge within 7 GU");
    assert!(!fires(gu(7.0) + half.max_element() + 4.0), "its edge beyond 7 GU");
}

/// A new target in its arc takes its first surge after the 0.125 s Aim (4 frames), and the surges then come once a
/// second (32 frames).
#[test]
fn a_new_target_in_its_arc_is_surged_after_a_0_125_s_aim_and_then_once_a_second() {
    let mut t = against_a_factory(BATTERY);
    let ordered = give(&mut t, order(attack(TARGET), false));
    let first = until_surges(&mut t, TARGET, ARMOR, 1)[0].0 - ordered;
    assert!(
        (4..=8).contains(&first),
        "the first surge {first} frames after the order: an Aim of 0.125 s"
    );
    let surges = until_surges(&mut t, TARGET, ARMOR, 3);
    assert_eq!(surges[2].0 - surges[1].0, 32, "a surge a second: {surges:?}");
}

/// Deployed, its turret turns 180° in 1 s (`factions/syndicate/units/laser_battery.md > Placeholder stats`): an
/// aircraft straight behind it is surged within about a second of the order, its 360° turret turning half a circle
/// first.
#[test]
fn deployed_its_turret_turns_180_degrees_in_a_second() {
    let mut t = field(DEPLOYED, |b| {
        b.spawn(ObjectKind::Hornet, Some(P2), SpawnAt::Point(from_home(-gu(4.0), 0.0)))
    });
    let hornet = ObjectId(2);
    let ordered = give(&mut t, order(attack(hornet), false));
    let first = until_surges(&mut t, hornet, HORNET_ARMOR, 1)[0].0 - ordered;
    assert!(
        (32..=44).contains(&first),
        "the first surge {first} frames after the order"
    );
}
