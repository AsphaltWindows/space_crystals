//! The golden game `gdo_mines` (`factions/gdo/units/twister.md > Mines`; `sc_sim::combat::mines`): a Twister lays a
//! mine, an enemy Recruit walks over it, and it blasts.

use std::cell::RefCell;

use super::*;

const TWISTER: ObjectId = ObjectId(3);
const RECRUIT: u32 = 4;
/// The tile the Twister lays its mine on.
const LAY: (i32, i32) = (14, 8);
/// When the Recruit sets off, long after the mine is down.
const WALK: Tick = secs(15.0);
const END: Tick = secs(56.25);

/// What the game saw: the mine and the tick it came into the game, and its blasts (tick, centre, radius).
#[derive(Default)]
struct Log {
    mine: Option<(ObjectId, Tick)>,
    blasts: Vec<(Tick, Vec2, f32)>,
}

thread_local! {
    static LOG: RefCell<Log> = RefCell::default();
}

/// Player 1 has a Deployment Center and a Twister, which starts with three mines; player 2 has a Barracks and a
/// Recruit, 14 tiles east of the Twister's point. At tick 1 the Twister lays a mine (R) at [`LAY`], then drives north
/// (Shift-Move). At [`WALK`] the Recruit walks west across the mine: it sets it off, and the mine blasts 16 frames
/// later and is gone. The Twister's stock holds two mines.
pub(crate) fn gdo_mines() -> Game {
    let builder = ScenarioBuilder::new(&open(30, 16))
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(2, 2)),
        )
        .spawn(ObjectKind::Barracks, Some(P2), SpawnAt::Tile(TilePos::new(25, 2)))
        .spawn(ObjectKind::Twister, Some(P1), at(8, 8))
        .spawn(ObjectKind::Recruit, Some(P2), at(28, 8));
    let lay = point(LAY.0, LAY.1);
    let then = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![TWISTER],
            kind: OrderKind::Move(Target::Point(point(LAY.0, 3))),
            queue: true,
        },
    };
    let commands = vec![
        (1, order(P1, [TWISTER.0], OrderKind::LayMine(lay))),
        (1, then),
        (WALK, order(P2, [RECRUIT], OrderKind::Move(Target::Point(point(4, 8))))),
    ];
    Game {
        scenario: builder.build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                LOG.set(Log::default());
            }
            LOG.with_borrow_mut(|log| {
                if log.mine.is_none() {
                    let laid = sim.objects().find(|o| o.kind == ObjectKind::Mine);
                    log.mine = laid.map(|o| (o.id, tick));
                }
                for e in sim.events() {
                    if let SimEvent::Blast {
                        at,
                        radius,
                        attacker: Some(attacker),
                    } = *e
                        && log.mine.is_some_and(|(mine, _)| mine == attacker)
                    {
                        log.blasts.push((tick, at, radius));
                    }
                }
            });
        },
        expect: |sim| {
            LOG.with_borrow(|log| {
                let (_, laid) = log.mine.expect("a mine laid");
                assert!(laid < WALK, "laid at {laid}, before the Recruit walks");
                let [(tick, at, radius)] = log.blasts[..] else {
                    panic!("one blast: {:?}", log.blasts);
                };
                assert!(tick > WALK && radius == 64.0, "{tick} {radius}");
                assert!(at.distance(point(LAY.0, LAY.1)) < 32.0, "at the point: {at}");
            });
            assert!(sim.objects().all(|o| o.kind != ObjectKind::Mine), "gone");
            let stock = sim.object(TWISTER).and_then(|o| o.stock).expect("the Twister's stock");
            assert_eq!(stock.count, 2);
        },
    }
}
