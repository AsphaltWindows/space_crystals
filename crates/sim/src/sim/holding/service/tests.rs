//! The Carrier's service aboard (`crate::service_aboard`; `factions/colonists/units/carrier.md > Service aboard`) and
//! its Shield Regeneration Aura (`factions/colonists/units/carrier.md > Shield Regeneration Aura`) through the whole
//! sim, with the real defs: player 1's Carrier and Talons, which board it straight off the map, as the tests ask
//! ([`game`], [`board`]); auto-targeting off, so that nothing fights.

use glam::Vec2;

use crate::buffs::BuffKind;
use crate::command::{Command, DebugCommand};
use crate::defs::ObjectKind::{self, Carrier, Lancer, ShieldBattery, Talon};
use crate::defs::Tech;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::network::Place;
use crate::object::Object;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::service_aboard::{self, Charge};
use crate::sim::Sim;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{TICKS_PER_SECOND, Tick, secs};

const P1: PlayerId = PlayerId(1);
const CARRIER: ObjectId = ObjectId(1);
const AT: Vec2 = Vec2::new(1200.0, 700.0);
/// A Talon's whole charge, ticks (`factions/colonists/units/carrier.md > Placeholder stats`).
const CHARGE: u32 = secs(8.0);

/// Player 1's Carrier ([`CARRIER`]) at [`AT`], `talons` of player 1's Talons (2, 3, ...) 200 su east of it, 60 su
/// apart going south, then `extra` at their offsets from it, player 1's: auto-targeting off, a tick in.
fn game(talons: u32, extra: &[(ObjectKind, Vec2)]) -> TestSim {
    let mut b = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(30))
        .faction(P1, Faction::Colonists)
        .spawn(Carrier, Some(P1), SpawnAt::Point(AT));
    for k in 0..talons {
        b = b.spawn(Talon, Some(P1), SpawnAt::Point(AT + Vec2::new(200.0, 60.0 * k as f32)));
    }
    for &(kind, offset) in extra {
        b = b.spawn(kind, Some(P1), SpawnAt::Point(AT + offset));
    }
    let mut t = b.start();
    t.without_auto_targeting();
    t.step();
    t
}

/// Talon `n` of [`game`], from 1.
fn talon(n: u32) -> ObjectId {
    ObjectId(1 + n)
}

/// `units` board the Carrier together, before the next tick: aboard in that order.
fn board(t: &mut TestSim, units: &[ObjectId]) {
    for &id in units {
        assert!(
            t.sim_mut().take_off_map(id, Place::Carrier(CARRIER), true),
            "{id:?} boards"
        );
    }
}

/// Unit `id`, aboard or on the map.
fn unit(t: &TestSim, id: ObjectId) -> &Object {
    let sim = t.sim();
    (sim.held.get(&id).map(|held| &held.object))
        .or_else(|| sim.object(id))
        .unwrap_or_else(|| panic!("{id:?} is in the game"))
}

fn unit_mut(t: &mut TestSim, id: ObjectId) -> &mut Object {
    let sim = t.sim_mut();
    if sim.held.contains_key(&id) {
        &mut sim.held.get_mut(&id).unwrap().object
    } else {
        sim.object_mut(id).unwrap()
    }
}

fn hp(t: &TestSim, id: ObjectId) -> f32 {
    unit(t, id).hp.unwrap()
}

fn shields(t: &TestSim, id: ObjectId) -> f32 {
    unit(t, id).shields.unwrap()
}

fn max_hp() -> f32 {
    Talon.def().max_hp.unwrap()
}

/// Passenger `id`'s charging.
fn charge(t: &TestSim, id: ObjectId) -> Charge {
    t.sim().held[&id].charge
}

fn charged(t: &TestSim, id: ObjectId) -> bool {
    t.sim().held.get(&id).is_some_and(|held| held.charge.is_charged())
}

/// The Overcharge a Charged Talon gains as it leaves the Carrier: the Shield Battery's cast's amount and time.
fn battery_overcharge() -> (f32, u32) {
    service_aboard::overcharge(service_aboard::def_of(Carrier).unwrap()).unwrap()
}

/// The tick `id`'s Overcharge ends after, if it holds one.
fn overcharged_until(t: &TestSim, id: ObjectId) -> Option<Tick> {
    (unit(t, id).buffs.iter())
        .find(|buff| buff.ability == BuffKind::Overcharge)
        .map(|buff| buff.until)
}

