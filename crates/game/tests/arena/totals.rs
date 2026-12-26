//! A side's running cost totals on an Arena setup's screen (`core/arena.md > Setup > Running cost totals`): under its
//! faction, its army's on one line and its research's on another, each resource a figure of its own, following the
//! side's objects, research and faction.

use bevy::prelude::*;
use sc_sim::economy::price::{price, tech_price};
use sc_sim::{Faction, ObjectKind, PlayerId, ResearchLine, Tech};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::layout::SideTotals;

use super::{act, arena_setup, at, place};

const ONE: PlayerId = PlayerId(1);
const TWO: PlayerId = PlayerId(2);

const NO_RESEARCH: &str = "Research: 0 Space Crystals";

/// Side `side`'s totals as its panel shows them: its army's line, then its research's.
fn totals(app: &mut App, side: PlayerId) -> [String; 2] {
    let world = app.world_mut();
    let mut lines: Vec<_> = (world.query::<(&SideTotals, &Text)>().iter(world))
        .filter(|(totals, _)| totals.side == side)
        .map(|(totals, text)| (totals.research, text.0.clone()))
        .collect();
    lines.sort();
    match lines.as_slice() {
        [(false, army), (true, research)] => [army.clone(), research.clone()],
        other => panic!("side {}'s totals: {other:?}", side.0),
    }
}

/// Whether every side's totals are in view.
fn all_in_view(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut texts = world.query_filtered::<&Node, With<SideTotals>>();
    texts.iter(world).all(|node| node.display != Display::None)
}

/// `n` of `kind` placed for side `side` (an index) along tile row `y`, each one edit.
fn place_row(app: &mut App, side: usize, kind: ObjectKind, n: i32, y: i32) {
    for i in 0..n {
        place(app, side, kind, at(10 + 3 * i, y));
    }
}

/// Six Peacekeepers total 420 Space Crystals and four Guards 500; side 2's Laser Weapons at level 2 shows on its
/// research's line, its Supplies a figure of their own, its army's 500 unchanged; and the totals stay in view whichever
/// of its parts a side shows.
#[test]
fn each_sides_army_and_research_are_totalled_apart() {
    let mut app = arena_setup();
    act(
        &mut app,
        [
            A::SetSideFaction(ONE, Faction::Gdo),
            A::SetSideFaction(TWO, Faction::Syndicate),
        ],
    );
    place_row(&mut app, 0, ObjectKind::Peacekeeper, 6, 20);
    place_row(&mut app, 1, ObjectKind::Guard, 4, 40);
    assert_eq!(totals(&mut app, ONE), ["Army: 420 Space Crystals", NO_RESEARCH]);
    assert_eq!(totals(&mut app, TWO), ["Army: 500 Space Crystals", NO_RESEARCH]);

    act(&mut app, [A::SetSideLevel(TWO, ResearchLine::LaserWeapons, 2)]);
    let cost = tech_price(Tech::LaserWeaponsL1).plus(tech_price(Tech::LaserWeaponsL2));
    assert!(
        cost.crystals > 0 && cost.supplies > 1 && cost.flux + cost.recruits == 0,
        "{cost:?}"
    );
    let research = format!("Research: {} Space Crystals, {} Supplies", cost.crystals, cost.supplies);
    assert_eq!(
        totals(&mut app, TWO),
        ["Army: 500 Space Crystals".to_string(), research]
    );
    assert_eq!(totals(&mut app, ONE), ["Army: 420 Space Crystals", NO_RESEARCH]);

    assert!(all_in_view(&mut app));
    act(&mut app, [A::ShowSideResearch(TWO, true)]);
    assert!(all_in_view(&mut app), "with side 2's research shown");
}

/// A Disciple's Recruit is a figure of its own, after the army's Space Crystals, and a Psion counts what it charges:
/// its Essence and Flux as Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`).
#[test]
fn recruits_are_a_figure_of_their_own_and_a_psion_counts_what_it_charges() {
    let mut app = arena_setup();
    act(
        &mut app,
        [
            A::SetSideFaction(ONE, Faction::Colonists),
            A::SetSideFaction(TWO, Faction::Cults),
        ],
    );
    place(&mut app, 0, ObjectKind::Psion, at(10, 20));
    place(&mut app, 1, ObjectKind::Disciple, at(10, 40));
    let (psion, disciple) = (price(ObjectKind::Psion).unwrap(), price(ObjectKind::Disciple).unwrap());
    assert_eq!((psion.crystals, psion.flux, disciple.recruits), (200, 0, 1));
    assert_eq!(totals(&mut app, ONE), ["Army: 200 Space Crystals", NO_RESEARCH]);
    let recruit = format!("Army: {} Space Crystals, 1 Recruit", disciple.crystals);
    assert_eq!(totals(&mut app, TWO), [recruit.as_str(), NO_RESEARCH]);
}

/// Undo and Redo of a placement, a faction change and its Undo each update the side's totals.
#[test]
fn undo_of_a_placement_and_a_faction_change_update_the_totals() {
    let mut app = arena_setup();
    act(&mut app, [A::SetSideFaction(TWO, Faction::Syndicate)]);
    let guard = price(ObjectKind::Guard).unwrap().crystals;
    let army = |n: u32| format!("Army: {} Space Crystals", n * guard);
    for x in [10, 13] {
        act(
            &mut app,
            [A::SetSideKind(TWO, ObjectKind::Guard), A::Press(at(x, 40)), A::Release],
        );
    }
    assert_eq!(totals(&mut app, TWO)[0], army(2));
    act(&mut app, [A::Undo]);
    assert_eq!(totals(&mut app, TWO)[0], army(1));
    act(&mut app, [A::Redo]);
    assert_eq!(totals(&mut app, TWO)[0], army(2));

    act(&mut app, [A::SetSideLevel(TWO, ResearchLine::LaserWeapons, 2)]);
    let before = totals(&mut app, TWO);
    assert_ne!(before[1], NO_RESEARCH);
    act(&mut app, [A::SetSideFaction(TWO, Faction::Cults)]);
    assert_eq!(totals(&mut app, TWO), ["Army: 0 Space Crystals", NO_RESEARCH]);
    act(&mut app, [A::Undo]);
    assert_eq!(totals(&mut app, TWO), before);
}
