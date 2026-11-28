//! The Supply Chopper's airlift golden game (`factions/gdo/units/supply_chopper.md > Unit Transport`,
//! `systems/mechanics/carrying.md > Landing carrier`): four Peacekeepers are sent onto a hovering Chopper, which lands
//! where it is, takes them in and lifts off by itself; an Unload All aimed across the map flies it there, lands it and
//! lets the four out round it, and it takes off again. Auto-targeting is off: nobody fights.

use std::cell::RefCell;

use sc_sim::{DebugCommand, SimConfig, landing};

use super::*;

/// Player 1's Deployment Center (id 1), on tiles (2, 2) to (5, 5), so that it owns a structure all game; player 2's
/// Tunnel (id 2), far off in the north-east; the Chopper (id 3), hovering at [`HOVER`]; the four Peacekeepers (ids 4
/// to 7), south of it.
const CHOPPER: ObjectId = ObjectId(3);
const SQUAD: [ObjectId; 4] = [ObjectId(4), ObjectId(5), ObjectId(6), ObjectId(7)];
const HOVER: Vec2 = Vec2::new(500.0, 700.0);
/// The Peacekeepers are sent onto the Chopper in this tick, and its Unload All is aimed at [`FAR`] in [`UNLOAD`].
const BOARD: Tick = 2;
const UNLOAD: Tick = 400;
const FAR: Vec2 = Vec2::new(2100.0, 1100.0);
const END: Tick = 1300;

#[derive(Default)]
struct Seen {
    /// The ticks the Peacekeepers boarded and came out, in order.
    boarded: Vec<(Tick, ObjectId)>,
    unloaded: Vec<(Tick, ObjectId)>,
    /// The ticks the Chopper touched down, and where, and the ticks it lifted off. It lets the four out and lifts off
    /// in the tick it touches down at [`FAR`], so that no tick's end finds it down there: `out_at` is where it was.
    down: Vec<(Tick, Vec2)>,
    out_at: Option<Vec2>,
    up: Vec<Tick>,
    was_down: bool,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

/// Player 1 (the GDO) has a Chopper hovering at [`HOVER`] and four Peacekeepers; player 2 (the Syndicate) only its
/// Tunnel. At [`BOARD`] the four are sent onto the Chopper (Enter): it lands where it hovers, they walk in, and it
/// takes
/// off by itself once none is on the way. At [`UNLOAD`] an Unload All at [`FAR`] flies it across the map, lands it
/// there and puts the four out round it in one tick, taking off again in the same one.
pub(crate) fn gdo_airlift() -> Game {
    let mut builder = ScenarioBuilder::new(&open(40, 24))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(2, 2)),
        )
        .spawn(ObjectKind::Tunnel, Some(P2), SpawnAt::Tile(TilePos::new(34, 2)))
        .spawn(ObjectKind::SupplyChopper, Some(P1), SpawnAt::Point(HOVER));
    for k in 0..4 {
        let at = Vec2::new(420.0 + 40.0 * k as f32, 800.0);
        builder = builder.spawn(PK, Some(P1), SpawnAt::Point(at));
    }
    let commands = vec![
        (
            1,
            PlayerCommand {
                player: P1,
                command: Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
            },
        ),
        (BOARD, order(P1, SQUAD.map(|id| id.0), OrderKind::Enter(CHOPPER))),
        (UNLOAD, order(P1, [CHOPPER.0], OrderKind::UnloadAllAt(FAR))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            SEEN.with_borrow_mut(|seen| during(seen, tick, sim));
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let mut boarded: Vec<ObjectId> = seen.boarded.iter().map(|&(_, unit)| unit).collect();
                boarded.sort_unstable();
                assert_eq!(boarded, SQUAD, "all four board");
                assert!(seen.boarded.iter().all(|&(tick, _)| (BOARD..UNLOAD).contains(&tick)));
                assert_eq!(seen.unloaded.len(), 4, "{:?}", seen.unloaded);
                let out = seen.unloaded[0].0;
                assert!(seen.unloaded.iter().all(|&(tick, _)| tick == out), "in one tick");
                assert!(out > UNLOAD, "after the flight: {out}");
                let [(first, _)] = seen.down[..] else {
                    panic!("one landing seen: {:?}", seen.down);
                };
                assert!(first < UNLOAD, "the first landing, to load, at {first}");
                assert_eq!(seen.up.len(), 1, "it takes off by itself once loaded: {:?}", seen.up);
                assert!(seen.up[0] < UNLOAD);
                let there = seen.out_at.expect("it unloaded");
                assert!(there.distance(FAR) < 200.0, "across the map: {there}");
            });
            let chopper = sim.object(CHOPPER).expect("the Chopper");
            assert!(!landing::down(chopper), "in the air at the end");
            assert!(sim.passengers(CHOPPER).is_empty(), "no one aboard");
            for unit in SQUAD {
                assert!(sim.object(unit).is_some(), "{unit:?} on the map");
            }
        },
    }
}

/// What the game checks after each tick: who boarded and came out, and the Chopper's touch-downs and lift-offs.
fn during(seen: &mut Seen, tick: Tick, sim: &Sim) {
    for e in sim.events() {
        match *e {
            SimEvent::Boarded { unit, carrier } => {
                assert_eq!(carrier, CHOPPER, "tick {tick}");
                seen.boarded.push((tick, unit));
            }
            SimEvent::Unloaded { unit, carrier } => {
                assert_eq!(carrier, CHOPPER, "tick {tick}");
                seen.unloaded.push((tick, unit));
                seen.out_at = sim.object(CHOPPER).map(|o| o.pos);
            }
            _ => {}
        }
    }
    let chopper = sim.object(CHOPPER).expect("the Chopper");
    let down = landing::down(chopper);
    if down && !seen.was_down {
        seen.down.push((tick, chopper.pos));
    }
    if !down && seen.was_down {
        seen.up.push(tick);
    }
    seen.was_down = down;
}
