//! The Bastion's golden game (`factions/cults/units/bastion.md`): a Junkyard makes it of four Recruits, behind a
//! Grease Pit; it drives empty over enemy infantry and crushes one; two Militants, a Gunner and a Recruit board it; it
//! drives at more enemy infantry, its occupants firing as it goes; six Hands of Heaven bring it down, and the four come
//! out alive where it stood.

use std::cell::RefCell;

use sc_sim::network::Place;
use sc_sim::{DebugCommand, RecruitKind, SimConfig, secs};

use super::*;

const JUNKYARD: ObjectId = ObjectId(1);
/// The four Recruits that go into the Junkyard (ids 4 to 7).
const RECRUITS: [u32; 4] = [4, 5, 6, 7];
/// Player 1's two Militants, a Gunner and a Recruit (ids 8 to 11), which board the Bastion.
const RIDERS: [u32; 4] = [8, 9, 10, 11];
/// Player 2's Recruits holding position: three in the Bastion's first path (12 to 14), and five in the west (15 to 19),
/// which the riders shoot on the way.
const ENEMIES: [u32; 8] = [12, 13, 14, 15, 16, 17, 18, 19];
/// Player 2's six Hands of Heaven (20 to 25), which bring the Bastion down: a blast on its centre takes its share of
/// the damage by area (`systems/combat.md > AoEDamage`), about a tenth of its HP.
const HANDS: [u32; 6] = [20, 21, 22, 23, 24, 25];
/// The Bastion: the Recruit that goes into the Junkyard first.
const BASTION: ObjectId = ObjectId(5);
/// The Bastion is queued in this tick, and finished 30 s on.
const TRAIN: Tick = secs(9.375);
/// The Bastion drives empty over the first Recruits; the riders are sent aboard; it drives west with auto-targeting
/// on; it halts, auto-targeting goes off (so that nothing fires at the four once they are out) and the Hands are sent
/// at it.
const CRUSH: Tick = TRAIN + secs(31.875);
const BOARD: Tick = CRUSH + secs(8.75);
const DRIVE: Tick = BOARD + secs(7.5);
const BRING_DOWN: Tick = DRIVE + secs(5.625);
const END: Tick = BRING_DOWN + secs(37.5);

thread_local! {
    /// The shots the riders fired while the Bastion was moving.
    static ON_THE_MOVE: RefCell<u32> = const { RefCell::new(0) };
    /// The crushes the Bastion made.
    static CRUSHES: RefCell<u32> = const { RefCell::new(0) };
    /// The riders on the map in the tick the Bastion fell.
    static OUT: RefCell<Option<Vec<u32>>> = const { RefCell::new(None) };
}

fn auto_targeting(on: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetAutoTargeting { on }),
    }
}