/// Steps until `done`, at most `ticks` ticks; panics naming `what` otherwise.
fn step_until(t: &mut TestSim, ticks: u32, what: &str, done: impl Fn(&TestSim) -> bool) {
    for _ in 0..ticks {
        if done(t) {
            return;
        }
        t.step();
    }
    assert!(done(t), "{what}: not within {ticks} ticks");
}

/// A Launch Talons on a point east of the Carrier, given in the next tick, which is run.
fn launch(t: &mut TestSim) {
    let tick = t.sim().tick() + 1;
    let kind = OrderKind::LaunchTalons(Target::Point(AT + Vec2::new(800.0, 0.0)));
    t.at(
        tick,
        P1,
        Command::Order {
            units: vec![CARRIER],
            kind,
            queue: false,
        },
    );
    t.step();
}

/// The tick `id` was launched in, if it was.
fn launched(t: &TestSim, id: ObjectId) -> Option<Tick> {
    (t.events().iter())
        .find_map(|(tick, e)| matches!(*e, SimEvent::TalonLaunched { unit, .. } if unit == id).then_some(*tick))
}

/// What `ids`' Shields gain over a second from 0.
fn shields_gained(t: &mut TestSim, ids: &[ObjectId]) -> Vec<f32> {
    for &id in ids {
        unit_mut(t, id).shields = Some(0.0);
    }
    t.run(TICKS_PER_SECOND);
    ids.iter().map(|&id| shields(t, id)).collect()
}

/// `factions/colonists/units/carrier.md > Shield Regeneration Aura`: a damaged Talon near the Carrier, and the Carrier
/// itself, regenerate their Shields at 6 a second, the natural 4 and its 2; a ground unit beside it at 4.
#[test]
fn the_aura_speeds_its_air_units_and_itself_not_a_ground_unit() {
    let mut t = game(1, &[(Lancer, Vec2::new(-200.0, 0.0))]);
    let lancer = ObjectId(3);
    assert_eq!(shields_gained(&mut t, &[talon(1), CARRIER, lancer]), [6.0, 6.0, 4.0]);
}

/// Beside a Shield Battery too, an air unit within both gains 6 a second, the Battery's field adding nothing for it
/// and the bonus counted once.
#[test]
fn a_shield_battery_beside_it_adds_nothing_more_for_air_units() {
    let mut t = game(1, &[(ShieldBattery, Vec2::new(200.0, 100.0))]);
    assert_eq!(shields_gained(&mut t, &[talon(1)]), [6.0]);
}

/// In stasis the aura gives nothing; Talons aboard gain nothing from it.
#[test]
fn nothing_in_stasis_nor_for_the_talons_aboard() {
    let mut t = game(2, &[]);
    board(&mut t, &[talon(2)]);
    t.sim_mut().stasis(CARRIER, secs(2.0));
    assert_eq!(shields_gained(&mut t, &[talon(1), talon(2)]), [4.0, 0.0]);
    t.run(40);
    assert_eq!(
        shields_gained(&mut t, &[talon(1), talon(2)]),
        [6.0, 0.0],
        "after the stasis"
    );
}

