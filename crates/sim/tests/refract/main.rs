//! Refract in play (`systems/mechanics/refract.md`; `factions/syndicate/units/assault_bike.md > Refract (ability)`,
//! `factions/syndicate/units/shadebringer.md > Refract (ability)`), through the gate, with its own numbers: the cast
//! hides its unit from the other players for its time (`systems/mechanics/stealth_and_detection.md > Hidden`),
//! untargetable but for their detectors (`systems/mechanics/stealth_and_detection.md > Detection`) and still hit by
//! area damage; firing, another ability or entering the Tunnel Network ends it (`network.rs`); its gate, its cooldown,
//! stasis and the disable (`gate.rs`); the Phantom's and the Specter's, and their air doors (`aircraft.rs`).
//!
//! Every test runs under the invariants of `TestSim`, on 24 × 12 open tiles but for `network.rs`'s and `aircraft.rs`'s Tunnel games.

mod aircraft;
mod gate;
mod network;

use sc_sim::combat::AttackPhase;
use sc_sim::defs::OnSelfEffect;
use sc_sim::refract::{self, RefractEnd};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent, Tick, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BIKE: ObjectKind = ObjectKind::AssaultBike;
/// The cast (D).
const REFRACT: Ability = Ability::CastSelf {
    spell: OnSelfEffect::Refract,
};
/// `systems/mechanics/refract.md > Rules` (every Refract unit's): its time and its cooldown, frames, 4 s and 30 s.
const TIME: Tick = 128;
const COOLDOWN: Tick = 960;
/// Player 1's first unit, at [`AT`].
const UNIT: ObjectId = ObjectId(1);
const AT: Vec2 = Vec2::new(400.0, 320.0);
/// 3 grid units east of [`AT`]: within an Assault Bike's and a Grenadier's Range, beyond the bike's MinRange.
const EAST: Vec2 = Vec2::new(592.0, 320.0);

/// The game: `units` (kind, owner, position) spawned in tick 1 by id from 1, player 1 granted Refract unless not
/// `tech`, auto-targeting off unless `auto`; run to tick 1.
fn game(units: &[(ObjectKind, PlayerId, Vec2)], tech: bool, auto: bool) -> TestSim {
    let mut t = ScenarioBuilder::new(&"........................\n".repeat(12)).start();
    if !auto {
        t.without_auto_targeting();
    }
    for &(kind, owner, at) in units {
        t.spawn_unit_at(1, kind, owner, at);
    }
    t.grant_at(1, P1, sc_sim::defs::Tech::StasisShield);
    if tech {
        t.grant_at(1, P1, sc_sim::defs::Tech::Refract);
    }
    t.run_until(1);
    t
}

/// Whether `id` is hidden from player 2 now.
fn hidden(t: &TestSim, id: ObjectId) -> bool {
    t.sim().hidden_from(t.sim().object(id).expect("alive"), P2)
}

fn refracted(t: &TestSim, id: ObjectId) -> bool {
    refract::holds(t.sim().object(id).expect("alive"))
}

/// The gate's verdict on `player`'s `command` now.
fn validate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

fn cast(units: &[ObjectId]) -> Command {
    Command::Ability {
        units: units.to_vec(),
        ability: REFRACT,
    }
}

fn attack(unit: ObjectId, target: ObjectId) -> Command {
    Command::Order {
        units: vec![unit],
        kind: OrderKind::Attack(target),
        queue: false,
    }
}

/// The Refracts started so far: (tick, unit).
fn starts(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    let start = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Refracted { unit } => Some((*tick, unit)),
        _ => None,
    };
    t.events().iter().filter_map(start).collect()
}

/// The Refracts ended so far: (tick, unit, why).
fn ends(t: &TestSim) -> Vec<(Tick, ObjectId, RefractEnd)> {
    let end = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::RefractEnded { unit, why } => Some((*tick, unit, why)),
        _ => None,
    };
    t.events().iter().filter_map(end).collect()
}

