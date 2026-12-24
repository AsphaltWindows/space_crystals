//! The Syndicate's Sonic Grenade golden game (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`,
//! `factions/syndicate/structures/vault.md`): two Guards throw their grenades at a clump of player 2's Grenadiers with
//! a Shadebringer among them, one at once and one Shift-queued behind a move. Each burst slows the Grenadiers in its
//! circle for 5 s and never the vehicle; the throw spends the Guard's one grenade, so its next R is refused
//! (`Reject::NoSonicGrenade`). The first Guard enters its Tunnel Network, where the Vault rearms it, comes out
//! carrying its grenade again and throws it.

use std::cell::RefCell;

use sc_sim::secs;

use sc_sim::buffs::BuffKind;
use sc_sim::defs::AreaAbility;
use sc_sim::grenades::carries;
use sc_sim::{Reject, TunnelCommand};

use super::*;

// The objects, by id: 1 player 1's Tunnel, on tiles (12, 10) to (15, 13), Side A north, 2 its Vault on tiles (16, 14)
// to (17, 15), 3 player 2's Hideout (so that player 2 owns a structure all game), 4 and 5 player 1's Guards, 6
// player 2's Shadebringer, 7 to 10 its Grenadiers.
const TUNNEL: ObjectId = ObjectId(1);
const FIRST: ObjectId = ObjectId(4);
const SECOND: ObjectId = ObjectId(5);
const VEHICLE: ObjectId = ObjectId(6);
const GRENADIERS: [ObjectId; 4] = [ObjectId(7), ObjectId(8), ObjectId(9), ObjectId(10)];
const SONIC: AreaAbility = AreaAbility::SonicGrenade;
/// The slow's time, 5 s (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`).
const SLOW: Tick = secs(5.0);
/// The circle of a burst, su.
const RADIUS: f32 = 64.0;
/// Where the Guards are on the Tunnel's entry path, the point the clump stands on, and where the second Guard
/// moves to before it throws.
const ENTRY: Vec2 = Vec2::new(866.0, 640.0 - 20.5 - 1.0 / 64.0);
const CLUMP: Vec2 = Vec2::new(700.0, 450.0);
const STEP: Vec2 = Vec2::new(800.0, 500.0);
/// The first Guard throws at once. The second moves first, and throws when it gets there. The first is checked
/// for a refusal at [`REFUSED`], sent into the Tunnel at [`GO_IN`], ejected at [`EJECT`] and throws again at
/// [`AGAIN`].
const THROW: Tick = 2;
const REFUSED: Tick = secs(0.625);
const GO_IN: Tick = secs(1.25);
const EJECT: Tick = secs(15.0);
const AGAIN: Tick = secs(15.625);
const END: Tick = secs(35.0);

