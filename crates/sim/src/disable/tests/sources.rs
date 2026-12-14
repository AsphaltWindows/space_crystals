//! The Disabled state with a timed source beside the tether (`crate::disabled`; `systems/mechanics/disabled.md >
//! Duration and overlap`), the timed source applied by hand (`Sim::disable_for`) between ticks, so that it holds the
//! vehicle for one tick less than its duration; with both sources at once, the invariants checked after each tick.

use super::*;
use crate::disabled::Disabled;

/// The timed sources' ends in `events`.
fn timed_ends_in(events: &[SimEvent]) -> Vec<(ObjectId, DisableEnd)> {
    (events.iter())
        .filter_map(|event| match event {
            SimEvent::TimedDisableEnded { unit, why } => Some((*unit, *why)),
            _ => None,
        })
        .collect()
}

/// A timed source of `duration` on `unit` from this tick, with its event; its last tick the one before `until`.
fn disable_for(sim: &mut Sim, unit: ObjectId, duration: u32) -> u32 {
    assert!(sim.disable_for(unit, duration), "disabled");
    let until = sim.disabled_of(unit).unwrap().timed.unwrap();
    assert!(sim.events().contains(&SimEvent::TimedDisable { unit, until }));
    until
}

/// `systems/mechanics/disabled.md > Who can be disabled`, `> What it does`: a timed source stops a moving vehicle dead
/// for its time, counts down to its release, ends with its event, once, and the vehicle moves on from the next tick;
/// infantry it can't disable.
#[test]
fn a_timed_source_stops_a_vehicle_for_its_time_and_releases_it() {
    let (_defs, mut sim) = bike_game();
    assert!(!sim.disable_for(CASTER, TIME), "infantry");
    assert_eq!(sim.disabled_of(CASTER), None);
    let to = Vec2::new(1200.0, 300.0);
    step(&mut sim, vec![move_to(P2, BIKE, to)]);
    run(&mut sim, 5);
    let until = disable_for(&mut sim, BIKE, TIME);
    assert_eq!(sim.tether_of(BIKE), None);
    assert_eq!(sim.object(BIKE).unwrap().mover.as_ref().unwrap().velocity, Vec2::ZERO);
    let still = pos(&sim, BIKE);
    let events = step_until(&mut sim, TIME, |sim, events| {
        assert_eq!(pos(sim, BIKE), still, "held, tick {}", sim.tick());
        match sim.disabled_left(BIKE) {
            Some(left) => assert_eq!(left, until - sim.tick()),
            None => assert_eq!(sim.tick() + 1, until, "released in its last tick"),
        }
        assert_eq!(timed_ends_in(events).is_empty(), sim.disabled_of(BIKE).is_some());
        sim.disabled_of(BIKE).is_none()
    });
    assert_eq!(timed_ends_in(&events), vec![(BIKE, DisableEnd::Time)]);
    step(&mut sim, Vec::new());
    assert_ne!(pos(&sim, BIKE), still, "under way from the next tick");
    assert!(timed_ends_in(sim.events()).is_empty(), "once");
}

/// `systems/mechanics/disable.md > Rules`, Fixed duration: a vehicle a timed source disables refuses a tether.
#[test]
fn a_vehicle_under_a_timed_source_refuses_a_tether() {
    let (_defs, mut sim) = bike_game();
    disable_for(&mut sim, BIKE, TIME);
    let press = cast(P1, CASTER, BIKE, false);
    assert_eq!(sim.validate(&press), Err(Reject::TargetDisabled));
    step(&mut sim, vec![press]);
    assert_eq!(sim.tether_of(BIKE), None);
    assert_eq!(sim.ability_cooldown(CASTER, DISABLE), None, "nothing spent");
}

/// `systems/mechanics/disabled.md > Duration and overlap`: a timed source added to a tethered vehicle, longer than the
/// tether; the caster walked past the leash ends the tether alone, and the vehicle stays held until the timed source
/// ends.
#[test]
fn the_leash_breaking_leaves_a_longer_timed_source_holding() {
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(800.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, at(1100.0, 850.0)),
        (ObjectKind::AssaultBike, P2, at(1200.0, 700.0)),
    ]);
    let quiet = crate::command::DebugCommand::SetAutoTargeting { on: false };
    let quiet = PlayerCommand {
        player: P1,
        command: Command::Debug(quiet),
    };
    step(&mut sim, vec![quiet]);
    cast_now(&mut sim, CASTER, BIKE);
    let tether = sim.tether_of(BIKE).unwrap();
    let end = disable_for(&mut sim, BIKE, 2 * TIME);
    let both = sim.disabled_of(BIKE).unwrap();
    assert_eq!((both.tether, both.until()), (Some(tether), end), "both sources");
    step(&mut sim, vec![move_to(P2, BIKE, Vec2::new(1200.0, 300.0))]);
    let still = pos(&sim, BIKE);
    step(&mut sim, vec![move_to(P1, CASTER, Vec2::new(40.0, 700.0))]);
    let events = step_until(&mut sim, TIME, |sim, _| sim.tether_of(BIKE).is_none());
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Leash)]);
    assert!(sim.tick() + 1 < tether.until, "by the leash, before its time");
    assert_eq!(
        sim.disabled_of(BIKE).map(|d| d.tether),
        Some(None),
        "the timed source holds it"
    );
    let held = |sim: &Sim| assert_eq!(pos(sim, BIKE), still, "held, tick {}", sim.tick());
    until(&mut sim, 2 * TIME, |sim| sim.disabled_of(BIKE).is_none(), held);
    assert_eq!(timed_ends_in(sim.events()), vec![(BIKE, DisableEnd::Time)]);
    assert_eq!(sim.tick() + 1, end, "released at the timed source's end");
    step(&mut sim, Vec::new());
    assert_ne!(pos(&sim, BIKE), still, "under way from the next tick");
}

