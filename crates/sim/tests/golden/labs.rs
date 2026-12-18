//! The GDO's Propulsion Labs golden game (`factions/gdo/structures/propulsion_labs.md > Research`,
//! `factions/gdo/units/supply_chopper.md > Cargo`, `factions/gdo/structures/airfield.md`): player 1, with power and
//! resources, queues Automated Rearming and then Expanded Cargo Bay at its Propulsion Labs in tick 1, both paid. A
//! Hornet that has emptied its five missiles on a target rearms at its Airfield in 320 frames before Automated
//! Rearming completes and in 160 after; a Supply Chopper takes four Peacekeepers before Expanded Cargo Bay completes
//! and eight after, a ninth staying outside.

use std::cell::RefCell;

use sc_sim::{Reject, secs};

use super::*;

// The objects, by id: 1 to 3 player 1's Generators, 4 its Airfield, 5 its Propulsion Labs, 6 player 2's Deployment
// Center (the Hornet's target, which also keeps player 2 in the game), 7 the Hornet, 8 and 9 the Supply Choppers, 10 to
// 18 the nine Peacekeepers of the first Chopper, 19 to 27 the nine of the second.
const LABS: ObjectId = ObjectId(5);
const AIRFIELD: ObjectId = ObjectId(4);
const ONTO: Vec2 = Vec2::new(2400.0, 260.0);
const HORNET: ObjectId = ObjectId(7);
const EARLY: ObjectId = ObjectId(8);
const LATE: ObjectId = ObjectId(9);
const EARLY_PKS: [u32; 9] = [10, 11, 12, 13, 14, 15, 16, 17, 18];
const LATE_PKS: [u32; 9] = [19, 20, 21, 22, 23, 24, 25, 26, 27];
/// The Hornet's missiles.
const AMMO: u32 = 5;
/// The first raid, before Automated Rearming completes (1920 frames,
/// `factions/gdo/structures/propulsion_labs.md > Research`), and the second, after.
const RAID_1: Tick = secs(10.0);
const RAID_2: Tick = secs(68.75);
/// The first nine Peacekeepers are sent onto the first Chopper before Expanded Cargo Bay completes (a second 1920
/// frames behind the first), the second nine onto the second after.
const BOARD_1: Tick = secs(18.75);
const BOARD_2: Tick = secs(125.0);
const END: Tick = secs(156.25);

