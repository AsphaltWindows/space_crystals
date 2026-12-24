//! The Shield Battery's numbers (`factions/colonists/units/shield_battery.md > Placeholder stats`, `> Overcharge`,
//! `> Stasis Shield`, `> Regeneration Field`) as the design's checks: its size against gaps, its movement, its
//! sight, the Overcharge a Talon shares, the Stasis Shield's reach and the Field's radius.

use sc_sim::{OrderKind, Target, service_aboard};

use super::*;

/// A map 30 tiles wide with a column of mountains at x = 15 and one tile open in it at y = 6.
fn gap_map() -> String {
    let rows: Vec<String> = (0..12)
        .map(|y| (0..30).map(|x| if x == 15 && y != 6 { 'M' } else { '.' }).collect())
        .collect();
    rows.join("\n")
}

fn tile_centre(x: f32, y: f32) -> Vec2 {
    Vec2::new(x + 0.5, y + 0.5) * sc_sim::SU_PER_GU
}

fn move_to(to: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(to))
}

/// A Battery of player 1's alone on a flat map at (800, 800).
fn alone() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), point(800.0, 800.0))
        .start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

fn x_of(t: &TestSim) -> f32 {
    t.sim().object(BATTERY).unwrap().pos.x
}

/// A one-tile gap is 64 su wide: the Battery, 60 su across, passes it.
#[test]
fn it_passes_a_one_tile_gap() {
    let silhouette = ShieldBattery.def().silhouette().expect("a vehicle");
    assert!(silhouette.min_element() <= 64.0, "narrower than a tile: {silhouette}");
    let mut t = ScenarioBuilder::new(&gap_map())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), SpawnAt::Point(tile_centre(10.0, 6.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[BATTERY], move_to(tile_centre(22.0, 6.0)), false);
    t.run(TICKS_PER_SECOND * 20);
    assert!(x_of(&t) > 16.0 * GU, "east of the wall: {}", x_of(&t));
}

/// The speed along x (su a tick) in each of the next `ticks` ticks.
fn speeds(t: &mut TestSim, ticks: u32) -> Vec<f32> {
    (0..ticks)
        .map(|_| {
            let was = x_of(t);
            t.step();
            x_of(t) - was
        })
        .collect()
}

/// From a standstill it reaches 160 su/s (5 su a tick) in about 1 s, ordered to stop it stops in about 0.5 s, and
/// ordered to Reverse it backs up at up to 160 su/s.
#[test]
fn it_reaches_full_speed_in_a_second_stops_in_half_that_and_reverses_at_full_speed() {
    let mut t = alone();
    t.order_at(
        t.sim().tick() + 1,
        P1,
        &[BATTERY],
        move_to(Vec2::new(2400.0, 800.0)),
        false,
    );
    let ramp = speeds(&mut t, 60);
    let top = ramp.iter().cloned().fold(0.0, f32::max);
    assert!((top - 5.0).abs() < 1e-3, "160 su/s: {top}");
    let reached = ramp.iter().position(|&s| s >= top - 1e-3).expect("it reaches it") + 1;
    assert!((30..=34).contains(&reached), "full speed after {reached} ticks");
    t.order_at(t.sim().tick() + 1, P1, &[BATTERY], OrderKind::Stop, false);
    let braking = speeds(&mut t, 40);
    let stopped = braking.iter().position(|&s| s.abs() < 1e-4).expect("it stops");
    assert!((14..=19).contains(&stopped), "stopped after {stopped} ticks");
    let start = x_of(&t);
    t.order_at(
        t.sim().tick() + 1,
        P1,
        &[BATTERY],
        OrderKind::Reverse(Vec2::new(start - 600.0, 800.0)),
        false,
    );
    let back = speeds(&mut t, 80);
    let fastest = back.iter().cloned().fold(0.0, f32::min);
    assert!((fastest + 5.0).abs() < 1e-3, "backs up at 160 su/s: {fastest}");
}

