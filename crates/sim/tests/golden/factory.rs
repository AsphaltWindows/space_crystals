//! The GDO's vehicles golden game (`factions/gdo/structures/factory.md`, `factions/gdo/units/raptor.md`,
//! `factions/gdo/units/twister.md`): a Factory trains two Raptors and two Twisters, which drive out of its doorway on
//! side B and park round its default rally point, then attack-move onto player 2's
//! Recruits and Sparrows: the Raptors' homing missiles, which hit ground and air, kill two of the Recruits, and the
//! Twisters' machine guns, which hit air alone, the Sparrows.

use std::cell::RefCell;

use sc_sim::shape::Shape;
use sc_sim::{DebugCommand, Object, SimConfig, secs};

use super::*;

// The objects, by id: 1 player 1's Deployment Center, on tiles (2, 7) to (5, 10), whose Power runs the Factory; 2 the
// Factory; 3 player 2's Storage, far off in the south-east, so that player 2 owns a structure all game
// (`core/game_rules.md > Defeat Condition`); 4 to 7 player 2's Recruits and 8 and 9 its Sparrows, on Hold, circling
// over them; 10 to 13 the vehicles, as they come out.
/// Player 1's Factory, on tiles (8, 8) to (10, 10), unturned: its exit, side B, to the east (x 704), the middle of
/// which is [`EXIT`].
const FACTORY: ObjectId = ObjectId(2);
const RECRUITS: [u32; 4] = [4, 5, 6, 7];
const SPARROWS: [u32; 2] = [8, 9];
const VEHICLES: [u32; 4] = [10, 11, 12, 13];
/// The middle of side B, where a vehicle appears, half inside, facing east.
const EXIT: Vec2 = Vec2::new(704.0, 608.0);
/// The Factory's default rally point, 3 grid units out of side B.
const RALLY: Vec2 = Vec2::new(EXIT.x + 3.0 * SU_PER_GU, EXIT.y);
/// What the Factory makes, in its queue's order, all four queued in tick 1: a Raptor, a Twister, a Raptor and a
/// Twister.
const KINDS: [ObjectKind; 4] = [
    ObjectKind::Raptor,
    ObjectKind::Twister,
    ObjectKind::Raptor,
    ObjectKind::Twister,
];
/// The tick each comes out in: a Raptor 480 frames after the start of its production, a Twister 480
/// (`factions/gdo/structures/factory.md > Produces`), each started in the tick after the one before came out.
const OUT: [Tick; 4] = [480, 960, 1440, 1920];
/// The four attack-move onto player 2's units from this tick on, parked by then.
const ATTACK: Tick = secs(72.5);
/// Where they attack-move to: past player 2's Recruits.
const ONTO: (i32, i32) = (33, 9);
/// The game's last tick.
const END: Tick = secs(100.0);
/// Player 2's Recruits stand this far west of their tiles' centres: a quarter grid unit.
const WEST: Vec2 = Vec2::new(16.0, 0.0);

/// The hits of the game so far: by the Raptors on the Recruits and on the Sparrows, by the Twisters on the Sparrows,
/// and on the vehicles by each of player 2's kinds (as the game plays: the Raptors' missiles hit the Recruits 15 times
/// and kill two of the four, which reach the vehicles and strike them, and the Twisters' rounds the two Sparrows,
/// which never come within their Range of 3 grid units of a vehicle; the Raptors hit neither Sparrow).
#[derive(Default)]
struct Hits {
    raptor_on_recruits: u32,
    raptor_on_sparrows: u32,
    twister_on_sparrows: u32,
    by_recruits: u32,
    by_sparrows: u32,
}

thread_local! {
    static HITS: RefCell<Hits> = RefCell::new(Hits::default());
}

