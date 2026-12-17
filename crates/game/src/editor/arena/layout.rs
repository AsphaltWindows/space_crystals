//! An Arena setup's screen's fixed structure (`core/arena.md > Setup`), spawned on entering the screen and despawned
//! on leaving it: the toolbar, the setup's name and the saved setups (`core/arena.md > After a fight`) and the ground's
//! tools on the left, each side's faction and the fight's choices on the right, the status line, the F1 help and the
//! leave dialog. The texts that follow the setup are [`crate::editor::ui::texts`]'.

use bevy::prelude::*;
use sc_sim::{Faction, PlayerId};

use super::fight::{MODES, mode_label};
use super::placing::{side_index, side_kinds};
use crate::editor::actions::EditorAction;
use crate::editor::doc::EditorDoc;
use crate::editor::objects::faction_name;
use crate::editor::tools::Tool;
use crate::editor::ui::dialog::spawn_leave_dialog;
use crate::editor::ui::fields::{TextField, text_field};
use crate::editor::ui::layout::{
    field_row, note, separator, spawn_help, spawn_side_panel, spawn_status_line, spawn_terrain_sections, toolbar,
    toolbar_gap,
};
use crate::editor::ui::lists::{FileList, list_node};
use crate::editor::ui::texts::{PanelText, arena_help_text};
use crate::editor::ui::{
    DIM_TEXT, LEFT_PANEL_VH, RIGHT_PANEL_VH, SMALL_VH, TEXT, button, header, label, row, small_button,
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

/// The right panel: each side's faction and what it has (`core/arena.md > Setup`), then the fight's choices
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
        panel.spawn((SideKinds { side, shown: None }, row()));
    }
    panel.spawn(note(
        "Pick one of a side's units or structures, then click the ground to place it. Changing a side's faction \
         clears its units, structures and research.",
    ));

    panel.spawn(header("Selection"));
    panel.spawn((PanelText::Selection, label("", SMALL_VH, TEXT)));
    panel.spawn(row()).with_children(|r| {
        r.spawn(button("Delete", EditorAction::DeleteSelected));
    });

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
