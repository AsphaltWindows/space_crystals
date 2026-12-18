//! Advanced Minelaying (`factions/gdo/structures/advanced_mechanics.md > Research > Advanced Minelaying`): the
//! Twister's mines' armour raised, mines already laid included, and kept by a defeated player's neutral mine
//! (`core/game_rules.md > On Defeat`); the Twister's stop to lay a mine shorter (`factions/gdo/units/twister.md >
//! Mines`).

use super::*;

const MINELAYING: Tech = Tech::AdvancedMinelaying;

/// Where player 1's mine lies.
const MINE_AT: Vec2 = Vec2::new(1300.0, 1200.0);

/// A mine of player 1's at [`MINE_AT`], and a Bastion of player 2's beside it, whose detection shows player 2 the
/// hidden mine: the mine's id.
fn mine_in_sight(t: &mut TestSim) -> ObjectId {
    let mine = spawn(t, ObjectKind::Mine, P1, SpawnAt::Point(MINE_AT));
    spawn(
        t,
        ObjectKind::Bastion,
        P2,
        SpawnAt::Point(Vec2::new(MINE_AT.x, MINE_AT.y + 96.0)),
    );
    mine
}

/// Grants `tech` to player 1 in the next tick and runs it.
fn grant(t: &mut TestSim, tech: Tech) {
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, tech);
    run_checked(t, now);
    assert!(techs(t).contains(&tech));
}

/// A mine laid before the research reads 12 / 12 and takes 13 of a Psion's 25; Advanced Minelaying completes, and it
/// reads 16 / 16 and takes 9. A Psion's strike sets the mine off, so the second reading is on a second mine,
/// laid before the research too.
#[test]
fn advanced_minelaying_raises_a_laid_mines_armour_to_16_and_16() {
    let mut t = started(gdo());
    let mine = mine_in_sight(&mut t);
    let other = spawn(
        &mut t,
        ObjectKind::Mine,
        P1,
        SpawnAt::Point(Vec2::new(MINE_AT.x, MINE_AT.y + 170.0)),
    );
    assert_eq!(
        armor(&t, mine),
        Armor {
            point: 12.0,
            full: 12.0
        }
    );
    assert_eq!(next_hit(&mut t, ObjectKind::Psion, mine), 13.0);

    grant(&mut t, MINELAYING);
    assert_eq!(
        armor(&t, other),
        Armor {
            point: 16.0,
            full: 16.0
        }
    );
    assert_eq!(next_hit(&mut t, ObjectKind::Psion, other), 9.0);
}

/// A defeated player's mine turns neutral and keeps Advanced Minelaying's armour, 16 / 16.
#[test]
fn a_defeated_players_neutral_mine_keeps_its_armour() {
    // A third player's Generator keeps the game going when player 1 is defeated (so far from the others that it takes
    // no part).
    let mut scenario = gdo()
        .spawn(ObjectKind::Generator, Some(PlayerId(3)), tile(36, 14))
        .build();
    scenario.map.slots.push(sc_sim::Slot::new(TilePos::new(36, 14)));
    scenario.setup = sc_sim::GameSetup::default_for(&scenario.map);
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    run_checked(&mut t, 1);
    let mine = spawn(&mut t, ObjectKind::Mine, P1, SpawnAt::Point(MINE_AT));
    grant(&mut t, MINELAYING);

    // Every structure of player 1's goes: the Deployment Center, two Generators and Advanced Mechanics.
    let now = t.sim().tick() + 1;
    for id in [1, 2, 3, AM.0] {
        t.debug_at(now, DebugCommand::Remove { id: ObjectId(id) });
    }
    run_checked(&mut t, now);
    assert!(t.sim().player(P1).expect("in the game").is_defeated());
    let o = t.sim().object(mine).expect("the mine");
    assert_eq!(
        (o.owner, o.kept_research),
        (None, Some(P1)),
        "neutral, keeping its research"
    );
    assert_eq!(t.sim().outcome(), None, "the game goes on");
    assert_eq!(
        armor(&t, mine),
        Armor {
            point: 16.0,
            full: 16.0
        }
    );
}

/// A Twister of player 1's, with Advanced Minelaying granted after it is on the map if `researched`, is ordered to lay
/// a mine 5 tiles east: the ticks it stood where the mine is laid before the mine appeared.
fn ticks_stopped_to_lay(researched: bool) -> usize {
    let mut t = started(gdo());
    let start = Vec2::new(600.0, 1200.0);
    let twister = spawn(&mut t, ObjectKind::Twister, P1, SpawnAt::Point(start));
    if researched {
        grant(&mut t, MINELAYING);
    }
    let now = t.sim().tick() + 1;
    let point = Vec2::new(start.x + 320.0, start.y);
    t.order_at(now, P1, &[twister], sc_sim::OrderKind::LayMine(point), false);
    let mines = |t: &TestSim| t.sim().objects().filter(|o| o.kind == ObjectKind::Mine).count();
    let mut track = Vec::new();
    while mines(&t) == 0 {
        assert!(t.sim().tick() < now + 600, "no mine by tick {}", now + 300);
        track.push(t.sim().object(twister).expect("the Twister").pos);
        step_checked(&mut t);
    }
    let at = t.sim().object(twister).expect("the Twister").pos;
    let stood = track.iter().rev().take_while(|&&pos| pos == at).count();
    assert!(stood < track.len(), "it drove there");
    stood
}

/// The Twister's stop to lay a mine is 16 ticks shorter with Advanced Minelaying (32 frames to 16).
#[test]
fn advanced_minelaying_shortens_the_stop_to_lay_by_16_ticks() {
    let (plain, researched) = (ticks_stopped_to_lay(false), ticks_stopped_to_lay(true));
    assert_eq!(
        plain - researched,
        16,
        "stood {plain} ticks plain, {researched} researched"
    );
}