/// Player 1's `command`.
fn p1(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

/// Player 1 plays the GDO with a Deployment Center and a Factory, whose Power -30 the Deployment Center's +30 covers,
/// and gets by a debug command the four vehicles' 650 Space Crystals and the Twisters' 2 Supplies (set over the GDO's
/// starting 1). Player 2 plays the Cults: four Recruits stand 18 grid units east of the Factory, less
/// [`WEST`],
/// and two Sparrows hold over them. At tick 1 the Factory queues its four vehicles ([`KINDS`]): each comes out at its
/// tick of [`OUT`], half inside the middle of side B and facing east, and drives to the default rally point; the first
/// stops on it, and each of the others, the point taken, parks at the free spot nearest it. At
/// [`ATTACK`] the four attack-move east: the Raptors' missiles kill two of the Recruits, the Twisters' machine guns,
/// which hit air alone, the Sparrows: a Raptor whose Recruit runs in inside the circles it turns on drives straight on
/// to come round onto it (`orders::aim`). Recruits 5 and 7 stand at the end, a Raptor held on a parked Twister on its
/// way round to them ([`gdo_vehicles_all_fall`]).
pub(crate) fn gdo_vehicles() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(2, 7)),
        )
        .spawn(ObjectKind::Factory, Some(P1), SpawnAt::Tile(TilePos::new(8, 8)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(36, 17)))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(point(28, 8) - WEST))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(point(28, 10) - WEST))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(point(29, 9) - WEST))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(point(30, 10) - WEST))
        .spawn(ObjectKind::Sparrow, Some(P2), at(29, 6))
        .spawn(ObjectKind::Sparrow, Some(P2), at(29, 12));
    let bank = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 650,
        supplies: 2,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let train = |kind| {
        p1(Command::Production {
            objects: vec![FACTORY],
            command: ProductionCommand::Train(kind),
        })
    };
    let mut commands = vec![(1, bank)];
    commands.extend(KINDS.map(|kind| (1, train(kind))));
    commands.push((1, order(P2, SPARROWS, OrderKind::Hold)));
    commands.push((
        ATTACK,
        order(P1, VEHICLES, OrderKind::AttackMove(point(ONTO.0, ONTO.1))),
    ));
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                HITS.set(Hits::default());
                let bank = sim.player(P1).map(|p| (p.crystals, p.supplies));
                assert_eq!(bank, Some((0, 0)), "the four paid");
            }
            let produced: Vec<ObjectId> = (sim.events().iter())
                .filter_map(|e| match *e {
                    SimEvent::UnitProduced { producer, unit } if producer == FACTORY => Some(unit),
                    _ => None,
                })
                .collect();
            match OUT.iter().position(|&at| at == tick) {
                Some(i) => {
                    let id = ObjectId(VEHICLES[i]);
                    assert_eq!(produced, [id], "tick {tick}");
                    let o = sim.object(id).expect("out");
                    assert_eq!((o.kind, o.pos, o.facing), (KINDS[i], EXIT, 0.0), "tick {tick}");
                }
                None => assert_eq!(produced, [], "tick {tick}"),
            }
            if tick == ATTACK - 1 {
                let parked: Vec<&Object> = VEHICLES.iter().map(|&n| sim.object(ObjectId(n)).unwrap()).collect();
                assert!(parked[0].pos.distance(RALLY) < 1.0, "the first on the point");
                for (i, o) in parked.iter().enumerate() {
                    let mover = o.mover.as_ref().expect("a vehicle");
                    assert_eq!((mover.momentum, mover.exit), (Vec2::ZERO, None), "{i}: parked");
                    let reach = o.def().half_extents().unwrap().length();
                    assert!(
                        o.pos.distance(RALLY) <= 3.0 * SU_PER_GU + reach,
                        "{i} round it: {}",
                        o.pos
                    );
                    for other in &parked[i + 1..] {
                        assert!(
                            !Shape::of(o).overlaps(&Shape::of(other)),
                            "{:?} and {:?}",
                            o.id,
                            other.id
                        );
                    }
                }
            }
            let kind_of = |id: ObjectId| sim.object(id).map(|o| o.kind);
            HITS.with_borrow_mut(|hits| {
                for e in sim.events() {
                    let SimEvent::Hit { attacker, target, .. } = *e else {
                        continue;
                    };
                    assert!(tick > ATTACK, "tick {tick}: no fight before the attack: {e:?}");
                    let by_vehicle = VEHICLES.contains(&attacker.0);
                    match (kind_of(attacker), target.0) {
                        (Some(ObjectKind::Raptor), n) if RECRUITS.contains(&n) => hits.raptor_on_recruits += 1,
                        (Some(ObjectKind::Raptor), n) if SPARROWS.contains(&n) => hits.raptor_on_sparrows += 1,
                        (Some(ObjectKind::Twister), n) if SPARROWS.contains(&n) => hits.twister_on_sparrows += 1,
                        (_, n) if !by_vehicle && VEHICLES.contains(&n) && RECRUITS.contains(&attacker.0) => {
                            hits.by_recruits += 1
                        }
                        (_, n) if !by_vehicle && VEHICLES.contains(&n) && SPARROWS.contains(&attacker.0) => {
                            hits.by_sparrows += 1
                        }
                        // A Raptor's burst reaches every unit of its domain, the four vehicles among them, when its
                        // target stands among them.
                        (Some(ObjectKind::Raptor), n) if VEHICLES.contains(&n) => {}
                        _ => panic!("tick {tick}: {attacker:?} hit {target:?}"),
                    }
                }
            });
        },
        expect: |sim| {
            // Recruits 5 and 7 stand at the end: a Raptor is held on a parked Twister on its way round to them, and the
            // scene's own check is a fault test ([`gdo_vehicles_all_fall`]).
            let standing: Vec<u32> = (RECRUITS.iter().chain(&SPARROWS))
                .copied()
                .filter(|&n| sim.object(ObjectId(n)).is_some())
                .collect();
            assert_eq!(standing, [5, 7], "two Recruits stand");
            assert_eq!(alive(sim, &VEHICLES), 4, "the vehicles stand");
            HITS.with_borrow(|hits| {
                assert_eq!(hits.raptor_on_recruits, 15, "the Raptors' missiles on the Recruits");
                assert_eq!(hits.twister_on_sparrows, 10, "50 HP each, 12 a hit");
                assert!(hits.by_recruits > 0, "a Recruit reached a vehicle");
            });
        },
    }
}