/// `systems/mechanics/disabled.md > Duration and overlap`: a timed source shorter than the tether ends, the tether
/// holding the vehicle on to its own time.
#[test]
fn a_timed_source_ending_first_leaves_the_tether_holding() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    let tether = sim.tether_of(BIKE).unwrap();
    disable_for(&mut sim, BIKE, TIME / 4);
    let ended = |sim: &Sim| !timed_ends_in(sim.events()).is_empty();
    until(&mut sim, TIME, ended, |sim| assert!(sim.disabled_of(BIKE).is_some()));
    assert_eq!(timed_ends_in(sim.events()), vec![(BIKE, DisableEnd::Time)]);
    let left = sim.disabled_of(BIKE).unwrap();
    assert_eq!((left.tether, left.timed), (Some(tether), None), "the tether holds it");
    let events = step_until(&mut sim, TIME, |sim, _| sim.disabled_of(BIKE).is_none());
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Time)]);
    assert_eq!(sim.tick() + 1, tether.until, "at the tether's time");
}

/// `systems/mechanics/disabled.md > Duration and overlap`: stasis ends both sources at once, each with its event.
#[test]
fn stasis_ends_every_source() {
    const RIFLE: ObjectId = ObjectId(4);
    let _stasis = with_cast(ObjectKind::RifleLegionnaire, OnUnitEffect::Stasis, CastTargets::Any, 30);
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    disable_for(&mut sim, BIKE, 2 * TIME);
    let events = step(&mut sim, vec![cast_by(P1, RIFLE, OnUnitEffect::Stasis, BIKE)]);
    assert!(sim.stasis_of(BIKE).is_some(), "the stasis cast");
    assert_eq!(sim.disabled_of(BIKE), None, "ended at the cast");
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Stasis)]);
    assert_eq!(timed_ends_in(&events), vec![(BIKE, DisableEnd::Stasis)]);
    assert!(!sim.disable_for(BIKE, TIME), "nothing disables a unit in stasis");
}

/// A tether alone is written as it was before there were other sources; both sources survive save and load.
#[test]
fn the_state_in_files() {
    let tether = Tether {
        caster: CASTER,
        until: 40,
    };
    let alone = serde_json::to_value(Disabled::from(tether)).unwrap();
    assert_eq!(alone, serde_json::to_value(tether).unwrap());
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    disable_for(&mut sim, BIKE, 2 * TIME);
    let loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.disabled_of(BIKE), sim.disabled_of(BIKE));
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// `systems/mechanics/disabled.md > What it does`: player 2's Bike on an Attack, disabled by either source, keeps its
/// order, and engages its target again as it is released (both shut it down alike, `Sim::shut_down`).
#[test]
fn an_attack_resumes_after_either_source() {
    const RIFLE: ObjectId = ObjectId(4);
    for timed in [true, false] {
        let (_defs, mut sim) = bike_game();
        let attack = PlayerCommand {
            player: P2,
            command: Command::Order {
                units: vec![BIKE],
                kind: OrderKind::Attack(RIFLE),
                queue: false,
            },
        };
        step(&mut sim, vec![attack]);
        run(&mut sim, 5);
        let on_it = |sim: &Sim| {
            let o = sim.object(BIKE).unwrap();
            let order = o
                .orders
                .as_ref()
                .and_then(|orders| orders.current.as_ref())
                .map(|c| c.order.kind);
            (order, o.attack.as_ref().and_then(|attack| attack.target))
        };
        assert_eq!(
            on_it(&sim),
            (Some(OrderKind::Attack(RIFLE)), Some(RIFLE)),
            "on its target"
        );
        if timed {
            disable_for(&mut sim, BIKE, TIME);
        } else {
            cast_now(&mut sim, CASTER, BIKE);
        }
        until(&mut sim, TIME + 1, |sim| sim.disabled_of(BIKE).is_none(), |_| {});
        assert_eq!(
            on_it(&sim).0,
            Some(OrderKind::Attack(RIFLE)),
            "timed {timed}: its order kept"
        );
        step(&mut sim, Vec::new());
        assert_eq!(
            on_it(&sim),
            (Some(OrderKind::Attack(RIFLE)), Some(RIFLE)),
            "timed {timed}: on it again"
        );
    }
}
