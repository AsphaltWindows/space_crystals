//! The Colonists' one-offs Power Cells, Wideband Sensors and Stasis Shield (`factions/colonists/structures/
//! fusion_core.md > Research`, `factions/colonists/structures/relay_array.md > Research`): the energy pools' room, the
//! Observer's sight and detection, and the Shield Battery's Stasis Shield gate. The techs are granted
//! (`TestSim::grant_at`): their research is the other tests'.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, Reject, SimEvent, SpawnAt,
    TICKS_PER_SECOND, Tech, Tick, Vec2, energy,
};

use ObjectKind::{Lancer, Mine, Observer, Psion, Raptor, ShieldBattery, Transporter};

use super::{P1, P2};

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn field(faction2: Faction) -> ScenarioBuilder {
    let map = vec![".".repeat(40); 24].join("\n");
    ScenarioBuilder::new(&map)
        .faction(P1, Faction::Colonists)
        .faction(P2, faction2)
}

fn energy_of(t: &TestSim, n: u32) -> (f32, f32) {
    energy::of(t.sim().object(id(n)).unwrap()).expect("a pool")
}

fn seconds(s: u32) -> Tick {
    (s * TICKS_PER_SECOND) as Tick
}

/// A Shield Battery (1), a Transporter (2) and a Psion (3) of player 1, and a Shield Battery (4) of player 2's, who
/// has no Power Cells.
fn pools() -> TestSim {
    let mut t = field(Faction::Colonists)
        .spawn(ShieldBattery, Some(P1), point(600.0, 400.0))
        .spawn(Transporter, Some(P1), point(700.0, 400.0))
        .spawn(Psion, Some(P1), point(800.0, 400.0))
        .spawn(ShieldBattery, Some(P2), point(900.0, 400.0))
        .start();
    t.without_auto_targeting();
    t
}

/// Power Cells (`factions/colonists/structures/fusion_core.md > Power Cells`): full pools read 200 of 250 after it and
/// regenerate to 250 at their rate raised with it, 0.9375 a second, exactly in units over a second
/// (`systems/mechanics/energy_and_effects.md > Energy pools`); the Psion's and the other player's stay as they were; a
/// new Battery or Transporter starts 50 of 250.
#[test]
fn power_cells_raise_the_transporters_and_the_batteries_energy_to_250() {
    let mut t = pools();
    t.run_until(seconds(200) + 4);
    for n in [1, 2, 3, 4] {
        assert_eq!(energy_of(&t, n), (200.0, 200.0), "full: {n}");
    }
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, Tech::PowerCells);
    t.run_until(now);
    for n in [1, 2] {
        let (now, max) = energy_of(&t, n);
        assert_eq!(max, 250.0);
        assert!((200.0..201.0).contains(&now), "the 50 added empty: {n} {now}");
    }
    assert_eq!(energy_of(&t, 3), (200.0, 200.0), "the Psion is unaffected");
    assert_eq!(energy_of(&t, 4), (200.0, 200.0), "the other player's");
    t.spawn_unit_at(now + 1, ShieldBattery, P1, Vec2::new(600.0, 600.0));
    t.spawn_unit_at(now + 1, Transporter, P1, Vec2::new(700.0, 600.0));
    t.run_until(now + 1);
    assert_eq!(energy_of(&t, 5), (50.0, 250.0), "a new Battery");
    assert_eq!(energy_of(&t, 6), (50.0, 250.0), "a new Transporter");
    let level = |t: &TestSim, n| t.sim().object(id(n)).unwrap().energy.expect("a pool");
    let before = [1, 2].map(|n| level(&t, n));
    t.run_until(now + 1 + seconds(1));
    let gained = [1, 2].map(|n| level(&t, n) - before[n as usize - 1]);
    assert_eq!(gained, [energy::ONE * 15 / 16; 2], "0.9375 a second");
    t.run_until(now + seconds(70));
    for n in [1, 2] {
        assert_eq!(energy_of(&t, n), (250.0, 250.0), "regenerated: {n}");
    }
    assert_eq!(energy_of(&t, 4), (200.0, 200.0));
}

/// An Observer (1) of player 1's with Mines (2 to 5) of player 2's, each Mine's edge 6.5 grid units west of it, 7.5
/// east, 9.5 north and 10.5 south.
fn observer() -> TestSim {
    let (x, y) = (1280.0, 768.0);
    let edge = |gu: f32| gu * 64.0 + 8.0;
    let mut t = field(Faction::Cults)
        .spawn(Observer, Some(P1), point(x, y))
        .spawn(Mine, Some(P2), point(x - edge(6.5), y))
        .spawn(Mine, Some(P2), point(x + edge(7.5), y))
        .spawn(Mine, Some(P2), point(x, y - edge(9.5)))
        .spawn(Mine, Some(P2), point(x, y + edge(10.5)))
        .start();
    t.without_auto_targeting();
    t
}

