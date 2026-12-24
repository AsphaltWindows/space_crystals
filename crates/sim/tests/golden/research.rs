//! The GDO's research golden game (`factions/gdo/structures/arsenal.md > Research`,
//! `factions/gdo/structures/career_campus.md > Research > Shield Training`, `factions/gdo/units/peacekeeper.md > Riot
//! Shield`, `factions/gdo/units/raptor.md`): player 1, with power and resources, queues Missile Weapons 1 at its
//! Arsenal and Shield Training at its Career Campus in tick 1, both paid. Until they complete a Raptor hits a Cults
//! Disciple (no armour) for 14 and a Peacekeeper's Raise is refused (`Reject::RequiresTech`); after, the Raptor hits
//! for 16 and the Peacekeeper's shield goes up.

use std::cell::RefCell;

use sc_sim::{Reject, secs};

use super::*;

// The objects, by id: 1 to 4 player 1's Generators, 5 its Arsenal, 6 its Career Campus, 7 its Raptor, 8 its
// Peacekeeper, 9 player 2's first Disciple, then the two Disciples spawned at [`LATER`].
const ARSENAL: ObjectId = ObjectId(5);
const CAMPUS: ObjectId = ObjectId(6);
const RAPTOR: ObjectId = ObjectId(7);
const PEACEKEEPER: ObjectId = ObjectId(8);
/// Both researches take 1920 frames (`factions/gdo/structures/arsenal.md > Research > Costs`,
/// `factions/gdo/structures/career_campus.md > Research`); this tick is past
/// them, and the second pair of Disciples and the Raise come in it.
/// A light infantry unit's area (its round Silhouette's) as a share of the Raptor's burst, a circle of π × 24² su²:
/// the Raptor's hit on one wholly inside it is its Damage times this (`systems/combat.md > AoEDamage`).
const LIGHT_SHARE: f32 = sc_sim::combat::LIGHT_INFANTRY_AREA / (std::f32::consts::PI * 24.0 * 24.0);
const LATER: Tick = secs(62.5);
const END: Tick = secs(75.0);

type Hit = (Tick, f32);

#[derive(Default, Debug)]
struct Seen {
    /// The Raptor's hits: (tick, damage).
    hits: Vec<Hit>,
    /// The researches completed: (tick, tech).
    done: Vec<(Tick, Tech)>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn p1(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn research(producer: ObjectId, tech: Tech) -> PlayerCommand {
    p1(Command::Production {
        objects: vec![producer],
        command: ProductionCommand::Research(tech),
    })
}

fn disciple(x: i32, y: i32) -> PlayerCommand {
    p1(Command::Debug(DebugCommand::Spawn {
        kind: ObjectKind::Disciple,
        owner: Some(P2),
        at: at(x, y),
        orientation: Default::default(),
    }))
}

fn bank(sim: &Sim) -> (u32, u32) {
    let player = sim.player(P1).expect("player 1 plays");
    (player.crystals, player.supplies)
}

pub(crate) fn gdo_research() -> Game {
    let mut builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults);
    for x in [2, 4, 6, 8] {
        builder = builder.spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(x, 2)));
    }
    let builder = builder
        .spawn(ObjectKind::Arsenal, Some(P1), SpawnAt::Tile(TilePos::new(2, 8)))
        .spawn(ObjectKind::CareerCampus, Some(P1), SpawnAt::Tile(TilePos::new(10, 8)))
        .spawn(ObjectKind::Raptor, Some(P1), at(30, 4))
        .spawn(PK, Some(P1), at(4, 24))
        .spawn(ObjectKind::Disciple, Some(P2), at(30, 8));
    let funds = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 8,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (1, funds),
            (1, research(ARSENAL, Tech::MissileWeaponsL1)),
            (1, research(CAMPUS, Tech::ShieldTraining)),
            (LATER, disciple(30, 8)),
            (LATER, disciple(32, 8)),
            (LATER, shield([PEACEKEEPER.0], true)),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
                assert_eq!(bank(sim), (750, 4), "both researches were paid");
            }
            if tick == secs(31.25) {
                let raise = sim.validate(&shield([PEACEKEEPER.0], true));
                assert_eq!(raise, Err(Reject::RequiresTech(Tech::ShieldTraining)), "Raise refused");
            }
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    match *e {
                        SimEvent::Hit { attacker, damage, .. } if attacker == RAPTOR => seen.hits.push((tick, damage)),
                        SimEvent::ResearchCompleted { tech, .. } => seen.done.push((tick, tech)),
                        _ => {}
                    }
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let done = |tech| seen.done.iter().find(|d| d.1 == tech).map(|d| d.0).expect("completed");
                let missiles = done(Tech::MissileWeaponsL1);
                assert!(
                    done(Tech::ShieldTraining) < LATER && missiles < LATER,
                    "{:?}",
                    seen.done
                );
                let (before, after): (Vec<&Hit>, Vec<&Hit>) = seen.hits.iter().partition(|h| h.0 < missiles);
                assert!(before.len() >= 3 && after.len() >= 3, "{:?}", seen.hits);
                assert!(
                    before.iter().all(|h| h.1 <= 30.0 * LIGHT_SHARE + 1e-3)
                        && before
                            .iter()
                            .filter(|h| (h.1 - 30.0 * LIGHT_SHARE).abs() < 1e-3)
                            .count()
                            >= 3,
                    "30 over the burst, light infantry's share of it, before Missile Weapons 1: {before:?}"
                );
                assert!(
                    after.iter().all(|h| h.1 <= 34.0 * LIGHT_SHARE + 1e-3)
                        && after.iter().filter(|h| (h.1 - 34.0 * LIGHT_SHARE).abs() < 1e-3).count() >= 3,
                    "34 over the burst after (a unit partly under a burst takes less): {after:?}"
                );
            });
            let pk = sim.object(PEACEKEEPER).expect("the Peacekeeper lives");
            assert_eq!(pk.kind, ObjectKind::PeacekeeperShielded, "its shield went up");
            assert_eq!(riot_shield::mode(pk), Some(ShieldMode::Raised));
        },
    }
}
