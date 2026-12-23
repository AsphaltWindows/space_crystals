//! The Seekers' golden game (`factions/cults/structures/junkyard.md`, `factions/cults/units/seeker.md`): a Junkyard
//! trains two Seekers of four Recruits, which drive out of its doorway on side C to their rally point and then fight
//! two Militants and a Guard, their turrets firing on the move.

use std::cell::RefCell;

use sc_sim::{DebugCommand, RecruitKind, SimConfig, secs};

use super::*;

/// The Junkyard (id 1), player 1's, on tiles (30, 8) to (32, 10), unturned: its entrance, side B, to the east (x
/// 2112), its exit, side C, to the west (x 1920), the middle of which is [`EXIT`].
const JUNKYARD: ObjectId = ObjectId(1);
/// Player 1's four Recruits, east of the Junkyard, which go into it in tick 1 and come out as the two Seekers.
const RECRUITS: [u32; 4] = [2, 3, 4, 5];
/// Player 2's two Militants, in the west, and its Guard, behind them. There is one Guard, not two: at 120 MaxHP
/// (`systems/units.md > Infantry relationships > Toughness`) two of them kill both Seekers, so one is the least setup
/// that keeps the point, the Seekers' win.
const MILITANTS: [ObjectId; 2] = [ObjectId(6), ObjectId(7)];
const GUARDS: [ObjectId; 1] = [ObjectId(8)];
/// The middle of side C, where a Seeker appears, half inside, facing west.
const EXIT: Vec2 = Vec2::new(1920.0, 608.0);
/// The two Seekers are queued in this tick, with the four Recruits inside, and the rally point set.
const TRAIN: Tick = secs(6.0);
/// The tick each Seeker comes out in: the first 160 frames after the queue (the queue's tick the first), the other
/// 160 after it.
const OUT: [Tick; 2] = [TRAIN + 159, TRAIN + 319];
/// The Seekers' rally point, on the ground west of the Junkyard, where they see nothing of player 2's.
const RALLY: (i32, i32) = (24, 9);
/// The two Seekers AttackMove onto player 2's infantry from this tick on.
const ATTACK: Tick = secs(47.5);
/// Player 2's Guard attacks Seeker 4 in this tick, in their sight by then: the Guard's acquisition reach
/// (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`) takes the Seeker ahead of it.
const FOCUS: Tick = secs(57.75);
/// The game's last tick: the Guard falls in tick 2114.
const END: Tick = secs(66.09375);

/// The hits of the game so far: by the Seekers on the Militants and on the Guard, those of them a Seeker fired while
/// it drove, and on the Seekers by each.
#[derive(Default)]
struct Hits {
    on_militants: u32,
    on_guards: u32,
    on_the_move: u32,
    by_militants: u32,
    by_guards: u32,
}

thread_local! {
    /// The Recruits inside the Junkyard as the Seekers are queued, longest inside first.
    static INSIDE: RefCell<Vec<ObjectId>> = const { RefCell::new(Vec::new()) };
    static HITS: RefCell<Hits> = RefCell::new(Hits::default());
}

/// Player 1 plays the Cults, player 2 the Syndicate, with debug commands on: a debug command gives player 1 the two
/// Seekers' 150 Space Crystals, so that the game is about the Seekers, not about gathering. Player 2's Militants, the
/// Cults' infantry, stand with its Guard, spawned for the game.
fn cults_p1_syndicate_p2(builder: ScenarioBuilder) -> Scenario {
    let mut scenario = builder.config(SimConfig::DEBUG).build();
    scenario.setup.players[0].faction = Faction::Cults;
    scenario.setup.players[1].faction = Faction::Syndicate;
    scenario
}