/// An Assault Bike refracted in tick 2 is hidden from player 2 through tick 128 (ticks 2 to 129, its time ending in
/// tick 129's economy phase): player 2's bike's Attack on it is refused, and allowed again once it ends.
#[test]
fn a_refracted_bike_is_hidden_and_untargetable_for_128_frames() {
    let enemy = ObjectId(2);
    let mut t = game(&[(BIKE, P1, AT), (BIKE, P2, EAST)], true, false);
    assert_eq!(validate(&t, P2, attack(enemy, UNIT)), Ok(()), "seen before");
    t.ability_at(2, P1, &[UNIT], REFRACT).run_until(2);
    assert_eq!(starts(&t), [(2, UNIT)]);
    assert!(hidden(&t, UNIT) && refracted(&t, UNIT));
    assert!(validate(&t, P2, attack(enemy, UNIT)).is_err(), "untargetable");
    assert!(
        !t.sim().hidden_from(t.sim().object(UNIT).expect("alive"), P1),
        "its owner sees it"
    );
    t.run_until(2 + TIME - 2);
    assert!(hidden(&t, UNIT), "still hidden in tick {}", t.sim().tick());
    t.run_until(2 + TIME - 1);
    assert!(!hidden(&t, UNIT) && !refracted(&t, UNIT));
    assert_eq!(ends(&t), [(2 + TIME - 1, UNIT, RefractEnd::Time)]);
    assert_eq!(validate(&t, P2, attack(enemy, UNIT)), Ok(()), "seen again");
}

/// With auto-targeting on, player 2's Guard 3 grid units off passes player 1's refracted Shadebringer (which has no
/// weapon) by: it takes no damage while refracted, and is attacked once its Refract ends.
#[test]
fn auto_targeting_passes_a_refracted_unit_by() {
    let mut t = game(&[(ObjectKind::Shadebringer, P1, AT)], true, true);
    let hp = |t: &TestSim| t.sim().object(UNIT).and_then(|o| o.hp).expect("alive");
    let full = hp(&t);
    // The enemy comes once the Shadebringer is hidden.
    t.ability_at(2, P1, &[UNIT], REFRACT)
        .spawn_unit_at(3, ObjectKind::Guard, P2, EAST);
    t.run_until(2 + TIME - 2);
    assert!(hidden(&t, UNIT));
    assert_eq!(hp(&t), full, "untouched while refracted");
    let seen = t.sim().tick() + 1;
    while hp(&t) == full {
        assert!(t.sim().tick() < seen + 400, "attacked once seen\n{}", t.ascii(None));
        t.step();
    }
    assert!(!refracted(&t, UNIT));
}

/// Player 1's bike at [`AT`] and player 2's Prism, a detector (its sight, 6 grid units), 4 grid units off: refracted,
/// the bike is revealed to player 2, who may attack it; player 1's second bike 7 grid units from the Prism stays
/// hidden.
#[test]
fn an_enemy_detector_within_range_reveals_it() {
    let (near, far, prism) = (UNIT, ObjectId(2), ObjectId(3));
    let mut t = game(
        &[
            (BIKE, P1, AT),
            (BIKE, P1, AT - Vec2::new(192.0, 0.0)),
            (ObjectKind::Prism, P2, AT + Vec2::new(256.0, 0.0)),
            (BIKE, P2, EAST + Vec2::new(0.0, 128.0)),
        ],
        true,
        false,
    );
    t.ability_at(2, P1, &[near, far], REFRACT).run_until(4);
    assert!(refracted(&t, near) && refracted(&t, far));
    assert!(!hidden(&t, near), "revealed by the Prism");
    assert!(hidden(&t, far), "beyond the Prism's detection");
    let enemy = ObjectId(4);
    assert_eq!(validate(&t, P2, attack(enemy, near)), Ok(()));
    assert!(validate(&t, P2, attack(enemy, far)).is_err());
    assert!(t.sim().object(prism).is_some());
}

/// Player 2's Grenadier 3 grid units off attacks the ground under player 1's refracted bike: its grenade's burst
/// damages the bike, still refracted.
#[test]
fn a_grenade_bursting_on_it_still_damages_it() {
    let grenadier = ObjectId(2);
    let mut t = game(&[(BIKE, P1, AT), (ObjectKind::Grenadier, P2, EAST)], true, false);
    let hp = |t: &TestSim| t.sim().object(UNIT).and_then(|o| o.hp).expect("alive");
    let full = hp(&t);
    t.ability_at(2, P1, &[UNIT], REFRACT);
    t.order_at(3, P2, &[grenadier], OrderKind::AttackGround(AT), false);
    t.run_until(3);
    while hp(&t) == full {
        assert!(
            t.sim().tick() < 2 + TIME - 1,
            "the grenade hits it while refracted\n{}",
            t.ascii(None)
        );
        t.step();
    }
    assert!(refracted(&t, UNIT) && hidden(&t, UNIT), "still refracted, hit");
}