/// Player 1 plays the Cults, player 2 the Cults too (debug commands on: a debug command gives player 1 the Bastion's
/// 250 Space Crystals, and auto-targeting is off but while the Bastion drives at [`DRIVE`]). The Junkyard (1) on
/// tiles (14, 6) to (16, 8) behind an Armory (2), with a Grease Pit (3); four Recruits go in at tick 1 and the
/// Bastion is queued at [`TRAIN`], coming out of the west side. At [`CRUSH`] it drives west over player 2's Recruits
/// on tiles (9, 6) to (9, 8); at [`BOARD`] the riders walk aboard; at [`DRIVE`] it drives west at player 2's Recruits
/// on tiles (1, 5) to (1, 9), which its riders shoot on the way; at [`BRING_DOWN`] player 2's Hands of Heaven, in the
/// south, attack it.
pub(crate) fn cults_bastion() -> Game {
    let mut builder = ScenarioBuilder::new(&open(44, 18))
        .spawn(ObjectKind::Junkyard, Some(P1), SpawnAt::Tile(TilePos::new(14, 6)))
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(14, 1)))
        .spawn(ObjectKind::GreasePit, Some(P1), SpawnAt::Tile(TilePos::new(14, 12)));
    for (x, y) in [(18, 6), (18, 7), (19, 6), (19, 7)] {
        builder = builder.spawn(ObjectKind::Recruit, Some(P1), at(x, y));
    }
    for (x, kind) in [5, 6, 7, 8].into_iter().zip([
        ObjectKind::Militant,
        ObjectKind::Militant,
        ObjectKind::Gunner,
        ObjectKind::Recruit,
    ]) {
        builder = builder.spawn(kind, Some(P1), at(x, 11));
    }
    for y in 6..=8 {
        builder = builder.spawn(ObjectKind::Recruit, Some(P2), at(9, y));
    }
    for y in 5..=9 {
        builder = builder.spawn(ObjectKind::Recruit, Some(P2), at(1, y));
    }
    for x in [0, 2, 4, 6, 8, 10] {
        builder = builder.spawn(ObjectKind::HandOfHeaven, Some(P2), at(x, 16));
    }
    builder = builder
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(1, 1)))
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(TilePos::new(30, 1)));
    let bank = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetResources {
            player: P1,
            crystals: 300,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        }),
    };
    let train = PlayerCommand {
        player: P1,
        command: Command::Production {
            objects: vec![JUNKYARD],
            command: ProductionCommand::TrainFrom {
                kind: ObjectKind::Bastion,
                from: RecruitKind::Plain,
            },
        },
    };
    let commands = vec![
        (1, bank),
        (1, auto_targeting(false)),
        (1, order(P1, RECRUITS, OrderKind::Enter(JUNKYARD))),
        (1, order(P2, ENEMIES, OrderKind::Hold)),
        (TRAIN, train),
        (
            CRUSH,
            order(P1, [BASTION.0], OrderKind::Move(Target::Point(point(6, 7)))),
        ),
        (BOARD, order(P1, RIDERS, OrderKind::Enter(BASTION))),
        (DRIVE, auto_targeting(true)),
        (
            DRIVE,
            order(P1, [BASTION.0], OrderKind::Move(Target::Point(point(3, 7)))),
        ),
        (BRING_DOWN, auto_targeting(false)),
        (BRING_DOWN, order(P2, HANDS, OrderKind::Attack(BASTION))),
    ];
    let mut scenario = builder.config(SimConfig::DEBUG).build();
    scenario.setup.players[0].faction = Faction::Cults;
    scenario.setup.players[1].faction = Faction::Cults;
    Game {
        scenario,
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                ON_THE_MOVE.set(0);
                CRUSHES.set(0);
                OUT.set(None);
            }
            if tick > 1 && sim.object(BASTION).is_none() && OUT.with_borrow(Option::is_none) {
                let out = RIDERS.into_iter().filter(|&id| sim.object(ObjectId(id)).is_some());
                OUT.set(Some(out.collect()));
            }
            for held in sim.held() {
                if held.place == Place::Carrier(BASTION) {
                    assert_eq!(held.object.hp, held.object.max_hp(), "tick {tick}: hurt inside");
                }
            }
            let moving = (sim.object(BASTION).and_then(|o| o.mover.as_ref())).is_some_and(|m| m.momentum != Vec2::ZERO);
            for e in sim.events() {
                match *e {
                    SimEvent::Attacked { attacker, .. } if moving && RIDERS.contains(&attacker.0) => {
                        ON_THE_MOVE.with_borrow_mut(|n| *n += 1);
                    }
                    SimEvent::Crushed { crusher, .. } if crusher == BASTION => {
                        CRUSHES.with_borrow_mut(|n| *n += 1);
                    }
                    _ => {}
                }
            }
        },
        expect: |sim| {
            assert!(ON_THE_MOVE.with_borrow(|n| *n) > 0, "the riders fired on the move");
            assert!(CRUSHES.with_borrow(|n| *n) > 0, "it crushed one");
            let hp = sim.object(BASTION).map(|o| o.hp);
            assert!(hp.is_none(), "the Hands brought it down: {hp:?}");
            // The Hands' missiles in flight when it falls land near the four;
            // none of them is lost.
            assert_eq!(
                OUT.with_borrow(Clone::clone),
                Some(RIDERS.to_vec()),
                "the four came out alive"
            );
        },
    }
}