/// Player 1's four Recruits (ids 2–5) go into its Junkyard (id 1) in tick 1; at [`TRAIN`] it sets its rally point west
/// of it and queues two Seekers (`factions/cults/structures/junkyard.md > Placeholder stats`: 2 Recruits, 60 Space
/// Crystals, 160 frames each), 120 of its 150 Space Crystals, each of the two Recruits inside the longest of those
/// left. Each comes out at its tick of [`OUT`], the first of its two Recruits, half inside the middle of side C and
/// facing out of it, and drives to the rally point. At [`ATTACK`] the two AttackMove onto player 2's Militants (ids 6,
/// 7) and the Guard (id 8) behind them: they kill the two Militants and the Guard.
/// Until [`TRAIN`] the Junkyard has the rally point it starts with, 3 grid units out of side C, which the
/// game's own replaces. The second Seeker, the rally point taken by the first, parks at the free spot nearest it rather
/// than stopping behind it (`sim/producers/park.rs`); the game is the same with the parking switched off
/// (`Production::parking_radius_gu` 0).
pub(crate) fn cults_vehicles() -> Game {
    let mut builder =
        ScenarioBuilder::new(&open(40, 18)).spawn(ObjectKind::Junkyard, Some(P1), SpawnAt::Tile(TilePos::new(30, 8)));
    for y in [7, 8, 9, 10] {
        builder = builder.spawn(ObjectKind::Recruit, Some(P1), at(35, y));
    }
    builder = builder
        .spawn(ObjectKind::Militant, Some(P2), at(11, 8))
        .spawn(ObjectKind::Militant, Some(P2), at(11, 10))
        .spawn(GUARD, Some(P2), at(6, 8));
    let production = |command| PlayerCommand {
        player: P1,
        command: Command::Production {
            objects: vec![JUNKYARD],
            command,
        },
    };
    let bank = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetResources {
            player: P1,
            crystals: 150,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        }),
    };
    let train = ProductionCommand::TrainFrom {
        kind: ObjectKind::Seeker,
        from: RecruitKind::Plain,
    };
    let rally = ProductionCommand::SetRally(Target::Point(point(RALLY.0, RALLY.1)));
    let commands = vec![
        (1, bank),
        (1, order(P1, RECRUITS, OrderKind::Enter(JUNKYARD))),
        (TRAIN, production(rally)),
        (TRAIN, production(train)),
        (TRAIN, production(train)),
        (ATTACK, order(P1, RECRUITS, OrderKind::AttackMove(point(5, 9)))),
        (FOCUS, order(P2, GUARDS.map(|g| g.0), OrderKind::Attack(ObjectId(4)))),
    ];
    Game {
        scenario: cults_p1_syndicate_p2(builder),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                HITS.set(Hits::default());
            }
            if tick == TRAIN {
                let inside: Vec<ObjectId> = sim.held_in(JUNKYARD).iter().map(|held| held.object.id).collect();
                assert_eq!(inside.len(), RECRUITS.len(), "all went in");
                assert_eq!(
                    sim.player(P1).map(|p| p.crystals),
                    Some(30),
                    "paid (150 less the two Seekers' 120)"
                );
                INSIDE.set(inside);
            }
            let produced: Vec<ObjectId> = (sim.events().iter())
                .filter_map(|e| match *e {
                    SimEvent::UnitProduced { producer, unit } if producer == JUNKYARD => Some(unit),
                    _ => None,
                })
                .collect();
            match OUT.iter().position(|&at| at == tick) {
                Some(i) => {
                    let (seeker, consumed) = INSIDE.with_borrow(|inside| (inside[2 * i], inside[2 * i + 1]));
                    assert_eq!(
                        produced,
                        [seeker],
                        "tick {tick}: the Recruit inside the longest of those left"
                    );
                    let o = sim.object(seeker).expect("out");
                    assert_eq!((o.kind, o.pos), (ObjectKind::Seeker, EXIT), "tick {tick}");
                    assert!(
                        sim.object(consumed).is_none() && sim.held_unit(consumed).is_none(),
                        "tick {tick}"
                    );
                }
                None => assert_eq!(produced, [], "tick {tick}"),
            }
            let seeker = |id: ObjectId| RECRUITS.contains(&id.0);
            let driving = |id: ObjectId| {
                let mover = sim.object(id).and_then(|o| o.mover.as_ref());
                mover.is_some_and(|mover| mover.momentum.length() > 0.5)
            };
            HITS.with_borrow_mut(|hits| {
                for e in sim.events() {
                    let SimEvent::Hit { attacker, target, .. } = *e else {
                        continue;
                    };
                    if seeker(attacker) && driving(attacker) {
                        hits.on_the_move += 1;
                    }
                    match (attacker, target) {
                        (a, t) if seeker(a) && MILITANTS.contains(&t) => hits.on_militants += 1,
                        (a, t) if seeker(a) && GUARDS.contains(&t) => hits.on_guards += 1,
                        (a, t) if MILITANTS.contains(&a) && seeker(t) => hits.by_militants += 1,
                        (a, t) if GUARDS.contains(&a) && seeker(t) => hits.by_guards += 1,
                        _ => panic!("tick {tick}: {attacker:?} hit {target:?}"),
                    }
                }
            });
            if tick < ATTACK {
                assert_eq!(units_of(sim, P2).len(), 3, "tick {tick}: no fight before the attack");
            }
        },
        expect: |sim| {
            assert_eq!(
                units_of(sim, P2).len(),
                0,
                "the Seekers killed the Militants and the Guard"
            );
            let p1: Vec<ObjectKind> = units_of(sim, P1).iter().map(|o| o.kind).collect();
            assert_eq!(
                p1,
                [ObjectKind::Junkyard, ObjectKind::Seeker, ObjectKind::Seeker],
                "both Seekers outlived the Guard"
            );
            HITS.with_borrow(|hits| {
                assert!(hits.on_militants >= 16, "40 HP each, 5 a hit: {}", hits.on_militants);
                assert!(
                    hits.on_guards >= 30,
                    "120 HP behind PointArmor 1, 4 a hit: {}",
                    hits.on_guards
                );
                assert!(hits.on_the_move > 0, "the turrets fire on the move");
                assert!(hits.by_militants > 0 && hits.by_guards > 0);
            });
        },
    }
}