/// `> Repair`: of two damaged Talons, the one longest aboard regains 10 HP a second until it is whole, then the other.
#[test]
fn the_damaged_talon_longest_aboard_is_repaired_first_then_the_next() {
    let mut t = game(2, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(50.0);
    unit_mut(&mut t, talon(2)).hp = Some(50.0);
    board(&mut t, &[talon(1)]);
    t.step();
    board(&mut t, &[talon(2)]);
    t.run(TICKS_PER_SECOND - 1);
    assert!((hp(&t, talon(1)) - 60.0).abs() < 1e-3, "{}", hp(&t, talon(1)));
    assert_eq!(hp(&t, talon(2)), 50.0);
    step_until(&mut t, secs(5.0), "the first is whole", |t| hp(t, talon(1)) >= max_hp());
    assert!(hp(&t, talon(2)) <= 50.0 + 0.3125 + 1e-3, "{}", hp(&t, talon(2)));
    let from = hp(&t, talon(2));
    t.run(TICKS_PER_SECOND);
    assert!(
        (hp(&t, talon(2)) - from - 10.0).abs() < 1e-3,
        "{} from {from}",
        hp(&t, talon(2))
    );
}

/// `> In stasis`: the repair and the charging pause, and go on from where they were after it.
#[test]
fn repair_and_charging_pause_in_stasis() {
    let mut t = game(1, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(50.0);
    board(&mut t, &[talon(1)]);
    t.run(16);
    let (hp_before, charge_before) = (hp(&t, talon(1)), charge(&t, talon(1)));
    assert!(
        matches!(charge_before, Charge::Charging(p) if p.ticks_done() == 16),
        "{charge_before:?}"
    );
    t.sim_mut().stasis(CARRIER, 32);
    t.run(16);
    assert_eq!(
        (hp(&t, talon(1)), charge(&t, talon(1))),
        (hp_before, charge_before),
        "in stasis"
    );
    t.run(40);
    assert!(hp(&t, talon(1)) > hp_before, "repaired after it");
    assert!(
        matches!(charge(&t, talon(1)), Charge::Charging(p) if p.ticks_done() > 16),
        "charged after it"
    );
}

/// Each service picks by its own rule (`crate::service_aboard`; `factions/colonists/units/carrier.md > Service
/// aboard`): one damaged Talon, alone in the hold, gets both services at once.
#[test]
fn a_lone_damaged_talon_is_repaired_and_charged_together() {
    let mut t = game(1, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(50.0);
    board(&mut t, &[talon(1)]);
    t.run(TICKS_PER_SECOND);
    assert!((hp(&t, talon(1)) - 60.0).abs() < 1e-3);
    assert!(matches!(charge(&t, talon(1)), Charge::Charging(p) if p.ticks_done() == TICKS_PER_SECOND));
    t.run(CHARGE - TICKS_PER_SECOND);
    assert!(charged(&t, talon(1)));
}

/// It can leave Charged before it is fully repaired (`factions/colonists/units/carrier.md > Service aboard`): a Talon
/// at 1 HP is Charged after 8 seconds with its repair still under way.
#[test]
fn a_badly_damaged_talon_is_charged_before_it_is_fully_repaired() {
    let mut t = game(1, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(1.0);
    board(&mut t, &[talon(1)]);
    t.run(CHARGE);
    assert!(charged(&t, talon(1)));
    assert!(
        hp(&t, talon(1)) > 1.0 && hp(&t, talon(1)) < max_hp(),
        "{}",
        hp(&t, talon(1))
    );
}

/// `> Charging`: of Talons that board together, a whole one boarded after two damaged ones is Charged first, after
/// 8 seconds; then the first of the damaged, repaired by then, and the second last.
#[test]
fn a_whole_talon_is_charged_first_then_the_next_by_the_rule() {
    let mut t = game(3, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(50.0);
    unit_mut(&mut t, talon(2)).hp = Some(50.0);
    board(&mut t, &[talon(1), talon(2), talon(3)]);
    let charged_all = |t: &TestSim| [1, 2, 3].map(|n| charged(t, talon(n)));
    t.run(CHARGE - 1);
    assert_eq!(charged_all(&t), [false, false, false]);
    t.step();
    assert_eq!(charged_all(&t), [false, false, true], "the whole one first");
    assert!(hp(&t, talon(1)) >= max_hp() && hp(&t, talon(2)) < max_hp());
    t.run(CHARGE);
    assert_eq!(charged_all(&t), [true, false, true], "the first, whole by then");
    t.run(CHARGE);
    assert_eq!(charged_all(&t), [true, true, true]);
}

/// A charge under way runs to its end when a whole Talon boards meanwhile.
#[test]
fn a_charge_under_way_finishes_when_a_whole_talon_boards() {
    let mut t = game(2, &[]);
    unit_mut(&mut t, talon(1)).hp = Some(50.0);
    board(&mut t, &[talon(1)]);
    t.run(20);
    board(&mut t, &[talon(2)]);
    t.run(CHARGE - 20);
    assert!(charged(&t, talon(1)) && charge(&t, talon(2)).is_none());
    t.run(CHARGE);
    assert!(charged(&t, talon(2)));
}

/// Launched mid-charge, a Talon loses its progress: back aboard, its charge takes the whole 8 seconds again.
#[test]
fn launched_mid_charge_its_progress_is_lost() {
    let mut t = game(1, &[]);
    board(&mut t, &[talon(1)]);
    t.run(100);
    launch(&mut t);
    assert!(launched(&t, talon(1)).is_some());
    assert_eq!(overcharged_until(&t, talon(1)), None);
    board(&mut t, &[talon(1)]);
    assert!(charge(&t, talon(1)).is_none());
    t.run(CHARGE - 1);
    assert!(!charged(&t, talon(1)));
    t.step();
    assert!(charged(&t, talon(1)));
}

/// `> Charging`, on leaving: launched Charged, a Talon gains the Battery's Overcharge for its whole time from the
/// launch's tick, its Shields raised by its amount, and is Charged no more; one launched not Charged gains none.
#[test]
fn launched_charged_it_is_overcharged_from_the_launch_one_not_charged_not() {
    let mut t = game(2, &[]);
    board(&mut t, &[talon(1), talon(2)]);
    t.run(CHARGE);
    assert!(charged(&t, talon(1)) && !charged(&t, talon(2)));
    unit_mut(&mut t, talon(1)).shields = Some(10.0);
    launch(&mut t);
    let (amount, time) = battery_overcharge();
    let at = launched(&t, talon(1)).expect("launched");
    assert_eq!(overcharged_until(&t, talon(1)), Some(at + time as Tick));
    assert_eq!(shields(&t, talon(1)), 10.0 + amount);
    let own = Talon.def().max_shields.unwrap();
    assert_eq!(unit(&t, talon(1)).max_shields(), Some(own + amount));
    step_until(&mut t, 40, "the second leaves", |t| launched(t, talon(2)).is_some());
    assert_eq!(overcharged_until(&t, talon(2)), None, "not Charged");
    assert!(t.sim().held.is_empty(), "the marks left with them");
}

/// `> Destroyed`: Charged Talons thrown out gain their Overcharge as they leave; the others none.
#[test]
fn thrown_out_charged_it_is_overcharged() {
    let mut t = game(2, &[]);
    board(&mut t, &[talon(1), talon(2)]);
    t.run(CHARGE);
    let fell = t.sim().tick() + 1;
    t.debug_at(fell, DebugCommand::Remove { id: CARRIER });
    t.step();
    let (_, time) = battery_overcharge();
    assert_eq!(overcharged_until(&t, talon(1)), Some(fell + time as Tick));
    assert_eq!(overcharged_until(&t, talon(2)), None);
}

/// A launch stopped mid-stream: the Talons left aboard keep their mark, and the next launch gives them the Overcharge.
#[test]
fn a_launch_stopped_mid_stream_leaves_the_marks_for_the_next() {
    let mut t = game(3, &[]);
    board(&mut t, &[talon(1), talon(2), talon(3)]);
    t.run(3 * CHARGE);
    assert!([1, 2, 3].iter().all(|&n| charged(&t, talon(n))));
    launch(&mut t);
    let stop = t.sim().tick() + 1;
    t.at(
        stop,
        P1,
        Command::Order {
            units: vec![CARRIER],
            kind: OrderKind::Stop,
            queue: false,
        },
    );
    t.run(40);
    assert!(launched(&t, talon(1)).is_some() && launched(&t, talon(2)).is_none());
    assert!(charged(&t, talon(2)) && charged(&t, talon(3)), "kept aboard");
    launch(&mut t);
    step_until(&mut t, 40, "both leave", |t| launched(t, talon(3)).is_some());
    for n in [2, 3] {
        let at = launched(&t, talon(n)).unwrap();
        assert_eq!(
            overcharged_until(&t, talon(n)),
            Some(at + battery_overcharge().1 as Tick),
            "#{n}"
        );
    }
}

/// A Talon that boards overcharged keeps its Overcharge running aboard, where it wears off: launched not Charged after
/// its end, it comes out with none and its Shields at most its own maximum.
#[test]
fn an_overcharge_boarded_with_wears_off_aboard() {
    let mut t = game(2, &[]);
    t.sim_mut().overcharge(talon(2), 50.0, secs(2.5));
    let own = Talon.def().max_shields.unwrap();
    assert_eq!(shields(&t, talon(2)), own + 50.0);
    // The first takes the charging, so the second leaves not Charged.
    board(&mut t, &[talon(1), talon(2)]);
    t.run(60);
    assert!(overcharged_until(&t, talon(2)).is_some(), "running aboard");
    t.run(40);
    assert_eq!(overcharged_until(&t, talon(2)), None, "worn off aboard");
    assert!(shields(&t, talon(2)) <= own);
    launch(&mut t);
    step_until(&mut t, 40, "the second leaves", |t| launched(t, talon(2)).is_some());
    assert!(!charged(&t, talon(2)) && overcharged_until(&t, talon(2)).is_none());
    assert!(shields(&t, talon(2)) <= own && unit(&t, talon(2)).max_shields() == Some(own));
}

/// Leaving Charged while still overcharged is a recast: its time restarts from the launch, and it doesn't stack.
#[test]
fn leaving_charged_while_overcharged_is_a_recast() {
    let mut t = game(1, &[]);
    t.sim_mut().overcharge(talon(1), 50.0, secs(12.5));
    board(&mut t, &[talon(1)]);
    t.run(CHARGE);
    assert!(charged(&t, talon(1)) && overcharged_until(&t, talon(1)).is_some());
    launch(&mut t);
    let (amount, time) = battery_overcharge();
    let at = launched(&t, talon(1)).unwrap();
    assert_eq!(overcharged_until(&t, talon(1)), Some(at + time as Tick), "restarted");
    let o = unit(&t, talon(1));
    assert_eq!(
        o.buffs
            .iter()
            .filter(|buff| buff.ability == BuffKind::Overcharge)
            .count(),
        1
    );
    let own = Talon.def().max_shields.unwrap();
    assert_eq!(
        (o.max_shields(), o.shields),
        (Some(own + amount), Some(own + amount)),
        "not stacked"
    );
}

/// Gives player 1 `tech` in the next tick, which is run.
fn grant(t: &mut TestSim, tech: Tech) {
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, tech);
    t.step();
}

/// The ticks until `id` is Charged, at most `ticks`.
fn ticks_to_charged(t: &mut TestSim, id: ObjectId, ticks: u32) -> u32 {
    let from = t.sim().tick();
    step_until(t, ticks, "Charged", |t| charged(t, id));
    t.sim().tick() - from
}

/// `factions/colonists/structures/navigation_spire.md > Charge Accelerators`: with it, a Talon boarding the Carrier is
/// Charged 5 seconds after its charge starts, not 8.
#[test]
fn with_charge_accelerators_a_talon_is_charged_in_5_seconds() {
    let mut t = game(1, &[]);
    grant(&mut t, Tech::ChargeAccelerators);
    board(&mut t, &[talon(1)]);
    assert_eq!(ticks_to_charged(&mut t, talon(1), CHARGE), secs(5.0));
}

/// `factions/colonists/structures/navigation_spire.md > Charge Accelerators`: a charge half done as it completes keeps
/// its half and does the rest at the new rate, in 2.5 seconds rather than 4.
#[test]
fn a_charge_half_done_at_charge_accelerators_ends_2_5_seconds_later() {
    let mut t = game(1, &[]);
    board(&mut t, &[talon(1)]);
    t.run(CHARGE / 2);
    assert!(matches!(charge(&t, talon(1)), Charge::Charging(p) if p.ticks_done() == CHARGE / 2));
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, Tech::ChargeAccelerators);
    assert_eq!(ticks_to_charged(&mut t, talon(1), CHARGE), secs(2.5));
}

/// `factions/colonists/structures/navigation_spire.md > Hangar Fabricators`: a Talon at 40 of its 100 HP is whole 6
/// seconds after it boards, and 4 with it (15 HP a second, not 10).
#[test]
fn with_hangar_fabricators_a_talon_at_40_hp_is_whole_in_4_seconds_not_6() {
    for (tech, ticks) in [(None, secs(6.0)), (Some(Tech::HangarFabricators), secs(4.0))] {
        let mut t = game(1, &[]);
        if let Some(tech) = tech {
            grant(&mut t, tech);
        }
        unit_mut(&mut t, talon(1)).hp = Some(40.0);
        board(&mut t, &[talon(1)]);
        t.run(ticks - 1);
        assert!(hp(&t, talon(1)) < max_hp() - 1e-3, "{tech:?}: {}", hp(&t, talon(1)));
        t.step();
        assert!(hp(&t, talon(1)) >= max_hp() - 1e-3, "{tech:?}: {}", hp(&t, talon(1)));
    }
}

/// A game mid-charge, a Talon Charged and another under way, goes on alike after a save, tick by tick; the charge is
/// in the state hash.
#[test]
fn a_game_mid_charge_goes_on_alike_after_a_save() {
    let mut t = game(2, &[]);
    unit_mut(&mut t, talon(2)).hp = Some(50.0);
    board(&mut t, &[talon(1), talon(2)]);
    t.run(CHARGE + 80);
    assert!(charged(&t, talon(1)) && matches!(charge(&t, talon(2)), Charge::Charging(_)));
    let saved = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert_eq!(&loaded, t.sim());
    let mut other = loaded.clone();
    other.held.get_mut(&talon(2)).unwrap().charge = Charge::None;
    assert_ne!(other.state_hash(), loaded.state_hash(), "the charge is hashed");
    for _ in 0..CHARGE {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert!(charged(&t, talon(2)));
}
