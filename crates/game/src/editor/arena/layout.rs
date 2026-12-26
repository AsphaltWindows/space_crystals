//! An Arena setup's screen's fixed structure (`core/arena.md > Setup`), spawned on entering the screen and despawned on
//! leaving it: the toolbar, the setup's name and the saved setups (`core/arena.md > After a fight`) and the ground's
//! tools on the left, each side's faction, running cost totals and objects and research, the setup's problems and the
//! fight's choices on the right, the selected object's settings over the ground ([`super::object`]), the status line,
//! the F1 help and the leave dialog. The texts that follow the setup are [`crate::editor::ui::texts`]'.

use bevy::prelude::*;
use sc_sim::economy::Price;
use sc_sim::{Faction, PlayerId};

use super::fight::{MODES, mode_label};
use super::object::spawn_object_panel;
use super::placing::{side_index, side_kinds};
use super::research::{ResearchRow, research_rows};
use crate::editor::actions::EditorAction;
use crate::editor::doc::EditorDoc;
use crate::editor::objects::faction_name;
use crate::editor::state::EditorUi;
use crate::editor::tools::Tool;
use crate::editor::ui::dialog::spawn_leave_dialog;
use crate::editor::ui::fields::{TextField, text_field};
use crate::editor::ui::layout::{
    field_row, note, separator, spawn_help, spawn_side_panel, spawn_status_line, spawn_terrain_sections, toolbar,
    toolbar_gap,
};
use crate::editor::ui::lists::{FileList, ProblemList, list_node};
use crate::editor::ui::starting::turn_row;
use crate::editor::ui::texts::{PanelText, arena_help_text};
use crate::editor::ui::{
    DIM_TEXT, LEFT_PANEL_VH, RIGHT_PANEL_VH, SMALL_VH, TEXT, button, column, header, label, row, small_button,
};
use crate::front_end::AppScreen;

const SCREEN: AppScreen = AppScreen::ArenaSetup;

/// The setup's two sides (`core/arena.md > Setup`, Two sides).
pub const SIDES: [PlayerId; 2] = [PlayerId(1), PlayerId(2)];

/// The tools of the toolbar: the ground's, and Place, which places a side's units and structures.
const TOOLS: [Tool; 5] = [Tool::Select, Tool::Paint, Tool::Elevation, Tool::Fill, Tool::Place];

pub fn spawn_arena_ui(mut commands: Commands) {
    spawn_toolbar(&mut commands);
    spawn_side_panel(&mut commands, SCREEN, "Arena ground", true, LEFT_PANEL_VH, |panel| {
        spawn_setup(panel);
        spawn_terrain_sections(panel);
    });
    spawn_side_panel(&mut commands, SCREEN, "Arena sides", false, RIGHT_PANEL_VH, spawn_sides);
    spawn_object_panel(&mut commands);
    spawn_status_line(&mut commands, SCREEN, "Arena status line");
    spawn_help(&mut commands, SCREEN, "Arena help", arena_help_text());
    spawn_leave_dialog(
        &mut commands,
        SCREEN,
        "Arena leave dialog",
        "Save this setup before leaving the Arena?",
    );
}

fn spawn_toolbar(commands: &mut Commands) {
    commands.spawn(toolbar(SCREEN, "Arena toolbar")).with_children(|bar| {
        for tool in TOOLS {
            bar.spawn(button(tool.label(), EditorAction::SetTool(tool)));
        }
        bar.spawn(separator());
        bar.spawn(button("Save", EditorAction::Save));
        bar.spawn(button("Undo", EditorAction::Undo));
        bar.spawn(button("Redo", EditorAction::Redo));
        bar.spawn(toolbar_gap());
        bar.spawn(button("Start", EditorAction::StartFight));
        bar.spawn(button("Main Menu", EditorAction::Leave));
    });
}

/// The setup's name, which names its file, and its file; then the saved setups, a click on one loading it
/// (`core/arena.md > After a fight`; `super::file`).
fn spawn_setup(panel: &mut ChildSpawnerCommands) {
    panel.spawn(header("Setup"));
    panel.spawn(field_row("Name")).with_children(|r| {
        r.spawn(text_field(TextField::MapName, "", 20.0));
    });
    panel.spawn((PanelText::File, label("", SMALL_VH, DIM_TEXT)));
    panel.spawn(note("Saved setups: click one to load it."));
    panel.spawn((FileList, list_node()));
    panel.spawn(row()).with_children(|r| {
        r.spawn(button("Refresh", EditorAction::RefreshFiles));
    });
}