/// It shows 150 HP and 20 Shields, and sees an enemy 5.5 grid units away but not one 7 away.
#[test]
fn it_shows_its_hp_and_shields_and_sees_6_grid_units() {
    let mut t = alone();
    let o = t.sim().object(BATTERY).unwrap();
    assert_eq!((o.hp, o.shields), (Some(150.0), Some(20.0)));
    let (near, far) = (ObjectId(2), ObjectId(3));
    t.spawn_unit_at(2, RifleLegionnaire, P2, Vec2::new(800.0 + 5.5 * GU, 800.0));
    t.spawn_unit_at(2, RifleLegionnaire, P2, Vec2::new(800.0 - 7.0 * GU, 800.0));
    t.run_until(4);
    assert!(t.sim().is_visible(P1, t.sim().object(near).unwrap()), "5.5 grid units");
    assert!(!t.sim().is_visible(P1, t.sim().object(far).unwrap()), "7 grid units");
}

/// A Talon leaving a Carrier charged gains the Battery's Overcharge: the same amount and time as its cast.
#[test]
fn a_talons_overcharge_is_the_batterys() {
    let (amount, time) = service_aboard::overcharge(service_aboard::def_of(ObjectKind::Carrier).unwrap()).unwrap();
    assert_eq!((amount, time), (30.0, 25 * TICKS_PER_SECOND));
    assert_eq!(overcharge::longest(), 25 * TICKS_PER_SECOND);
}

/// A Disciple 7 grid units east of the Battery's centre, its edge under 7 but beyond 6, is out of the Stasis Shield's
/// range: the Battery drives east first, and casts once within reach.
#[test]
fn a_stasis_shield_on_a_target_beyond_6_grid_units_drives_into_range_first() {
    let mut t = game().start();
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    t.without_auto_targeting();
    t.run_until(2199);
    let start = x_of(&t);
    t.debug_at(
        2200,
        DebugCommand::SetPosition {
            id: ENEMY,
            pos: Vec2::new(start + 7.0 * GU, 448.0),
        },
    );
    t.at(2201, P1, cast(OnUnitEffect::Stasis, ENEMY));
    t.run_until(2204);
    assert!(
        !stasis::holds(t.sim().object(ENEMY).unwrap()),
        "not cast from where it stood"
    );
    t.run_until(2201 + TICKS_PER_SECOND * 6);
    assert!(stasis::holds(t.sim().object(ENEMY).unwrap()), "cast on arrival");
    assert!(x_of(&t) > start + 0.3 * GU, "it drove east: {start} to {}", x_of(&t));
}

/// An own Legionnaire 6.5 grid units from the Battery's centre regenerates Shields at 6 a second: the rate's 4 and
/// the Field's 2.
#[test]
fn the_field_reaches_6_5_grid_units() {
    let spot = Vec2::new(400.0 + 6.5 * GU, 448.0);
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), east(0.0))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(spot))
        .spawn(
            RifleLegionnaire,
            Some(P2),
            SpawnAt::Point(spot + Vec2::new(2.0 * GU, GU)),
        )
        .start();
    t.step().step();
    assert!(regeneration_aura::gives(t.sim().object(BATTERY).unwrap()));
    let mut guard = 0;
    while shields(&t, NEAR) > 2.0 {
        t.step();
        guard += 1;
        assert!(guard < 1200, "the enemy never hit it");
    }
    let enemy = t
        .sim()
        .objects()
        .find(|o| o.owner == Some(P2) && o.kind == RifleLegionnaire)
        .unwrap()
        .id;
    let tick = t.sim().tick();
    t.debug_at(tick + 1, DebugCommand::Remove { id: enemy });
    t.run_until(tick + 2);
    let low = shields(&t, NEAR);
    t.run(8);
    let gained = shields(&t, NEAR) - low;
    assert!((gained - 1.5).abs() < 0.01, "6 a second over eight ticks: {gained}");
}