#[derive(Default, Debug)]
struct Seen {
    /// The grenades thrown: (tick, thrower).
    launches: Vec<(Tick, ObjectId)>,
    /// The bursts: (tick, centre).
    bursts: Vec<(Tick, Vec2)>,
    /// The tick the first Guard came into the network, and whether it carried its grenade then.
    entered: Option<(Tick, bool)>,
    /// The Grenadiers slowed in each burst's tick.
    slowed: Vec<usize>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn p1(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn throw(unit: ObjectId) -> Command {
    Command::Cast {
        casters: vec![unit],
        ability: SONIC,
        at: CLUMP,
    }
}

/// Whether `id` holds the Sonic Grenade's slow, and until when.
fn slow_until(sim: &Sim, id: ObjectId) -> Option<Tick> {
    let o = sim.object(id).expect("alive");
    o.buffs
        .iter()
        .find(|b| b.ability == BuffKind::Area(SONIC))
        .map(|b| b.until)
}

/// Player 1 plays the Syndicate with a Tunnel, a Vault and two Guards north of the Tunnel's entry; player 2 the
/// Syndicate too, its four Grenadiers (heavy infantry) and a Shadebringer (a vehicle) in a clump 240 su west of them,
/// the Grenadiers 20 su east and west of its centre and 52 su north and south, all idle. In [`THROW`] the first Guard
/// throws at the clump and the second moves east and, Shift-queued, throws from there: each burst, 1.875 s after its
/// throw, slows the Grenadiers in its 64 su circle until 5 s on, and never the Shadebringer, which stands at its
/// centre; the slow is held exactly while the last burst's 5 s last. At [`REFUSED`] the first Guard's R is refused. At
/// [`GO_IN`] it enters the Tunnel Network, empty; the Vault rearms it there, and at [`EJECT`] it comes out carrying its
/// grenade, and at [`AGAIN`] it is ordered to throw it again at the clump: where it came out the clump is within the
/// Guard's Range of 4, so it throws in that same tick.
pub(crate) fn syndicate_grenade() -> Game {
    let mut builder = ScenarioBuilder::new(&open(64, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(TilePos::new(16, 14)))
        .spawn(ObjectKind::Hideout, Some(P2), SpawnAt::Tile(TilePos::new(50, 18)))
        .spawn(
            ObjectKind::Guard,
            Some(P1),
            SpawnAt::Point(ENTRY - Vec2::new(0.0, 42.0)),
        )
        .spawn(
            ObjectKind::Guard,
            Some(P1),
            SpawnAt::Point(ENTRY - Vec2::new(0.0, 87.0)),
        )
        .spawn(ObjectKind::Shadebringer, Some(P2), SpawnAt::Point(CLUMP));
    // Two north of the Shadebringer and two south, clear of its 104 × 60 su and within the burst's 64 su circle.
    for d in [(-22.5, -52.0), (22.5, -52.0), (-22.5, 52.0), (22.5, 52.0)] {
        builder = builder.spawn(
            ObjectKind::Grenadier,
            Some(P2),
            SpawnAt::Point(CLUMP + Vec2::new(d.0, d.1)),
        );
    }
    let queued_throw = p1(Command::Order {
        units: vec![SECOND],
        kind: OrderKind::ThrowGrenade { at: CLUMP },
        queue: true,
    });
    let eject = p1(Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject {
            kind: ObjectKind::Guard,
        },
    });
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (1, p1(Command::Debug(DebugCommand::SetAutoTargeting { on: false }))),
            (THROW, p1(throw(FIRST))),
            (THROW, order(P1, [SECOND.0], OrderKind::Move(Target::Point(STEP)))),
            (THROW, queued_throw),
            (GO_IN, order(P1, [FIRST.0], OrderKind::Enter(TUNNEL))),
            (EJECT, eject),
            (AGAIN, p1(throw(FIRST))),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            if tick == REFUSED {
                assert_eq!(
                    sim.validate(&p1(throw(FIRST))),
                    Err(Reject::NoSonicGrenade),
                    "R refused after the throw"
                );
            }
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    match *e {
                        SimEvent::ProjectileLaunched { shooter, .. } => seen.launches.push((tick, shooter)),
                        SimEvent::Cast { ability: SONIC, at, .. } => seen.bursts.push((tick, at)),
                        _ => {}
                    }
                }
                if seen.entered.is_none()
                    && let Some(held) = sim.held_unit(FIRST)
                {
                    seen.entered = Some((tick, carries(&held.object)));
                }
                let burst = seen.bursts.last().map(|b| b.0);
                if burst == Some(tick) {
                    let (_, at) = seen.bursts[seen.bursts.len() - 1];
                    let mut slowed = 0;
                    for grenadier in GRENADIERS {
                        let near = sim.object(grenadier).expect("alive").pos.distance(at) <= RADIUS;
                        let until = slow_until(sim, grenadier);
                        assert_eq!(until, near.then_some(tick + SLOW), "tick {tick}: {grenadier:?}");
                        slowed += usize::from(near);
                    }
                    seen.slowed.push(slowed);
                }
                // The slow works through tick `until - 1`, and the buff is gone from the state at its end.
                if let Some(burst) = burst {
                    for grenadier in GRENADIERS {
                        let held = slow_until(sim, grenadier).is_some();
                        assert_eq!(held, tick + 1 < burst + SLOW, "tick {tick}: {grenadier:?} slowed");
                    }
                }
                assert_eq!(slow_until(sim, VEHICLE), None, "tick {tick}: a vehicle isn't slowed");
            });
            if tick == EJECT - 1 {
                let held = sim.held_unit(FIRST).expect("still in the network");
                assert!(carries(&held.object), "the Vault rearmed it");
            }
            if tick == AGAIN - 1 {
                assert!(sim.held_unit(FIRST).is_none(), "out of the network");
                assert_eq!(sim.validate(&p1(throw(FIRST))), Ok(()), "its R passes the gate again");
            }
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let throwers: Vec<ObjectId> = seen.launches.iter().map(|l| l.1).collect();
                assert_eq!(throwers, [FIRST, SECOND, FIRST], "{:?}", seen.launches);
                assert_eq!(seen.launches[0].0, THROW);
                assert_eq!(
                    seen.launches[2].0, AGAIN,
                    "the clump is within the Range of 4 where it came out, so it throws in the tick it is ordered"
                );
                assert_eq!(seen.bursts.len(), 3, "{:?}", seen.bursts);
                assert!(seen.bursts.iter().all(|b| b.1 == CLUMP));
                assert_eq!(seen.slowed, [4, 4, 4], "all four Grenadiers in each circle");
                let entered = seen.entered.expect("the first Guard went in");
                assert!(!entered.1, "it went in without its grenade: {entered:?}");
                assert!(seen.bursts[2].0 + SLOW <= END, "the last slow ended: {:?}", seen.bursts);
            });
            let first = sim.object(FIRST).expect("the first Guard is out");
            assert!(first.grenade_thrown, "and has thrown its grenade once more");
        },
    }
}
