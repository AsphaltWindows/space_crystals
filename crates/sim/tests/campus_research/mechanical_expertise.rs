//! Mechanical Expertise (`factions/gdo/structures/career_campus.md > Research > Mechanical Expertise`) speeds up
//! four jobs to two thirds of their time: a Field Engineer's construction (`factions/gdo/units/field_engineer.md >
//! Building`) and repair (`systems/mechanics/hp_restoration.md > Archetype: Repair`), whose price per HP falls by as
//! much, so that it spends as fast as before, and the purchases of mines (`factions/gdo/units/twister.md > Mines`)
//! and drones (`factions/gdo/units/drone_operator.md > Drone Stock`).

use sc_sim::economy::RATIO_ONE;
use sc_sim::{BuildingOrientation, PlayerCommand, Sim, TickInputs};

use super::*;

const ME: Tech = Tech::MechanicalExpertise;
const ENGINEER: ObjectKind = ObjectKind::FieldEngineer;
const TWISTER: ObjectKind = ObjectKind::Twister;
const OPERATOR: ObjectKind = ObjectKind::DroneOperator;

/// The Bunker's construction time in frames, and two thirds of it, to the nearest frame
/// (`factions/gdo/structures/bunker.md`).
const BUNKER_FRAMES: (Tick, Tick) = (640, 427);
/// Build Drone's time in frames, and two thirds of it, to the nearest frame.
const DRONE_FRAMES: (Tick, Tick) = (320, 213);
/// Buy Mine's two thirds of its 80 frames, to the nearest frame.
const MINE_FRAMES: Tick = 107;

/// Where [`bunker_frames`]' Bunker stands: tiles (16, 10) to (17, 11).
const BUNKER_AT: TilePos = TilePos::new(16, 10);

/// The ticks a Field Engineer's Bunker stays a site, from its `SiteStarted` to the first tick it is no longer one,
/// for player 1 with Mechanical Expertise or without it.
fn bunker_frames(expertise: bool) -> Tick {
    let mut t = gdo(10, |s| {
        s.spawn(ENGINEER, Some(P1), SpawnAt::Point(east_of(13, 10, 0.0)))
    });
    if expertise {
        t.grant_at(2, P1, ME);
    }
    let build = OrderKind::Build {
        kind: ObjectKind::Bunker,
        origin: BUNKER_AT,
        orientation: BuildingOrientation::default(),
    };
    t.at(2, P1, order(&[6], build));
    let started = |t: &TestSim| {
        (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::SiteStarted { site, .. } => Some((*tick, site)),
            _ => None,
        })
    };
    step_until(&mut t, 600, "the site starts", |t| started(t).is_some());
    let (start, site) = started(&t).expect("started");
    assert_eq!(techs(&t), if expertise { vec![ME] } else { vec![] });
    step_until(&mut t, 800, "the Bunker completes", |t| {
        !t.sim().object(site).expect("the site stands").is_site()
    });
    t.sim().tick() - start
}

/// The same Bunker by the same Field Engineer takes 427 ticks with Mechanical Expertise, 213 fewer than its 640
/// without.
#[test]
fn with_mechanical_expertise_a_bunker_completes_107_frames_sooner() {
    let (without, with) = (bunker_frames(false), bunker_frames(true));
    assert_eq!((without, with), BUNKER_FRAMES);
    assert_eq!(without - with, 213);
}