/// The right panel: each side's faction and what it has (`core/arena.md > Setup`), the selection, what keeps the fight
/// from starting, listed as a map's problems are (`core/map_editor.md > Starting Layouts`), then the fight's choices
/// (`core/arena.md > The fight`).
fn spawn_sides(panel: &mut ChildSpawnerCommands) {
    for side in SIDES {
        panel.spawn(header(format!("Side {}", side.0)));
        panel.spawn(row()).with_children(|r| {
            for &faction in Faction::ALL {
                r.spawn(button(
                    faction_name(faction),
                    EditorAction::SetSideFaction(side, faction),
                ));
            }
        });
        panel.spawn((PanelText::Side(side), label("", SMALL_VH, TEXT)));
        for research in [false, true] {
            panel.spawn((SideTotals { side, research }, label("", SMALL_VH, TEXT)));
        }
        panel.spawn(row()).with_children(|r| {
            r.spawn(small_button("Units", EditorAction::ShowSideResearch(side, false)));
            r.spawn(small_button("Research", EditorAction::ShowSideResearch(side, true)));
        });
        panel.spawn((
            SideKinds { side, shown: None },
            SidePart { side, research: false },
            row(),
        ));
        panel.spawn((
            SideResearch { side, shown: None },
            SidePart { side, research: true },
            column(),
        ));
    }
    panel.spawn(note(
        "Pick one of a side's units or structures, then click the ground to place it. Under Research, pick a line's \
         level, or switch a one-off on or off. Changing a side's faction clears its units, structures and research.",
    ));

    panel.spawn(header("Selection"));
    panel.spawn((PanelText::Selection, label("", SMALL_VH, TEXT)));
    panel.spawn(row()).with_children(|r| {
        r.spawn(button("Delete", EditorAction::DeleteSelected));
    });
    panel.spawn(note(
        "Turn the selected object, or with Place what it places next (R, Shift+R, F, Shift+F)",
    ));
    panel.spawn(turn_row());

    panel.spawn((PanelText::ProblemsHeader, header("Problems")));
    panel.spawn((ProblemList, list_node()));

    panel.spawn(header("Fight"));
    panel.spawn(note("You play"));
    panel.spawn(row()).with_children(|r| {
        for side in SIDES {
            r.spawn(button(format!("Side {}", side.0), EditorAction::SetPlayedSide(side)));
        }
    });
    panel.spawn(note("The combat AI plays the other side"));
    panel.spawn(row()).with_children(|r| {
        for mode in MODES {
            r.spawn(button(mode_label(mode), EditorAction::SetCombatMode(mode)));
        }
    });
}

/// A side's palette: the kinds its faction can place (`core/arena.md > Setup`, What can be placed), for the faction
/// it shows.
#[derive(Component)]
pub struct SideKinds {
    pub side: PlayerId,
    shown: Option<Faction>,
}

/// Fills each side's palette anew when the side's faction differs from the one it shows (a palette spawned since
/// shows none). Picking a kind chooses it and the side for the Place tool.
pub fn rebuild_side_kinds(mut commands: Commands, doc: Res<EditorDoc>, mut lists: Query<(Entity, &mut SideKinds)>) {
    let Some(start) = doc.arena() else {
        return;
    };
    for (entity, mut list) in &mut lists {
        let Some(faction) = start.sides.get(side_index(list.side)).map(|s| s.faction) else {
            continue;
        };
        if list.shown == Some(faction) {
            continue;
        }
        list.shown = Some(faction);
        let side = list.side;
        let mut palette = commands.entity(entity);
        palette.despawn_children();
        palette.with_children(|r| {
            for kind in side_kinds(faction) {
                r.spawn(small_button(kind.def().name, EditorAction::SetSideKind(side, kind)));
            }
        });
    }
}

/// A side's research (`core/arena.md > Setup`, Research per side), for the faction it shows: its faction's rows
/// ([`research_rows`]) in their order, a level line's name with a button per level from 0, and each run of one-offs in
/// a row of buttons, one each, which switch it on or off. The buttons of each line's level and of the one-offs on are
/// lit (`crate::editor::ui::UiState::is_lit`).
#[derive(Component)]
pub struct SideResearch {
    pub side: PlayerId,
    shown: Option<Faction>,
}

/// Which part of a side's panel a node is, shown when the side's switch shows it (`EditorUi::side_research`): its
/// palette ([`SideKinds`]) or its research ([`SideResearch`]).
#[derive(Component)]
pub struct SidePart {
    pub side: PlayerId,
    pub research: bool,
}