#[derive(Default, Debug)]
struct Seen {
    /// The researches completed: (tick, tech).
    done: Vec<(Tick, Tech)>,
    /// Whether the Hornet has been out of ammo since it was last full, and the tick its first round began.
    empty: bool,
    begun: Option<Tick>,
    /// The frames each rearm took, the tick it began and the tick it ended both counted, with the tick it ended.
    rearms: Vec<(Tick, Tick)>,
    /// The Peacekeepers aboard each Chopper at the end of its boarding, and the ones outside.
    aboard: Vec<(Tick, usize, usize)>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn p1(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn research(tech: Tech) -> PlayerCommand {
    p1(Command::Production {
        objects: vec![LABS],
        command: ProductionCommand::Research(tech),
    })
}

fn bank(sim: &Sim) -> (u32, u32) {
    let player = sim.player(P1).expect("player 1 plays");
    (player.crystals, player.supplies)
}

/// How many of `pks` are still on the map.
fn outside(sim: &Sim, pks: [u32; 9]) -> usize {
    pks.iter().filter(|&&n| sim.object(ObjectId(n)).is_some()).count()
}

/// Player 1 plays the GDO with Generators, an Airfield and Propulsion Labs, and has 1000 Space Crystals and 8
/// Supplies by a debug command; player 2's Deployment Center stands 25 grid units east. In tick 1 the Labs queues
/// Automated Rearming, then Expanded Cargo Bay: both are paid at once (150 and 4 each), and complete one after the
/// other.
/// The Hornet, rebased onto the Airfield, attack-moves past the Deployment Center at [`RAID_1`], fires its five
/// missiles, flies home by itself and rearms in 320 frames; at [`RAID_2`], after Automated Rearming, it does so again
/// and rearms in 160.
/// At [`BOARD_1`] nine Peacekeepers are sent onto the first Supply Chopper: four board, five stay outside; at
/// [`BOARD_2`], after Expanded Cargo Bay, nine onto the second: eight board, and a ninth stays outside.
pub(crate) fn gdo_labs() -> Game {
    let mut builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(2, 2)))
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(4, 2)))
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(6, 2)))
        .spawn(ObjectKind::Airfield, Some(P1), SpawnAt::Tile(TilePos::new(8, 2)))
        .spawn(ObjectKind::PropulsionLabs, Some(P1), SpawnAt::Tile(TilePos::new(14, 2)))
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P2),
            SpawnAt::Tile(TilePos::new(34, 2)),
        )
        .spawn(ObjectKind::Hornet, Some(P1), at(9, 12))
        .spawn(ObjectKind::SupplyChopper, Some(P1), at(10, 22))
        .spawn(ObjectKind::SupplyChopper, Some(P1), at(24, 22));
    for k in 0..9 {
        builder = builder.spawn(PK, Some(P1), at(6, 16 + k));
    }
    for k in 0..9 {
        builder = builder.spawn(PK, Some(P1), at(20, 16 + k));
    }
    let funds = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 8,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let raid = order(P1, [HORNET.0], OrderKind::AttackMove(ONTO));
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (1, funds),
            (1, research(Tech::AutomatedRearming)),
            (1, research(Tech::ExpandedCargoBay)),
            (1, order(P1, [HORNET.0], OrderKind::Rebase(AIRFIELD))),
            (RAID_1, raid.clone()),
            (RAID_2, raid),
            (BOARD_1, order(P1, EARLY_PKS, OrderKind::Enter(EARLY))),
            (BOARD_2, order(P1, LATE_PKS, OrderKind::Enter(LATE))),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
                assert_eq!(bank(sim), (700, 0), "both researches were paid");
            }
            if tick == BOARD_1 - 1 {
                assert_eq!(sim.room(EARLY), 4, "four places before Expanded Cargo Bay");
            }
            if tick == BOARD_2 - 1 {
                assert_eq!(sim.room(LATE), 8, "eight places after it");
            }
            let hornet = sim.object(HORNET).expect("the Hornet lives");
            let state = hornet.aircraft.as_ref().expect("an aircraft");
            let rearming = hornet.landing.is_some_and(|landing| landing.rearm.is_some());
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    if let SimEvent::ResearchCompleted { tech, .. } = *e {
                        seen.done.push((tick, tech));
                    }
                }
                if state.ammo == 0 && !seen.empty {
                    seen.empty = true;
                    seen.begun = None;
                }
                if seen.empty && seen.begun.is_none() && rearming {
                    seen.begun = Some(tick);
                }
                if seen.empty && state.ammo == AMMO {
                    let begun = seen.begun.expect("a rearm began");
                    seen.rearms.push((tick - begun + 1, tick));
                    seen.empty = false;
                }
                if tick == BOARD_2 - 1 {
                    seen.aboard
                        .push((tick, sim.passengers(EARLY).len(), outside(sim, EARLY_PKS)));
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let done = |tech| seen.done.iter().find(|d| d.1 == tech).map(|d| d.0).expect("completed");
                let rearming = done(Tech::AutomatedRearming);
                let cargo = done(Tech::ExpandedCargoBay);
                assert!(
                    rearming > BOARD_1 && rearming < RAID_2 && rearming > RAID_1,
                    "{:?}",
                    seen.done
                );
                assert!(cargo > BOARD_1 && cargo < BOARD_2, "{:?}", seen.done);
                let frames: Vec<Tick> = seen.rearms.iter().map(|r| r.0).collect();
                assert_eq!(frames, [320, 160], "rearm frames before and after: {:?}", seen.rearms);
                assert!(
                    seen.rearms[0].1 < rearming && seen.rearms[1].1 > rearming,
                    "{:?}",
                    seen.rearms
                );
                assert_eq!(seen.aboard, [(BOARD_2 - 1, 4, 5)], "four aboard, five outside");
            });
            assert_eq!(sim.passengers(LATE).len(), 8, "eight aboard the second Chopper");
            assert_eq!(outside(sim, LATE_PKS), 1, "a ninth stays outside");
            assert_eq!(sim.passengers(EARLY).len(), 4, "the first Chopper still holds four");
            let nine = sim.validate(&research(Tech::AutomatedRearming));
            assert_eq!(
                nine,
                Err(Reject::Researched(Tech::AutomatedRearming)),
                "researched once"
            );
        },
    }
}