/// With Mechanical Expertise, a Twister's Buy Mine takes 107 frames and a Drone Operator's Build Drone 213: pressed
/// together, the mine arrives 106 ticks after the press and the drone 212, counting the press's own tick. The Twister
/// starts with its 3 mines, so it lays one first; the operator's drone is launched and removed.
#[test]
fn with_mechanical_expertise_buy_mine_takes_53_frames_and_build_drone_107() {
    let mut t = gdo(10, |s| {
        (s.spawn(TWISTER, Some(P1), SpawnAt::Point(east_of(10, 15, 0.0)))).spawn(
            OPERATOR,
            Some(P1),
            SpawnAt::Point(east_of(10, 20, 0.0)),
        )
    });
    t.grant_at(2, P1, ME);
    t.at(2, P1, order(&[6], OrderKind::LayMine(east_of(12, 15, 0.0))));
    t.at(2, P1, order(&[7], OrderKind::Launch));
    step_until(&mut t, 600, "a mine laid", |t| stock(t, 6).count == 2);
    assert_eq!(techs(&t), [ME]);
    let [drone] = launched(&t)[..] else {
        panic!("one launch: {:?}", launched(&t));
    };
    let now = t.sim().tick() + 1;
    t.debug_at(now, DebugCommand::Remove { id: drone });
    run_checked(&mut t, now);
    assert_eq!(object(&t, 7).drone, None);

    let pressed = t.sim().tick() + 1;
    t.at(pressed, P1, buy(&[6]));
    t.at(pressed, P1, buy(&[7]));
    let bank = BANK - 25 - 50;
    let mut arrived = [None; 2];
    for _ in 0..400 {
        step_checked(&mut t);
        assert_eq!(bank_crystals(&t), bank, "paid at the presses, once");
        for (n, at) in [6, 7].into_iter().zip(&mut arrived) {
            if at.is_none() && stock(&t, n).buying.is_none() {
                *at = Some(t.sim().tick() - pressed);
            }
        }
    }
    assert_eq!(arrived, [Some(MINE_FRAMES - 1), Some(DRONE_FRAMES.1 - 1)]);
    assert_eq!((stock(&t, 6).count, stock(&t, 7).count), (3, 1));
}

/// A Build Drone under way when Mechanical Expertise completes speeds up from that tick: its work in progress grows by
/// a tick of 320 frames' work at two thirds of the time, ceil(`RATIO_ONE` × 160 / 107), instead of `RATIO_ONE`, and
/// the drone arrives when the work left runs out at that pace.
#[test]
fn a_build_drone_under_way_speeds_up_as_mechanical_expertise_completes() {
    let mut t = gdo(10, |s| {
        s.spawn(OPERATOR, Some(P1), SpawnAt::Point(east_of(10, 20, 0.0)))
    });
    t.at(2, P1, order(&[6], OrderKind::Launch));
    run_checked(&mut t, 2);
    let [drone] = launched(&t)[..] else {
        panic!("one launch: {:?}", launched(&t));
    };
    t.debug_at(3, DebugCommand::Remove { id: drone });
    t.at(4, P1, buy(&[6]));
    let granted = 128;
    t.grant_at(granted, P1, ME);
    let elapsed = |t: &TestSim| stock(t, 6).buying.expect("under way").elapsed;

    run_checked(&mut t, granted - 2);
    let before = elapsed(&t);
    run_checked(&mut t, granted - 1);
    assert_eq!(elapsed(&t) - before, RATIO_ONE, "full speed before the technology");
    let before = elapsed(&t);
    run_checked(&mut t, granted);
    assert_eq!(techs(&t), [ME]);
    let fast = (RATIO_ONE * DRONE_FRAMES.0).div_ceil(DRONE_FRAMES.1);
    assert_eq!(elapsed(&t) - before, fast, "two thirds of the time from its tick");

    let left = DRONE_FRAMES.0 * RATIO_ONE - elapsed(&t);
    let due = granted + left.div_ceil(fast);
    step_until(&mut t, 400, "the drone bought", |t| stock(t, 6).count == 1);
    assert_eq!(t.sim().tick(), due);
}

/// Player 1's Space Crystals.
fn bank_crystals(t: &TestSim) -> u32 {
    bank(t).0
}

/// [`repair_scene`]'s Barracks, its MaxHP, and its repair's HP a tick without the technology: its MaxHP over half
/// its 320 frames (`systems/mechanics/hp_restoration.md > Archetype: Repair`).
const BARRACKS: u32 = 6;
const BARRACKS_HP: f32 = 300.0;
const RATE: f32 = 1.875;
/// Its repairers: a Field Engineer, and a Recruit, which repairs and is not named by the technology.
const FIELD_ENGINEER: u32 = 7;
const RECRUIT: u32 = 8;

/// [`gdo`] with player 1's Barracks on tiles (16, 2) on, a Field Engineer and a Recruit south of it, player 1 granted
/// Mechanical Expertise in tick 2, which has run.
fn repair_scene() -> TestSim {
    let mut t = gdo(10, |s| {
        (s.spawn(ObjectKind::Barracks, Some(P1), tile(16, 2)))
            .spawn(ENGINEER, Some(P1), SpawnAt::Point(east_of(16, 7, 0.0)))
            .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(east_of(18, 7, 0.0)))
    });
    t.grant_at(2, P1, ME);
    run_checked(&mut t, 2);
    assert_eq!(techs(&t), [ME]);
    t
}

