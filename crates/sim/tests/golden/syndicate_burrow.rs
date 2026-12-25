//! The Subterranean Transport's burrowing golden game (`factions/syndicate/units/subterranean_transport.md > Burrow
//! (ability)`, `> Surface (ability)`): a Transport takes two Guards aboard, burrows, drives underground under player
//! 2's Factory and through a ring of cliffs, surfaces on the plateau inside it, which no ground path reaches, and
//! unloads the Guards there. Player 2 sees it before it burrows, and neither sees nor records it while it is
//! underground. Auto-targeting is off: nobody fights.

use std::cell::RefCell;

use sc_sim::{DebugCommand, SimConfig, secs};

use super::*;

const BURROWED: ObjectKind = ObjectKind::SubterraneanTransportBurrowed;
/// Player 1's Transport (id 1), facing east, and its two Guards, west of it.
const TRANSPORT: ObjectId = ObjectId(1);
const START: Vec2 = Vec2::new(300.0, 608.0);
const GUARDS: [ObjectId; 2] = [ObjectId(2), ObjectId(3)];
/// Player 2's Factory (id 4), on tiles (12, 8) to (14, 10), across the Transport's way east along y = 608, and its
/// Peacekeeper (id 5), which watches the Transport's start.
const FACTORY: TilePos = TilePos::new(12, 8);
/// The ring of cliffs on tiles (26, 6) to (34, 15), its plateau inside, and where the Transport surfaces on it.
const PLATEAU: Vec2 = Vec2::new(1952.0, 640.0);
/// Where it drives to underground: one of its lengths short of [`PLATEAU`], which its Surface drives it on to
/// (`factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length`).
const SHORT: Vec2 = Vec2::new(PLATEAU.x - 128.0, PLATEAU.y);
/// The Guards are sent onto it; it burrows, its move and its Surface queued, and its Unload All after them.
const BOARD: Tick = 2;
const BURROW: Tick = secs(12.5);
const END: Tick = secs(68.75);

/// The game's events of interest so far.
#[derive(Default)]
struct Seen {
    /// Whether player 2 saw the Transport before it burrowed.
    seen_above: bool,
    /// The ticks it was underground, and those of them it was under the Factory.
    underground: u32,
    under_factory: u32,
    /// The tick it was up again, and where.
    up: Option<(Tick, Vec2)>,
    /// The Guards that came out, with their ticks.
    unloaded: Vec<(Tick, ObjectId)>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn queued(units: impl IntoIterator<Item = u32>, kind: OrderKind) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units: units.into_iter().map(ObjectId).collect(),
            kind,
            queue: true,
        },
    }
}

/// A 40 × 24 map of Open Plane with the ring of cliffs round the plateau.
fn map() -> String {
    let mut rows = vec![".".repeat(40); 24];
    for (y, row) in rows.iter_mut().enumerate().take(16).skip(6) {
        let inner = if (7..15).contains(&y) {
            format!("c{}c", ".".repeat(7))
        } else {
            "c".repeat(9)
        };
        *row = format!("{}{inner}{}", ".".repeat(26), ".".repeat(5));
    }
    rows.join("\n") + "\n"
}

/// Player 1 (the Syndicate) has a Subterranean Transport and two Guards; player 2 (the GDO), a Factory across its way
/// and a Peacekeeper on Hold near its start. At [`BOARD`] the Guards board it; at [`BURROW`] it burrows, then drives
/// east underground, under the Factory and through the cliffs, to [`SHORT`], surfaces on [`PLATEAU`] and unloads the
/// Guards behind it.
pub(crate) fn syndicate_burrow() -> Game {
    let builder = ScenarioBuilder::new(&map())
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::SubterraneanTransport, Some(P1), SpawnAt::Point(START))
        .spawn(GUARD, Some(P1), SpawnAt::Point(Vec2::new(180.0, 560.0)))
        .spawn(GUARD, Some(P1), SpawnAt::Point(Vec2::new(180.0, 660.0)))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(FACTORY))
        .spawn(PK, Some(P2), SpawnAt::Point(Vec2::new(500.0, 450.0)));
    let debug = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    };
    let to = |into: ObjectKind| OrderKind::VehicleDeploy { into };
    let commands = vec![
        (1, debug),
        (1, order(P2, [5], OrderKind::Hold)),
        (BOARD, order(P1, GUARDS.map(|id| id.0), OrderKind::Enter(TRANSPORT))),
        (BURROW, order(P1, [TRANSPORT.0], to(BURROWED))),
        (BURROW, queued([TRANSPORT.0], OrderKind::Move(Target::Point(SHORT)))),
        (BURROW, queued([TRANSPORT.0], to(ObjectKind::SubterraneanTransport))),
        (BURROW, queued([TRANSPORT.0], OrderKind::UnloadAll)),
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
                assert!(seen.seen_above, "player 2 saw it above ground");
                // Its drive underground, about 1400 su at 160 su/s, and its Surface's 2 s.
                assert!(seen.underground > 350, "{} ticks underground", seen.underground);
                assert!(
                    seen.under_factory > 20,
                    "{} ticks under the Factory",
                    seen.under_factory
                );
                let (up, at) = seen.up.expect("it surfaced");
                assert!(at.distance(PLATEAU) < 8.0, "on the plateau: {at}");
                assert_eq!(seen.unloaded.len(), 2, "{:?}", seen.unloaded);
                assert!(seen.unloaded.iter().all(|&(tick, _)| tick >= up), "once up");
            });
            let transport = sim.object(TRANSPORT).expect("on the map");
            assert_eq!(transport.kind, ObjectKind::SubterraneanTransport);
            for guard in GUARDS {
                let o = sim.object(guard).expect("out");
                assert!(o.pos.distance(PLATEAU) < 150.0, "{guard:?} on the plateau: {}", o.pos);
            }
        },
    }
}

/// What the game checks after each tick: while the Transport is underground, player 2 neither sees nor records it;
/// where it is, and the Guards that came out of it (the game's doc comment).
fn during(seen: &mut Seen, tick: Tick, sim: &Sim) {
    let Some(o) = sim.object(TRANSPORT) else {
        panic!("tick {tick}: the Transport is gone");
    };
    let vision = sim.vision().player(P2).expect("in the game");
    if o.kind == BURROWED {
        assert!(!sim.is_visible(P2, o), "tick {tick}: hidden from player 2");
        assert!(vision.record(TRANSPORT).is_none(), "tick {tick}: no record of it");
        assert_eq!(sim.passengers(TRANSPORT).len(), 2, "tick {tick}: aboard underground");
        seen.underground += 1;
        let lo = FACTORY.corner();
        let hi = lo + Vec2::splat(3.0 * SU_PER_GU);
        if (lo.x..hi.x).contains(&o.pos.x) && (lo.y..hi.y).contains(&o.pos.y) {
            seen.under_factory += 1;
        }
    } else if seen.underground == 0 {
        seen.seen_above |= sim.is_visible(P2, o);
    } else if seen.up.is_none() {
        seen.up = Some((tick, o.pos));
    }
    for e in sim.events() {
        if let SimEvent::Unloaded { unit, carrier } = *e {
            assert_eq!(carrier, TRANSPORT, "tick {tick}");
            seen.unloaded.push((tick, unit));
        }
    }
}