fn revealed(t: &TestSim) -> Vec<bool> {
    (2..=5)
        .map(|n| t.sim().is_visible(P1, t.sim().object(id(n)).unwrap()))
        .collect()
}

/// `factions/colonists/units/observer.md > Stealth and detection`: an Observer sees and detects 7 grid units, 10 after
/// Wideband Sensors, an Observer made before it too.
#[test]
fn an_observer_sees_and_detects_7_grid_units_and_10_after_wideband_sensors() {
    let mut t = observer();
    t.run_until(3);
    assert_eq!(revealed(&t), [true, false, false, false], "6.5 reveals, 7.5 does not");
    t.grant_at(4, P1, Tech::WidebandSensors);
    t.run_until(6);
    assert_eq!(revealed(&t), [true, true, true, false], "9.5 reveals, 10.5 does not");
}

/// A Shield Battery (1) of player 1's, with a Lancer (2) of its own 24 su south of it and a Raptor (3) of player 2's 20
/// su east of it, in its reach.
fn battery() -> TestSim {
    let mut t = field(Faction::Gdo)
        .spawn(ShieldBattery, Some(P1), point(600.0, 400.0))
        .spawn(Lancer, Some(P1), point(600.0, 480.0))
        .spawn(Raptor, Some(P2), point(700.0, 400.0))
        .start();
    t.without_auto_targeting();
    t
}

const STASIS: OnUnitEffect = OnUnitEffect::Stasis;
const OVERCHARGE: OnUnitEffect = OnUnitEffect::Overcharge;

fn cast(spell: OnUnitEffect, target: u32) -> Ability {
    Ability::CastOn {
        spell,
        target: id(target),
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn press(spell: OnUnitEffect, target: u32) -> Command {
    Command::Ability {
        units: vec![id(1)],
        ability: cast(spell, target),
    }
}

fn queued(spell: OnUnitEffect, target: u32) -> Command {
    Command::Order {
        units: vec![id(1)],
        kind: OrderKind::CastOn {
            spell,
            target: id(target),
        },
        queue: true,
    }
}

fn casts(t: &TestSim, spell: OnUnitEffect) -> usize {
    let cast = |e: &SimEvent| matches!(e, SimEvent::CastOn { spell: s, .. } if *s == spell);
    t.events().iter().filter(|(_, e)| cast(e)).count()
}

/// `factions/colonists/units/shield_battery.md > Stasis Shield` and `core/tech_and_research.md > Tech Gates`: without
/// the research Overcharge casts and Stasis Shield is refused, at the press and queued, nothing spent; once it is
/// researched the Battery already on the map casts it, at the press and queued.
#[test]
fn a_stasis_shield_needs_its_research_and_an_overcharge_does_not() {
    let mut t = battery();
    t.run_until(seconds(70));
    let before = energy_of(&t, 1).0;
    assert!(before >= 100.0, "energy for a Stasis Shield: {before}");
    let refused = Err(Reject::RequiresTech(Tech::StasisShield));
    assert_eq!(validate(&t, press(STASIS, 3)), refused);
    assert_eq!(validate(&t, queued(STASIS, 3)), refused);
    assert_eq!(validate(&t, press(OVERCHARGE, 2)), Ok(()));
    let now = t.sim().tick() + 1;
    t.at(now, P1, press(STASIS, 3));
    t.run_until(now + 1);
    assert_eq!(casts(&t, STASIS), 0);
    assert!(energy_of(&t, 1).0 >= before, "nothing spent");

    t.grant_at(now + 2, P1, Tech::StasisShield);
    t.run_until(now + 2);
    assert_eq!(validate(&t, press(STASIS, 3)), Ok(()));
    t.at(now + 3, P1, press(STASIS, 3));
    t.run_until(now + 4);
    assert_eq!(casts(&t, STASIS), 1);
    assert!(energy_of(&t, 1).0 < before - 90.0, "100 spent");
}

/// A Stasis Shield queued behind a move, after the research, casts when its turn comes.
#[test]
fn a_queued_stasis_shield_casts_at_its_turn_after_the_research() {
    let mut t = battery();
    t.grant_at(2, P1, Tech::StasisShield);
    t.run_until(seconds(70));
    let now = t.sim().tick() + 1;
    let to = OrderKind::Move(sc_sim::Target::Point(Vec2::new(560.0, 400.0)));
    t.order_at(now, P1, &[id(1)], to, false);
    t.at(now, P1, queued(STASIS, 3));
    t.run_until(now + seconds(10));
    assert_eq!(casts(&t, STASIS), 1);
}