/// How many of `ids` are alive.
fn alive(sim: &Sim, ids: &[u32]) -> usize {
    ids.iter().filter(|&&n| sim.object(ObjectId(n)).is_some()).count()
}

/// [`gdo_vehicles`] checked for what its scene promises: all six of player 2's units fall, the Raptors' missiles on
/// the Recruits at least twelve. Its fault: from tick 2800 to 3120 Raptor 12, at (2009, 564) facing 58°, its target
/// Recruit 6 west of it and inside the circles it turns on, has its nose on the rear left corner of Twister 13, which
/// stands where its attack-move ended, at (2092, 607). Driving on to come round, it is pushed clear of the corner each
/// tick and goes on from rest (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`): some 0.14 su and
/// 0.2° a tick. Recruit 5 stands against Raptor 10 from
/// tick 2440, never its target, and at the end Recruits 5 and 7 stand.
pub(crate) fn gdo_vehicles_all_fall() -> Game {
    Game {
        expect: |sim| {
            assert_eq!(
                alive(sim, &RECRUITS) + alive(sim, &SPARROWS),
                0,
                "player 2's units fell"
            );
            assert_eq!(alive(sim, &VEHICLES), 4, "the vehicles stand");
            HITS.with_borrow(|hits| {
                assert!(
                    hits.raptor_on_recruits >= 12,
                    "40 HP each, 14 a hit: {}",
                    hits.raptor_on_recruits
                );
                assert_eq!(hits.twister_on_sparrows, 10, "50 HP each, 12 a hit");
                assert!(hits.by_recruits > 0, "a Recruit reached a vehicle");
            });
        },
        ..gdo_vehicles()
    }
}