/// Player 1's bike, given an Attack on player 2's Guard 3 grid units off in tick 2, refracts in tick 3: the Attack
/// carries on, Refract lasting while it aims, and ends in the tick its attack reaches Firing.
#[test]
fn its_shot_ends_it_at_the_firing_and_not_before() {
    let guard = ObjectId(2);
    let mut t = game(&[(BIKE, P1, AT), (ObjectKind::Guard, P2, EAST)], true, false);
    t.at(2, P1, attack(UNIT, guard)).ability_at(3, P1, &[UNIT], REFRACT);
    t.run_until(3);
    assert!(refracted(&t, UNIT));
    let mut aimed = false;
    let fired = loop {
        assert!(
            t.sim().tick() < 2 + TIME - 1,
            "it fires while refracted\n{}",
            t.ascii(None)
        );
        let phase = t
            .sim()
            .object(UNIT)
            .and_then(|o| o.attack.as_ref())
            .and_then(|a| a.phase);
        if let Some(AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. }) = phase {
            aimed = true;
            assert!(refracted(&t, UNIT), "aiming leaves it refracted");
        }
        if !refracted(&t, UNIT) {
            break t.sim().tick();
        }
        t.step();
    };
    assert!(aimed, "it aimed first");
    assert_eq!(ends(&t), [(fired, UNIT, RefractEnd::Fired)]);
    let phase = t
        .sim()
        .object(UNIT)
        .and_then(|o| o.attack.as_ref())
        .and_then(|a| a.phase);
    assert!(
        matches!(phase, Some(AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. })),
        "firing in tick {fired}: {phase:?}"
    );
    let order = (t.sim().object(UNIT).and_then(|o| o.orders.as_ref()))
        .and_then(|o| o.current.as_ref())
        .map(|current| current.order.kind);
    assert_eq!(order, Some(OrderKind::Attack(guard)), "its Attack carries on");
}

/// Player 1's Shadebringer, laying Sludge from tick 2, refracts in tick 3: its Sludge goes off and it is hidden;
/// switching the Sludge on again in tick 4 ends Refract, the Sludge on.
#[test]
fn a_shadebringer_s_sludge_goes_off_and_switching_it_on_ends_refract() {
    let mut t = game(&[(ObjectKind::Shadebringer, P1, AT)], true, false);
    let laying = |t: &TestSim| {
        t.sim()
            .object(UNIT)
            .and_then(|o| o.tanks.as_ref())
            .is_some_and(|k| k.any_on())
    };
    t.ability_at(2, P1, &[UNIT], Ability::Sludge { on: true }).run_until(2);
    assert!(laying(&t), "laying Sludge");
    t.ability_at(3, P1, &[UNIT], REFRACT).run_until(3);
    assert!(!laying(&t) && hidden(&t, UNIT), "Sludge off, hidden");
    t.ability_at(4, P1, &[UNIT], Ability::Sludge { on: true }).run_until(4);
    assert!(laying(&t) && !hidden(&t, UNIT), "Sludge on, seen");
    assert_eq!(ends(&t), [(4, UNIT, RefractEnd::Ability)]);
}

