//! The Colonists' research golden game (`factions/colonists/structures/fusion_core.md > Research`,
//! `factions/colonists/units/shield_battery.md > Stasis Shield`, `core/tech_and_research.md > Research`): player 1
//! researches Energy Weapons' three levels at one Fusion Core, one after the other, and a Rifle Legionnaire hits a
//! Cults Disciple (no armour) for 10, then 11, 12 and 13 as each completes; Level 2 is refused until Level 1 has
//! completed, and Level 3 until Level 2. At a second Fusion Core it researches Stasis Shield: a Shield Battery's press
//! is refused (`Reject::RequiresTech`) before it completes, and casts after.

use std::cell::RefCell;

use sc_sim::defs::OnUnitEffect;
use sc_sim::{Reject, secs};

use super::*;

// The objects, by id: 1 and 2 player 1's Fusion Cores, 3 its Rifle Legionnaire, 4 its Shield Battery, 5 its Lancer (the
// Stasis Shield's target), 6 player 2's first Disciple, then the Disciples spawned at [`WAVES`].
const ENERGY_CORE: ObjectId = ObjectId(1);
const STASIS_CORE: ObjectId = ObjectId(2);
const LEGIONNAIRE: ObjectId = ObjectId(3);
const BATTERY: ObjectId = ObjectId(4);
const LANCER: ObjectId = ObjectId(5);
/// A level's research is queued in its tick (the one before it completed, with the previous level's Disciples dead).
const LEVEL_2: Tick = secs(68.75);
const LEVEL_3: Tick = secs(150.0);
/// The Stasis Shield is queued once the Battery's energy is up (its 100 take a minute and more).
const STASIS_QUEUED: Tick = secs(81.25);
/// The Disciples come in these ticks: before Level 1 completes (1920 frames), then after each level (2400, 2880).
const WAVES: [Tick; 4] = [secs(31.25), secs(93.75), secs(168.75), secs(250.0)];
/// The Stasis Shield's press is refused here, and cast in [`CAST`].
const REFUSED: Tick = secs(125.0);
const CAST: Tick = secs(156.25);
const END: Tick = secs(262.5);

#[derive(Default, Debug)]
struct Seen {
    /// The Legionnaire's hits: (tick, damage).
    hits: Vec<(Tick, f32)>,
    /// The researches completed: (tick, tech).
    done: Vec<(Tick, Tech)>,
    /// The Stasis casts: ticks.
    stasis: Vec<Tick>,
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

fn stasis_press() -> PlayerCommand {
    p1(Command::Ability {
        units: vec![BATTERY],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: LANCER,
        },
    })
}

fn disciples(tick: Tick) -> Vec<(Tick, PlayerCommand)> {
    [(32, 8), (33, 8)]
        .into_iter()
        .map(|(x, y)| {
            let spawn = p1(Command::Debug(DebugCommand::Spawn {
                kind: ObjectKind::Disciple,
                owner: Some(P2),
                at: at(x, y),
                orientation: Default::default(),
            }));
            (tick, spawn)
        })
        .collect()
}

pub(crate) fn colonists_research() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(2, 8)))
        .spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(8, 8)))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(30, 8))
        .spawn(ObjectKind::ShieldBattery, Some(P1), at(6, 24))
        .spawn(ObjectKind::Lancer, Some(P1), at(8, 24))
        .spawn(ObjectKind::Disciple, Some(P2), at(32, 8));
    let funds = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let mut commands = vec![
        (1, funds),
        (1, research(ENERGY_CORE, Tech::EnergyWeaponsL1)),
        (LEVEL_2, research(ENERGY_CORE, Tech::EnergyWeaponsL2)),
        (LEVEL_3, research(ENERGY_CORE, Tech::EnergyWeaponsL3)),
        (STASIS_QUEUED, research(STASIS_CORE, Tech::StasisShield)),
        (CAST, stasis_press()),
    ];
    for wave in WAVES {
        commands.extend(disciples(wave));
    }
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            let level = |tech| sim.validate(&research(ENERGY_CORE, tech));
            if tick == WAVES[0] {
                let refused = |tech| Err(Reject::RequiresTech(tech));
                assert_eq!(
                    level(Tech::EnergyWeaponsL2),
                    refused(Tech::EnergyWeaponsL1),
                    "Level 2 refused"
                );
                assert_eq!(
                    level(Tech::EnergyWeaponsL3),
                    refused(Tech::EnergyWeaponsL2),
                    "Level 3 refused"
                );
            }
            if tick == LEVEL_2 + 1 {
                let refused = Err(Reject::RequiresTech(Tech::EnergyWeaponsL2));
                assert_eq!(
                    level(Tech::EnergyWeaponsL3),
                    refused,
                    "Level 3 refused while Level 2 is under way"
                );
            }
            if tick == REFUSED {
                let refused = Err(Reject::RequiresTech(Tech::StasisShield));
                assert_eq!(sim.validate(&stasis_press()), refused, "Stasis Shield refused");
            }
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    match *e {
                        SimEvent::Hit { attacker, damage, .. } if attacker == LEGIONNAIRE => {
                            seen.hits.push((tick, damage))
                        }
                        SimEvent::ResearchCompleted { tech, .. } => seen.done.push((tick, tech)),
                        SimEvent::CastOn {
                            spell: OnUnitEffect::Stasis,
                            ..
                        } => seen.stasis.push(tick),
                        _ => {}
                    }
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let done = |tech| seen.done.iter().find(|d| d.1 == tech).map(|d| d.0).expect("completed");
                let levels = [
                    done(Tech::EnergyWeaponsL1),
                    done(Tech::EnergyWeaponsL2),
                    done(Tech::EnergyWeaponsL3),
                ];
                assert!(
                    levels[0] < WAVES[1] && levels[1] < WAVES[2] && levels[2] < WAVES[3],
                    "{:?}",
                    seen.done
                );
                assert!(
                    done(Tech::StasisShield) > REFUSED && done(Tech::StasisShield) < CAST,
                    "{:?}",
                    seen.done
                );
                let damage_in = |from: Tick, to: Tick| -> Vec<f32> {
                    seen.hits
                        .iter()
                        .filter(|h| h.0 >= from && h.0 < to)
                        .map(|h| h.1)
                        .collect()
                };
                let bounds = [0, levels[0], levels[1], levels[2], END + 1];
                for (i, damage) in [10.0, 11.0, 12.0, 13.0].into_iter().enumerate() {
                    let hits = damage_in(bounds[i], bounds[i + 1]);
                    assert!(hits.len() >= 2, "level {i}: {:?}", seen.hits);
                    assert!(hits.iter().all(|&h| h == damage), "{damage} at level {i}: {hits:?}");
                }
                assert_eq!(seen.stasis, [CAST], "the Stasis Shield cast in its tick");
            });
            let techs = &sim.player(P1).expect("in the game").techs;
            assert!(techs.contains(&Tech::EnergyWeaponsL3) && techs.contains(&Tech::StasisShield));
            let lancer = sim.object(LANCER).expect("the Lancer lives");
            assert!(lancer.hp.is_some());
        },
    }
}