/// `sim` saved, with object `n`'s HP set to `hp`, and loaded: damage that no command deals on demand.
fn damaged(sim: &Sim, n: u32, hp: f32) -> Sim {
    let mut state = serde_json::to_value(sim).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let o = objects.iter_mut().find(|o| o["id"] == n).expect("the object is saved");
    o["hp"] = serde_json::json!(hp);
    serde_json::from_value(state).unwrap()
}

/// One tick of `sim` with player 1's `commands`.
fn step(sim: &mut Sim, commands: Vec<Command>) {
    let commands = commands
        .into_iter()
        .map(|command| PlayerCommand { player: P1, command })
        .collect();
    sim.step(&TickInputs { commands });
}

fn hp(sim: &Sim) -> f32 {
    let o = sim.object(id(BARRACKS)).expect("the Barracks stands");
    o.hp.expect("it has HP")
}

fn crystals(sim: &Sim) -> u32 {
    sim.player(P1).expect("in the game").crystals
}

/// Whether `gained` is `rate`, give or take the rounding of an HP in the hundreds.
fn about(gained: f32, rate: f32) -> bool {
    (gained - rate).abs() < 1e-3
}

/// `unit` of `sim` ordered to repair the Barracks, nearly destroyed, and run until it gains `rate` HP a tick; then
/// the Barracks' HP set to `hp`.
fn at_work(sim: &Sim, unit: u32, rate: f32, hp_then: f32) -> Sim {
    let mut sim = damaged(sim, BARRACKS, 1.0);
    let repair = OrderKind::Repair(id(BARRACKS));
    step(&mut sim, vec![order(&[unit], repair)]);
    for _ in 0..600 {
        let before = hp(&sim);
        step(&mut sim, Vec::new());
        if about(hp(&sim) - before, rate) {
            return damaged(&sim, BARRACKS, hp_then);
        }
    }
    panic!("#{unit} never got to work at {rate} HP a tick: {}", hp(&sim));
}

/// Runs `sim` until the Barracks is at its MaxHP, checking that it gains `rate` HP in every tick, its last up to its
/// MaxHP: the ticks it took and the Space Crystals spent.
fn restored(sim: &mut Sim, rate: f32) -> (u32, u32) {
    let bank = crystals(sim);
    for ticks in 1..=600 {
        let before = hp(sim);
        step(sim, Vec::new());
        let now = hp(sim);
        assert!(now <= BARRACKS_HP, "never above its MaxHP: {now}");
        if now == BARRACKS_HP {
            assert!(now - before <= rate + 1e-3, "its last tick: {before} to {now}");
            return (ticks, bank - crystals(sim));
        }
        assert!(about(now - before, rate), "tick {ticks}: {before} to {now}");
    }
    panic!("the Barracks never got back to full: {}", hp(sim));
}

/// With Mechanical Expertise, a Field Engineer repairs the Barracks from 150 to its 300 HP at 2.8125 HP a tick, 1.5
/// times the 1.875 of the repairers' terms, in 54 ticks; it spends 33 Space Crystals where the terms ask 50 (half the
/// Barracks' 200 for the half restored), two thirds of it, in two thirds of the time: the same spend per second.
#[test]
fn with_mechanical_expertise_a_field_engineer_repairs_half_again_as_fast_for_two_thirds_of_the_price() {
    let t = repair_scene();
    let mut sim = at_work(t.sim(), FIELD_ENGINEER, 1.5 * RATE, 150.0);
    let (ticks, spent) = restored(&mut sim, 1.5 * RATE);
    assert_eq!(ticks, 54, "150 HP at 2.8125 a tick");
    assert_eq!(spent, 33, "a third of the Barracks' price, not a half");
}

/// The same player's Recruit, which also repairs (`Job::done_by`) but which Mechanical Expertise doesn't name,
/// repairs the same Barracks at the old pace and price: 1.875 HP a tick, 80 ticks and 50 Space Crystals from 150 to
/// 300.
#[test]
fn a_repairer_the_technology_doesnt_name_keeps_its_pace() {
    let t = repair_scene();
    let mut sim = at_work(t.sim(), RECRUIT, RATE, 150.0);
    assert_eq!(restored(&mut sim, RATE), (80, 50));
}