/// Fills each side's research anew when the side's faction differs from the one it shows (one spawned since shows
/// none), as [`rebuild_side_kinds`] its palette.
pub fn rebuild_side_research(
    mut commands: Commands,
    doc: Res<EditorDoc>,
    mut lists: Query<(Entity, &mut SideResearch)>,
) {
    let Some(start) = doc.arena() else {
        return;
    };
    for (entity, mut list) in &mut lists {
        let Some(faction) = start.sides.get(side_index(list.side)).map(|s| s.faction) else {
            continue;
        };
        if list.shown == Some(faction) {
            continue;
        }
        list.shown = Some(faction);
        let side = list.side;
        let rows = research_rows(faction);
        let mut research = commands.entity(entity);
        research.despawn_children();
        research.with_children(|c| {
            for run in rows.chunk_by(|a, b| matches!((a, b), (ResearchRow::OneOff(_), ResearchRow::OneOff(_)))) {
                c.spawn(row()).with_children(|r| {
                    for &item in run {
                        match item {
                            ResearchRow::Line(line) => {
                                r.spawn(label(line.name(), SMALL_VH, TEXT));
                                for level in 0..=line.techs().len() as u8 {
                                    let action = EditorAction::SetSideLevel(side, line, level);
                                    r.spawn(small_button(level.to_string(), action));
                                }
                            }
                            ResearchRow::OneOff(tech) => {
                                r.spawn(small_button(item.name(), EditorAction::ToggleSideTech(side, tech)));
                            }
                        }
                    }
                });
            }
        });
    }
}

/// A side's running cost totals (`core/arena.md > Setup > Running cost totals`), under its faction whichever of its
/// parts is shown: its army's, or its research's, on a line of its own.
#[derive(Component)]
pub struct SideTotals {
    pub side: PlayerId,
    pub research: bool,
}

/// Writes each side's totals anew from `sc_sim::ArenaSide::totals` when the document changed (one spawned since
/// shows none), as [`rebuild_side_kinds`] fills its palette.
pub fn update_side_totals(doc: Res<EditorDoc>, mut texts: Query<(Ref<SideTotals>, &mut Text)>) {
    let Some(start) = doc.arena() else {
        return;
    };
    for (totals, mut text) in &mut texts {
        if !doc.is_changed() && !totals.is_added() {
            continue;
        }
        let Some(side) = start.sides.get(side_index(totals.side)) else {
            continue;
        };
        let all = side.totals();
        let value = if totals.research {
            format!("Research: {}", figures(all.research))
        } else {
            format!("Army: {}", figures(all.army))
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// A price's figures, its resources named as the HUD names them (`crate::hud::resources`): its Space Crystals, then
/// its Supplies, Alloys, Flux, Essence and Recruits, each where it isn't zero.
pub(super) fn figures(price: Price) -> String {
    let mut figures = vec![format!("{} Space Crystals", price.crystals)];
    match price.supplies {
        0 => {}
        1 => figures.push("1 Supply".into()),
        n => figures.push(format!("{n} Supplies")),
    }
    if price.alloys > 0 {
        figures.push(format!("{} Alloys", price.alloys));
    }
    if price.flux > 0 {
        figures.push(format!("{} Flux", price.flux));
    }
    if price.essence > 0 {
        figures.push(format!("{} Essence", price.essence));
    }
    match price.recruits {
        0 => {}
        1 => figures.push("1 Recruit".into()),
        n => figures.push(format!("{n} Recruits")),
    }
    figures.join(", ")
}

/// Shows each side's part its switch shows, and hides the other (`EditorUi::side_research`).
pub fn show_side_parts(ui: Res<EditorUi>, mut parts: Query<(Ref<SidePart>, &mut Node)>) {
    for (part, mut node) in &mut parts {
        if !ui.is_changed() && !part.is_added() {
            continue;
        }
        let shown = ui.side_research.get(side_index(part.side)) == Some(&part.research);
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each resource of a price is a figure of its own where it isn't zero: the designed costs in the refined
    /// resources, which the built-in rules charge as Space Crystals
    /// (`sc_sim::defs::ColonistsRules::refined_as_crystals`), and a Recruit.
    #[test]
    fn each_resource_is_a_figure_of_its_own() {
        let price = Price {
            crystals: 100,
            supplies: 1,
            flux: 75,
            alloys: 25,
            essence: 50,
            recruits: 2,
        };
        assert_eq!(
            figures(price),
            "100 Space Crystals, 1 Supply, 25 Alloys, 75 Flux, 50 Essence, 2 Recruits"
        );
        assert_eq!(figures(Price::of_crystals(0)), "0 Space Crystals");
    }
}
