//! The Pilgrim's golden game (`factions/cults/units/pilgrim.md`): an Airstrip behind a Scrap Hangar builds a Pilgrim of
//! two Recruits, which appears landed on its runway; three Militants board it; it takes off on the Drop order and
//! jumps them over a spot far to the west, where a Guard (whose attack hits air) shoots them as they fall; it circles
//! there; then it is ordered to Land on the Airstrip, flies back, lines up along the runway and lands.

use sc_sim::{DebugCommand, RecruitKind, SimConfig, secs};

use super::*;

const AIRSTRIP: ObjectId = ObjectId(1);
/// Player 1's Recruits (3, 4), which go in the Airstrip; the Pilgrim built from them takes the id 4.
const RECRUITS: [u32; 2] = [3, 4];
/// Player 1's three Militants, east of the Airstrip, which board the Pilgrim.
const MILITANTS: [u32; 3] = [5, 6, 7];
const PILGRIM: ObjectId = ObjectId(4);
/// The Pilgrim is queued in this tick, and finished 60 s (1920 ticks) on.
const TRAIN: Tick = secs(3.0);
/// The Militants are sent aboard, the Drop given over the spot, and the Land.
const BOARD: Tick = TRAIN + secs(62.5);
const DROP: Tick = BOARD + secs(12.5);
const LAND: Tick = DROP + secs(31.25);
/// The Guard is ordered onto a passenger while they fall (3 s, from about 92 s into the game).
const SHOOT: Tick = DROP + secs(17.5);
const END: Tick = LAND + secs(43.75);

/// Player 1 plays the Cults, player 2 the Syndicate (debug commands on: a debug command gives player 1 the Pilgrim's
/// 300
/// Space Crystals). The Airstrip (1) on tiles (30, 8) to (33, 9), a finished Scrap Hangar (2) beside it, the Pilgrim's
/// two Recruits go in at tick 1 and the Pilgrim is queued at [`TRAIN`]; it appears landed 60 s on. At [`BOARD`]
/// the
/// three Militants (ids 5 to 7, east of the runway) walk onto it; at [`DROP`] the Pilgrim takes off along the runway
/// and Drops them over the spot (8, 9); player 2's Guard (id 8), south of it, shoots the passengers as they fall;
/// the Pilgrim circles there; at [`LAND`] it is ordered to Land on the Airstrip and does.
pub(crate) fn cults_pilgrim() -> Game {
    let mut builder = ScenarioBuilder::new(&open(40, 18))
        .spawn(ObjectKind::Airstrip, Some(P1), SpawnAt::Tile(TilePos::new(30, 8)))
        .spawn(ObjectKind::ScrapHangar, Some(P1), SpawnAt::Tile(TilePos::new(30, 3)));
    for y in [7, 8] {
        builder = builder.spawn(ObjectKind::Recruit, Some(P1), at(35, y));
    }
    for y in [7, 8, 9] {
        builder = builder.spawn(ObjectKind::Militant, Some(P1), at(37, y));
    }
    builder = builder.spawn(GUARD, Some(P2), at(9, 10));
    let production = |command| PlayerCommand {
        player: P1,
        command: Command::Production {
            objects: vec![AIRSTRIP],
            command,
        },
    };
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
    let train = ProductionCommand::TrainFrom {
        kind: ObjectKind::Pilgrim,
        from: RecruitKind::Plain,
    };
    let commands = vec![
        (1, bank),
        (1, order(P1, RECRUITS, OrderKind::Enter(AIRSTRIP))),
        (TRAIN, production(train)),
        (BOARD, order(P1, MILITANTS, OrderKind::Enter(PILGRIM))),
        (DROP, order(P1, [PILGRIM.0], OrderKind::Drop(point(8, 9)))),
        (SHOOT, order(PlayerId(2), [8], OrderKind::Attack(ObjectId(5)))),
        (LAND, order(P1, [PILGRIM.0], OrderKind::Land(AIRSTRIP))),
    ];
    let mut scenario = builder.config(SimConfig::DEBUG).build();
    scenario.setup.players[0].faction = Faction::Cults;
    scenario.setup.players[1].faction = Faction::Syndicate;
    Game {
        scenario,
        commands,
        script: None,
        end: END,
        during: |_, _| {},
        expect: |sim| {
            assert!(
                sim.object(ObjectId(5)).is_none_or(|o| o.hp < Some(40.0)),
                "a falling Militant was shot"
            );
            let pilgrim = sim.object(PILGRIM).expect("the Pilgrim lives");
            assert!(sc_sim::landing::down(pilgrim), "it landed on the Airstrip again");
            assert_eq!(sc_sim::landing::at(pilgrim), Some(AIRSTRIP));
        },
    }
}
