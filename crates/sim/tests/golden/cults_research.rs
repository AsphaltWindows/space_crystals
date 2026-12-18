//! The Cults' staffed research golden game (`factions/cults/structures/gunworks.md > Research > Gun Tuning`,
//! `core/tech_and_research.md > Research > Faction Exceptions > Cults — research is staffed by Recruits`): player 1
//! queues Gun Tuning Level 1 at its Gunworks, paid, with no Recruit inside: it makes no progress. One Recruit enters
//! and it gains one frame a frame; two more and it gains three; one is released and it gains two. Until it completes a
//! Militant hits a Cults Disciple (no armour) for 4; after, for 5.

use std::cell::RefCell;

use sc_sim::economy::RATIO_ONE;
use sc_sim::{HoldCommand, RecruitKind, secs};

use super::*;

// The objects, by id: 1 player 1's Gunworks, 2 to 4 its Recruits, 5 its Militant, 6 player 2's first Disciple, then the
// Disciples spawned at [`LATER`].
const GUNWORKS: ObjectId = ObjectId(1);
const MILITANT: ObjectId = ObjectId(5);
/// The Recruit that staffs it first, and the two that join it.
const FIRST: u32 = 2;
const MORE: [u32; 2] = [3, 4];
/// The research is queued in tick 1, empty; the first Recruit goes in, then two more, then one is released.
const ENTER_FIRST: Tick = secs(6.25);
const ENTER_MORE: Tick = secs(18.75);
const RELEASE: Tick = secs(28.125);
/// A tick past the research (60 s of one Recruit), where the second pair of Disciples comes.
const LATER: Tick = secs(62.5);
const END: Tick = secs(71.875);

type Hit = (Tick, f32);

#[derive(Default, Debug)]
struct Seen {
    /// Per tick: the Recruits inside the Gunworks and its research's progress (`None` once it is done).
    staff: Vec<(usize, Option<u32>)>,
    /// The Militant's hits: (tick, damage).
    hits: Vec<Hit>,
    /// The tick the research completed in.
    done: Option<Tick>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn p1(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn disciple(x: i32, y: i32) -> PlayerCommand {
    p1(Command::Debug(DebugCommand::Spawn {
        kind: ObjectKind::Disciple,
        owner: Some(P2),
        at: at(x, y),
        orientation: Default::default(),
    }))
}

pub(crate) fn cults_research() -> Game {
    let mut builder = ScenarioBuilder::new(&open(40, 16))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Gunworks, Some(P1), SpawnAt::Tile(TilePos::new(4, 4)));
    for y in [4, 5, 6] {
        builder = builder.spawn(ObjectKind::Recruit, Some(P1), at(9, y));
    }
    let builder =
        builder
            .spawn(ObjectKind::Militant, Some(P1), at(30, 10))
            .spawn(ObjectKind::Disciple, Some(P2), at(33, 10));
    let funds = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 100,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let research = p1(Command::Production {
        objects: vec![GUNWORKS],
        command: ProductionCommand::Research(Tech::GunTuningL1),
    });
    let release = p1(Command::Holding {
        objects: vec![GUNWORKS],
        command: HoldCommand::ReleaseOne(RecruitKind::Plain),
    });
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (1, funds),
            (1, research),
            (ENTER_FIRST, order(P1, [FIRST], OrderKind::Enter(GUNWORKS))),
            (ENTER_MORE, order(P1, MORE, OrderKind::Enter(GUNWORKS))),
            (RELEASE, release),
            (LATER, disciple(33, 10)),
            (LATER, disciple(34, 10)),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
                assert_eq!(sim.player(P1).map(|p| p.crystals), Some(0), "paid");
            }
            SEEN.with_borrow_mut(|seen| {
                let progress = sim.production_status(GUNWORKS).map(|s| s.progress);
                seen.staff.push((sim.held_in(GUNWORKS).len(), progress));
                for e in sim.events() {
                    match *e {
                        SimEvent::Hit { attacker, damage, .. } if attacker == MILITANT => {
                            seen.hits.push((tick, damage))
                        }
                        SimEvent::ResearchCompleted {
                            tech: Tech::GunTuningL1,
                            ..
                        } => seen.done = Some(tick),
                        _ => {}
                    }
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let done = seen.done.expect("Gun Tuning 1 completed");
                assert!(done < LATER, "done in {done}");
                // Each tick's progress against the one before, while the staff were the same in both: it gained one
                // frame a Recruit (`core/tech_and_research.md > Faction Exceptions`), none with no Recruit inside.
                let mut windows = BTreeMap::<usize, u32>::new();
                for (i, pair) in seen.staff.windows(2).enumerate() {
                    let (&(n, Some(before)), &(m, Some(after))) = (&pair[0], &pair[1]) else {
                        continue;
                    };
                    if n == m {
                        assert_eq!(
                            after - before,
                            n as u32 * RATIO_ONE,
                            "tick {}: {n} Recruits inside",
                            i + 2
                        );
                        *windows.entry(n).or_default() += 1;
                    }
                }
                for (n, least) in [(0, 180), (1, 300), (2, 200), (3, 160)] {
                    assert!(
                        windows.get(&n).copied().unwrap_or(0) >= least,
                        "{n} Recruits: {windows:?}"
                    );
                }
                assert_eq!(seen.staff[RELEASE as usize + 80].0, 2, "one was released, two staff");
                let (before, after): (Vec<&Hit>, Vec<&Hit>) = seen.hits.iter().partition(|h| h.0 < done);
                assert!(before.len() >= 2 && after.len() >= 2, "{:?}", seen.hits);
                assert!(before.iter().all(|h| h.1 == 4.0), "4 before Gun Tuning 1: {before:?}");
                assert!(after.iter().all(|h| h.1 == 5.0), "5 after: {after:?}");
            });
            let techs = &sim.player(P1).expect("in the game").techs;
            assert!(techs.contains(&Tech::GunTuningL1), "researched");
            assert_eq!(sim.held_in(GUNWORKS).len(), 2, "the staff stay inside");
        },
    }
}
