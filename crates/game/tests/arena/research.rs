//! A side's research on an Arena setup's screen (`core/arena.md > Setup`, Research per side): a line's level, a
//! one-off on or off, each one undo step; a faction change clearing it; the panel's rows; and the fight and a saved
//! setup keeping it.

use std::collections::BTreeSet;

use bevy::prelude::*;
use sc_sim::{Category, Faction, ObjectKind, PlayerId, ResearchLine, Tech};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::layout::{SidePart, SideResearch};
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::arena::research::{ResearchRow, research_rows};
use space_crystals::editor::files;
use space_crystals::editor::ui::{UiAction, UiState};
use space_crystals::front_end::AppScreen;

use super::after::start;
use super::{act, arena_dir, arena_setup, at, editor_doc, enter, place, shown, sides, sim};

const TWO: PlayerId = PlayerId(2);

/// Side `side`'s technologies (an index).
fn techs(app: &App, side: usize) -> BTreeSet<Tech> {
    sides(app).sides[side].techs.clone()
}

/// Whether `action`'s button is lit.
fn lit(app: &mut App, action: A) -> bool {
    app.world_mut()
        .run_system_cached_with(|In(action): In<A>, state: UiState| state.is_lit(&action), action)
        .expect("the editor's state")
}

/// The first one-off technology of `faction`'s research.
fn one_off_of(faction: Faction) -> Tech {
    (research_rows(faction).into_iter())
        .find_map(|row| match row {
            ResearchRow::OneOff(tech) => Some(tech),
            ResearchRow::Line(_) => None,
        })
        .expect("a one-off")
}

/// A unit of `faction` that can be placed.
fn unit_of(faction: Faction) -> ObjectKind {
    side_kinds(faction)
        .find(|k| k.def().category == Category::Unit)
        .expect("a unit")
}

/// Side 2's Laser Weapons at level 2 gives it levels 1 and 2, and only its level-2 button lit; at level 0, none of
/// them (`core/arena.md > Setup`, Research per side).
#[test]
fn a_lines_level_gives_its_levels_up_to_it() {
    let mut app = arena_setup();
    let line = ResearchLine::LaserWeapons;
    act(&mut app, [A::SetSideFaction(TWO, Faction::Syndicate)]);
    act(&mut app, [A::SetSideLevel(TWO, line, 2)]);
    assert_eq!(
        techs(&app, 1),
        BTreeSet::from([Tech::LaserWeaponsL1, Tech::LaserWeaponsL2])
    );
    assert!(techs(&app, 0).is_empty(), "side 1 keeps none");
    for level in 0..=3 {
        assert_eq!(
            lit(&mut app, A::SetSideLevel(TWO, line, level)),
            level == 2,
            "level {level}"
        );
    }
    act(&mut app, [A::SetSideLevel(TWO, line, 3)]);
    assert_eq!(techs(&app, 1), line.techs().iter().copied().collect());
    act(&mut app, [A::SetSideLevel(TWO, line, 0)]);
    assert!(techs(&app, 1).is_empty());
    assert!(lit(&mut app, A::SetSideLevel(TWO, line, 0)));
}

/// A one-off turned on comes with what it requires, and lights its button; turned off, it goes, with what requires
/// it. Research of another faction is refused.
#[test]
fn a_one_off_turns_on_with_what_it_requires_and_off() {
    let mut app = arena_setup();
    let faction = sides(&app).sides[1].faction;
    let tech = one_off_of(faction);
    let required: BTreeSet<Tech> = std::iter::successors(Some(tech), |t| t.def().requires).collect();
    act(&mut app, [A::ToggleSideTech(TWO, tech)]);
    assert_eq!(techs(&app, 1), required);
    assert!(lit(&mut app, A::ToggleSideTech(TWO, tech)));
    act(&mut app, [A::ToggleSideTech(TWO, tech)]);
    assert!(techs(&app, 1).is_empty());
    assert!(!lit(&mut app, A::ToggleSideTech(TWO, tech)));

    let foreign = (Faction::ALL.iter().copied())
        .find(|&f| f != faction)
        .map(one_off_of)
        .filter(|t| !research_rows(faction).contains(&ResearchRow::OneOff(*t)))
        .expect("another faction's one-off");
    act(&mut app, [A::ToggleSideTech(TWO, foreign)]);
    assert!(techs(&app, 1).is_empty(), "another faction's research");
}