/// Each of the four units with Refract (`systems/mechanics/refract.md > Rules`; the Refract (ability) section of each:
/// `factions/syndicate/units/assault_bike.md`, `factions/syndicate/units/shadebringer.md`,
/// `factions/syndicate/units/phantom.md`, `factions/syndicate/units/specter.md`), cast in tick 2, neither firing nor
/// using an ability, is hidden from player 2 for its 4 s and seen again in tick 129, its time ended; its cast is
/// refused through tick 961, 30 s from the cast, and refracts it again in tick 962.
#[test]
fn each_refract_unit_is_hidden_for_4_s_and_casts_it_again_30_s_from_the_cast() {
    let units = [BIKE, ObjectKind::Shadebringer, ObjectKind::Phantom, ObjectKind::Specter];
    for kind in units {
        let mut t = game(&[(kind, P1, AT)], true, false);
        t.ability_at(2, P1, &[UNIT], REFRACT).run_until(2);
        t.run_until(2 + TIME - 2);
        assert!(hidden(&t, UNIT), "{kind:?}: hidden in tick {}", t.sim().tick());
        t.run_until(2 + TIME - 1);
        assert!(!hidden(&t, UNIT), "{kind:?}: seen in tick {}", t.sim().tick());
        assert_eq!(ends(&t), [(2 + TIME - 1, UNIT, RefractEnd::Time)], "{kind:?}");
        t.run_until(2 + COOLDOWN - 2);
        assert_eq!(
            validate(&t, P1, cast(&[UNIT])),
            Err(Reject::CoolingDown),
            "{kind:?}: for tick 961"
        );
        t.run_until(2 + COOLDOWN - 1);
        assert_eq!(validate(&t, P1, cast(&[UNIT])), Ok(()), "{kind:?}: for tick 962");
        t.ability_at(2 + COOLDOWN, P1, &[UNIT], REFRACT).run_until(2 + COOLDOWN);
        assert_eq!(starts(&t), [(2, UNIT), (2 + COOLDOWN, UNIT)], "{kind:?}");
    }
}

/// Player 1's Shadebringer drives east with its Sludge and its Cover on from tick 2 and refracts in tick 20
/// (`systems/mechanics/refract.md > Rules`, `factions/syndicate/units/shadebringer.md > Refract (ability)`): both
/// toggles go off in that tick and its trail stops at once, nothing laid or laid again from that tick on, its tank
/// draining no more; while refracted, its Cover switched on in tick 40 ends Refract, and it is seen.
#[test]
fn refract_switches_both_toggles_off_and_stops_the_trail_at_once_and_cover_switched_on_ends_it() {
    let mut t = game(&[(ObjectKind::Shadebringer, P1, AT)], true, false);
    let tanks = |t: &TestSim| *t.sim().object(UNIT).and_then(|o| o.tanks.as_ref()).expect("its tank");
    let patches = |t: &TestSim| t.sim().patches().iter().copied().collect::<Vec<_>>();
    let east = OrderKind::Move(sc_sim::Target::Point(Vec2::new(1400.0, AT.y)));
    t.ability_at(2, P1, &[UNIT], Ability::Sludge { on: true });
    t.ability_at(2, P1, &[UNIT], Ability::Cover { on: true });
    t.order_at(2, P1, &[UNIT], east, false).run_until(19);
    assert!(tanks(&t).sludge.on && tanks(&t).smoke.on, "both on");
    let laid = patches(&t);
    assert!(laid.len() > 2, "a trail of each: {laid:?}");
    t.ability_at(20, P1, &[UNIT], REFRACT).run_until(20);
    assert!(hidden(&t, UNIT), "refracted");
    assert!(!tanks(&t).sludge.on && !tanks(&t).smoke.on, "both off");
    assert_eq!(patches(&t), laid, "nothing laid in the cast's tick");
    let used = tanks(&t).used;
    t.run_until(39);
    assert_eq!(
        (patches(&t), tanks(&t).used),
        (laid, used),
        "nothing laid after, nothing drained"
    );
    t.ability_at(40, P1, &[UNIT], Ability::Cover { on: true }).run_until(40);
    assert!(tanks(&t).smoke.on && !hidden(&t, UNIT), "Cover on, seen");
    assert_eq!(ends(&t), [(40, UNIT, RefractEnd::Ability)]);
}

/// Two selected Assault Bikes each refract with one press.
#[test]
fn two_selected_bikes_each_refract() {
    let other = ObjectId(2);
    let mut t = game(&[(BIKE, P1, AT), (BIKE, P1, AT + Vec2::new(0.0, 96.0))], true, false);
    t.at(2, P1, cast(&[UNIT, other])).run_until(2);
    assert_eq!(starts(&t), [(2, UNIT), (2, other)]);
    assert!(hidden(&t, UNIT) && hidden(&t, other));
}
