//! The Syndicate's research golden game (`factions/syndicate/structures/optics_lab.md > Research`,
//! `factions/syndicate/units/shadebringer.md > Refract (ability)`, `core/tech_and_research.md > Research`): player 1,
//! with resources, queues Laser Weapons Level 1 at one Optics Lab and Refract at another in tick 1, both paid. Until
//! they complete a Guard hits a Cults Disciple (no armour) for 18, and a Shadebringer's Refract press is refused
//! (`Reject::RequiresTech`); after, the Guard hits for 20 and the Shadebringer casts Refract and is refracted.

use std::cell::RefCell;

use sc_sim::defs::OnSelfEffect;
use sc_sim::{Reject, refract};

use super::*;

// The objects, by id: 1 and 2 player 1's Optics Labs, 3 its Vehicle Assembly (Refract's building), 4 its Guard, 5 its
// Shadebringer, 6 player 2's first Disciple, then the Disciples spawned at [`LATER`].
const LASER_LAB: ObjectId = ObjectId(1);
const REFRACT_LAB: ObjectId = ObjectId(2);
const GUARD_ID: ObjectId = ObjectId(4);
const SHADEBRINGER: ObjectId = ObjectId(5);
/// Both researches take 960 frames (`factions/syndicate/structures/optics_lab.md > Research > Costs`); this tick is
/// past them, and the second Disciples and the Refract cast come in it.
const LATER: Tick = 1000;
const END: Tick = 1300;

type Hit = (Tick, f32);

#[derive(Default, Debug)]
struct Seen {
    /// The Guard's hits: (tick, damage).
    hits: Vec<Hit>,
    /// The researches completed: (tick, tech).
    done: Vec<(Tick, Tech)>,
    /// The ticks a Refract started in.
    refracted: Vec<Tick>,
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

fn refract_press() -> PlayerCommand {
    p1(Command::Ability {
        units: vec![SHADEBRINGER],
        ability: Ability::CastSelf {
            spell: OnSelfEffect::Refract,
        },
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

pub(crate) fn syndicate_research() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::OpticsLab, Some(P1), SpawnAt::Tile(TilePos::new(2, 8)))
        .spawn(ObjectKind::OpticsLab, Some(P1), SpawnAt::Tile(TilePos::new(8, 8)))
        .spawn(
            ObjectKind::VehicleAssembly,
            Some(P1),
            SpawnAt::Tile(TilePos::new(14, 8)),
        )
        .spawn(GUARD, Some(P1), at(30, 8))
        .spawn(ObjectKind::Shadebringer, Some(P1), at(4, 24))
        .spawn(ObjectKind::Disciple, Some(P2), at(32, 8));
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
            (1, research(LASER_LAB, Tech::LaserWeaponsL1)),
            (1, research(REFRACT_LAB, Tech::Refract)),
            (LATER, disciple(32, 8)),
            (LATER, disciple(33, 8)),
            (LATER, refract_press()),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
                // 100 + 150 Space Crystals and 2 Supplies.
                assert_eq!(bank(sim), (750, 6), "both researches were paid");
            }
            if tick == 500 {
                let press = sim.validate(&refract_press());
                assert_eq!(press, Err(Reject::RequiresTech(Tech::Refract)), "Refract refused");
            }
            if tick == LATER + 10 {
                let unit = sim.object(SHADEBRINGER).expect("the Shadebringer lives");
                assert!(refract::holds(unit), "it is refracted");
                assert!(sim.hidden_from(unit, P2), "and hidden from player 2");
            }
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    match *e {
                        SimEvent::Hit { attacker, damage, .. } if attacker == GUARD_ID => {
                            seen.hits.push((tick, damage))
                        }
                        SimEvent::ResearchCompleted { tech, .. } => seen.done.push((tick, tech)),
                        SimEvent::Refracted { unit } if unit == SHADEBRINGER => seen.refracted.push(tick),
                        _ => {}
                    }
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let done = |tech| seen.done.iter().find(|d| d.1 == tech).map(|d| d.0).expect("completed");
                let laser = done(Tech::LaserWeaponsL1);
                assert!(done(Tech::Refract) < LATER && laser < LATER, "{:?}", seen.done);
                let (before, after): (Vec<&Hit>, Vec<&Hit>) = seen.hits.iter().partition(|h| h.0 < laser);
                assert!(before.len() >= 2 && after.len() >= 2, "{:?}", seen.hits);
                assert!(
                    before.iter().all(|h| h.1 == 18.0),
                    "18 before Laser Weapons 1: {before:?}"
                );
                assert!(after.iter().all(|h| h.1 == 20.0), "20 after: {after:?}");
                assert_eq!(seen.refracted, [LATER], "the cast in its tick");
            });
            assert!(
                !refract::holds(sim.object(SHADEBRINGER).expect("lives")),
                "its 80 frames are over"
            );
        },
    }
}