/// Each edit of a side's research is one undo step, and a faction change clears the research as one more.
#[test]
fn research_edits_undo_and_redo_and_a_faction_change_clears_them() {
    let mut app = arena_setup();
    let line = ResearchLine::LaserWeapons;
    act(&mut app, [A::SetSideFaction(TWO, Faction::Syndicate)]);
    let tech = one_off_of(Faction::Syndicate);
    act(&mut app, [A::SetSideLevel(TWO, line, 3)]);
    act(&mut app, [A::ToggleSideTech(TWO, tech)]);
    let all: BTreeSet<Tech> = line.techs().iter().copied().chain([tech]).collect();
    assert_eq!(techs(&app, 1), all);
    act(&mut app, [A::Undo]);
    assert_eq!(techs(&app, 1), line.techs().iter().copied().collect());
    act(&mut app, [A::Undo]);
    assert!(techs(&app, 1).is_empty());
    act(&mut app, [A::Redo, A::Redo]);
    assert_eq!(techs(&app, 1), all);

    act(&mut app, [A::SetSideFaction(TWO, Faction::Cults)]);
    assert!(techs(&app, 1).is_empty(), "a faction change clears them");
    act(&mut app, [A::Undo]);
    assert_eq!(
        (sides(&app).sides[1].faction, techs(&app, 1)),
        (Faction::Syndicate, all)
    );
}

/// Each side's part of the panel switches between its palette and its research; the research has a button per level
/// of each of its faction's lines and one per one-off, and follows the side's faction.
#[test]
fn each_side_switches_between_its_units_and_its_research() {
    let mut app = arena_setup();
    let shown_parts = |app: &mut App| -> Vec<(PlayerId, bool)> {
        let world = app.world_mut();
        let mut parts: Vec<_> = (world.query::<(&SidePart, &Node)>().iter(world))
            .filter(|(_, node)| node.display != Display::None)
            .map(|(part, _)| (part.side, part.research))
            .collect();
        parts.sort();
        parts
    };
    assert_eq!(shown_parts(&mut app), [(PlayerId(1), false), (TWO, false)]);
    assert!(lit(&mut app, A::ShowSideResearch(TWO, false)));
    act(&mut app, [A::ShowSideResearch(TWO, true)]);
    assert_eq!(shown_parts(&mut app), [(PlayerId(1), false), (TWO, true)]);
    assert!(lit(&mut app, A::ShowSideResearch(TWO, true)));
    assert!(
        editor_doc(&app).arena().is_some() && !editor_doc(&app).can_undo(),
        "not an edit"
    );

    act(&mut app, [A::SetSideFaction(TWO, Faction::Syndicate)]);
    app.update();
    let world = app.world_mut();
    let research = (world.query::<(Entity, &SideResearch)>().iter(world))
        .find(|(_, r)| r.side == TWO)
        .map(|(e, _)| e)
        .expect("side 2's research");
    let mut actions = Vec::new();
    for row in world.get::<Children>(research).expect("rows").iter() {
        for item in world.get::<Children>(row).into_iter().flatten() {
            actions.extend(world.get::<UiAction>(*item).map(|a| a.0.clone()));
        }
    }
    let mut expected = Vec::new();
    for row in research_rows(Faction::Syndicate) {
        match row {
            ResearchRow::Line(line) => {
                expected.extend((0..=line.techs().len() as u8).map(|level| A::SetSideLevel(TWO, line, level)));
            }
            ResearchRow::OneOff(tech) => expected.push(A::ToggleSideTech(TWO, tech)),
        }
    }
    assert_eq!(actions, expected);
}

/// The fight started from the setup gives each side's player the side's technologies, and a setup saved and loaded
/// keeps them.
#[test]
fn the_fight_and_a_saved_setup_keep_each_sides_research() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    act(
        &mut app,
        [
            A::SetName("Research kept".into()),
            A::SetSideFaction(PlayerId(1), a),
            A::SetSideFaction(TWO, b),
        ],
    );
    place(&mut app, 0, unit_of(a), at(10, 32));
    place(&mut app, 1, unit_of(b), at(50, 32));
    act(
        &mut app,
        [
            A::SetSideLevel(PlayerId(1), ResearchLine::FieldArmor, 2),
            A::ToggleSideTech(PlayerId(1), one_off_of(a)),
            A::SetSideLevel(TWO, ResearchLine::EnhancedConstitution, 3),
        ],
    );
    let setup = sides(&app).clone();
    assert!(setup.sides.iter().all(|side| !side.techs.is_empty()), "{setup:?}");

    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("research_kept.json");
    assert_eq!(files::load_arena(&path).map(|saved| saved.start), Ok(setup.clone()));
    act(&mut app, [A::Leave]);
    app.update();
    assert_eq!(shown(&app), AppScreen::MainMenu);
    enter(&mut app, AppScreen::ArenaSetup);
    assert!(techs(&app, 0).is_empty() && techs(&app, 1).is_empty(), "a new setup");
    act(&mut app, [A::Open(path)]);
    assert_eq!(sides(&app), &setup, "loaded back");

    start(&mut app);
    for (i, side) in setup.sides.iter().enumerate() {
        let id = PlayerId(i as u8 + 1);
        let player = sim(&app).player(id).expect("the side's player");
        assert_eq!(player.techs, side.techs, "side {}", id.0);
    }
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}
