//! The editor UI's fixed structure, spawned on each entry into the editor and despawned when it is left. Lists and texts that follow the document are filled in by
//! [`super::lists`] and [`super::texts`], and the text fields by [`super::fields::refresh_fields`].

use bevy::prelude::*;
use bevy::ui_widgets::{ControlOrientation, ScrollArea, Scrollbar, ScrollbarThumb};

use super::dialog::{spawn_leave_dialog, spawn_new_map_dialog};
use super::fields::{TextField, text_field};
use super::lists::{
    FileList, OwnerList, PlayTestList, PresetEditor, PresetList, ProblemList, SlotList, SpawnFieldList, list_node,
};
use super::starting::{self, turn_row};
use super::texts::{HelpOverlay, PanelText, StatusText, help_text};
use super::{
    BORDER, DIM_TEXT, GAP_VH, LEFT_PANEL_VH, PANEL_BACKGROUND, RIGHT_PANEL_VH, SMALL_VH, STATUS_VH, ShownIn, TEXT,
    TEXT_VH, TOOLBAR_VH, button, header, label, row,
};
use crate::ClientMode;
use crate::editor::actions::EditorAction;
use crate::editor::objects::palette_groups;
use crate::editor::tools::{BRUSH_SIZES, ElevationMode, Tool};
use crate::front_end::AppScreen;

pub fn spawn_editor_ui(mut commands: Commands) {
    const SCREEN: AppScreen = AppScreen::Editor;
    spawn_toolbar(&mut commands);
    spawn_palette(&mut commands);
    spawn_properties(&mut commands);
    spawn_status_line(&mut commands, SCREEN, "Editor status line");
    spawn_help(&mut commands, SCREEN, "Editor help", help_text());
    spawn_new_map_dialog(&mut commands);
    spawn_leave_dialog(
        &mut commands,
        SCREEN,
        "Leave dialog",
        "Save this map before leaving the editor?",
    );
}

pub(crate) fn separator() -> impl Bundle {
    (
        Node {
            width: px(1),
            height: vh(TOOLBAR_VH * 0.6),
            margin: UiRect::horizontal(vh(0.6)),
            ..default()
        },
        BackgroundColor(BORDER),
    )
}

/// The toolbar along the top of `screen`, despawned on leaving it: spawn its buttons as children.
pub(crate) fn toolbar(screen: AppScreen, name: &'static str) -> impl Bundle {
    (
        Name::new(name),
        DespawnOnExit(screen),
        ShownIn(ClientMode::Editor),
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: vh(TOOLBAR_VH),
            padding: UiRect::horizontal(vh(1.0)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: vh(GAP_VH),
            border: UiRect::bottom(px(1)),
            ..default()
        },
        BackgroundColor(PANEL_BACKGROUND),
        BorderColor::all(BORDER),
    )
}

/// The empty node that pushes the toolbar's buttons after it to its right end.
pub(crate) fn toolbar_gap() -> Node {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}

fn spawn_toolbar(commands: &mut Commands) {
    commands
        .spawn(toolbar(AppScreen::Editor, "Editor toolbar"))
        .with_children(|bar| {
            for (text, action) in [
                ("New", EditorAction::NewMap),
                ("Save", EditorAction::Save),
                ("Undo", EditorAction::Undo),
                ("Redo", EditorAction::Redo),
            ] {
                bar.spawn(button(text, action));
            }
            bar.spawn(separator());
            for tool in Tool::ALL {
                bar.spawn(button(tool.label(), EditorAction::SetTool(tool)));
            }
            bar.spawn(toolbar_gap());
            bar.spawn(button("Grid (G)", EditorAction::ToggleGrid));
            bar.spawn(button("Slopes (K)", EditorAction::ToggleSlopes));
            bar.spawn(button("Whole map", EditorAction::FitMap));
            bar.spawn(button("Play-test (F5)", EditorAction::PlayTest));
            bar.spawn(button("Help (F1)", EditorAction::ToggleHelp));
            bar.spawn(button("Main Menu", EditorAction::Leave));
        });
}

/// The width of a side panel's scrollbar.
const SCROLLBAR_VH: f32 = 0.8;
/// The shortest its thumb gets, in pixels.
const MIN_THUMB_PX: f32 = 24.0;
const SCROLL_TRACK: Color = Color::srgb(0.10, 0.11, 0.14);
const SCROLL_THUMB: Color = Color::srgb(0.30, 0.34, 0.40);

/// A panel down one side of `screen`, between the toolbar and the status line, despawned on leaving the screen:
/// `fill` spawns its content, which scrolls with the wheel and with the scrollbar along its inner edge (the
/// leftovers: a panel scrollbar, and the right panel running past the bottom with 4 or more slots).
pub(crate) fn spawn_side_panel(
    commands: &mut Commands,
    screen: AppScreen,
    name: &'static str,
    left: bool,
    width_vh: f32,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let (left_px, right_px, border, direction) = if left {
        (px(0), auto(), UiRect::right(px(1)), FlexDirection::Row)
    } else {
        (auto(), px(0), UiRect::left(px(1)), FlexDirection::RowReverse)
    };
    let frame = commands
        .spawn((
            Name::new(name),
            DespawnOnExit(screen),
            ShownIn(ClientMode::Editor),
            Node {
                position_type: PositionType::Absolute,
                top: vh(TOOLBAR_VH),
                bottom: vh(STATUS_VH),
                left: left_px,
                right: right_px,
                width: vh(width_vh),
                flex_direction: direction,
                border,
                ..default()
            },
            BackgroundColor(PANEL_BACKGROUND),
            BorderColor::all(BORDER),
        ))
        .id();
    let content = commands
        .spawn((
            Name::new("Panel content"),
            ScrollArea,
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(vh(1.0)),
                row_gap: vh(GAP_VH),
                overflow: Overflow {
                    x: OverflowAxis::Clip,
                    y: OverflowAxis::Scroll,
                },
                ..default()
            },
            ChildOf(frame),
        ))
        .with_children(fill)
        .id();
    commands.spawn((
        Name::new("Panel scrollbar"),
        Scrollbar::new(content, ControlOrientation::Vertical, MIN_THUMB_PX),
        Node {
            width: vh(SCROLLBAR_VH),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(SCROLL_TRACK),
        ChildOf(frame),
        children![(ScrollbarThumb::default(), BackgroundColor(SCROLL_THUMB))],
    ));
}

pub(crate) fn note(text: &str) -> impl Bundle {
    label(text.to_string(), SMALL_VH, DIM_TEXT)
}

/// The left panel's Terrain and Height sections, which shape the ground on both screens that edit it.
pub(crate) fn spawn_terrain_sections(panel: &mut ChildSpawnerCommands) {
    panel.spawn(header("Terrain"));
    panel.spawn((PresetList, list_node()));
    panel.spawn(row()).with_children(|r| {
        r.spawn(label("Brush", SMALL_VH, DIM_TEXT));
        for size in BRUSH_SIZES {
            r.spawn(button(size.to_string(), EditorAction::SetBrush(size)));
        }
    });
    panel.spawn(label("Chosen preset", SMALL_VH, DIM_TEXT));
    panel.spawn((PresetEditor, list_node()));

    panel.spawn(header("Height"));
    panel.spawn(row()).with_children(|r| {
        for mode in ElevationMode::ALL {
            r.spawn(button(mode.label(), EditorAction::SetElevationMode(mode)));
        }
    });
    panel.spawn(row()).with_children(|r| {
        r.spawn(button("-", EditorAction::StepElevation(-1)));
        r.spawn((PanelText::ElevationLevel, label("", TEXT_VH, TEXT)));
        r.spawn(button("+", EditorAction::StepElevation(1)));
    });
    panel.spawn(note("Sets the brush's tile corners; slopes follow and stop at cliffs."));
}

fn spawn_palette(commands: &mut Commands) {
    spawn_side_panel(
        commands,
        AppScreen::Editor,
        "Editor palette",
        true,
        LEFT_PANEL_VH,
        |panel| {
            spawn_terrain_sections(panel);

            panel.spawn(header("Objects"));
            for group in palette_groups() {
                panel.spawn(label(group.title, SMALL_VH, DIM_TEXT));
                panel.spawn(row()).with_children(|r| {
                    for kind in group.kinds {
                        r.spawn(button(kind.def().name, EditorAction::SetKind(kind)));
                    }
                });
            }
            panel.spawn(note("Owner (resources are always neutral)"));
            panel.spawn((OwnerList, row()));
            panel.spawn(note("Structures turn as they are placed (R, Shift+R, F, Shift+F)"));
            panel.spawn(turn_row());
            panel.spawn((PanelText::Orientation, label("", SMALL_VH, TEXT)));

            panel.spawn(header("Player slots"));
            panel.spawn(note(
                "Each slot is a start position. On a symmetric map slots come in sets: you edit the first, its \
                 images follow.",
            ));
            panel.spawn((SlotList, list_node()));
            panel.spawn(row()).with_children(|r| {
                r.spawn(button("Add slots", EditorAction::AddSlots));
                r.spawn(button("Place start", EditorAction::SetTool(Tool::Start)));
                r.spawn(button("Place camera", EditorAction::SetTool(Tool::CameraStart)));
            });
            panel.spawn(note(
                "Markers belong to the lit slot. Select a camera start and press Delete to clear it.",
            ));

            starting::spawn_section(panel);
        },
    );
}

pub(crate) fn field_row(name: &str) -> impl Bundle {
    (
        row(),
        children![(
            label(name.to_string(), SMALL_VH, DIM_TEXT),
            Node {
                width: vh(6.0),
                ..default()
            }
        )],
    )
}

fn spawn_properties(commands: &mut Commands) {
    spawn_side_panel(
        commands,
        AppScreen::Editor,
        "Editor properties",
        false,
        RIGHT_PANEL_VH,
        |panel| {
            panel.spawn(header("Map"));
            panel.spawn(field_row("Name")).with_children(|r| {
                r.spawn(text_field(TextField::MapName, "", 20.0));
            });
            panel.spawn(note("Description"));
            panel.spawn(text_field(TextField::Description, "", 27.0));
            panel.spawn(field_row("Type")).with_children(|r| {
                r.spawn((PanelText::MapType, label("", SMALL_VH, TEXT)));
            });
            panel.spawn(field_row("Symmetry")).with_children(|r| {
                r.spawn((PanelText::Symmetry, label("", SMALL_VH, TEXT)));
            });
            panel.spawn(field_row("Size")).with_children(|r| {
                r.spawn(text_field(TextField::Width, "", 6.0));
                r.spawn(label("x", TEXT_VH, DIM_TEXT));
                r.spawn(text_field(TextField::Height, "", 6.0));
            });
            panel.spawn(note("Resizing keeps the top-left corner; Enter applies a field."));
            panel.spawn((PanelText::File, label("", SMALL_VH, DIM_TEXT)));

            panel.spawn(header("Selection"));
            panel.spawn((PanelText::Selection, label("", SMALL_VH, TEXT)));
            panel.spawn((SpawnFieldList, list_node()));
            panel.spawn(row()).with_children(|r| {
                r.spawn(button("Delete", EditorAction::DeleteSelected));
            });

            // Above the play-test's slots, which run long on maps with many slots: what keeps the map from being
            // played comes first.
            panel.spawn((PanelText::ProblemsHeader, header("Problems")));
            panel.spawn((ProblemList, list_node()));

            panel.spawn(header("Play-test"));
            panel.spawn(note(
                "Who plays which slot (not saved with the map): click a faction to change it.",
            ));
            panel.spawn((PlayTestList, list_node()));
            panel.spawn(field_row("Seed")).with_children(|r| {
                r.spawn(text_field(TextField::Seed, "", 20.0));
            });
            panel.spawn((PanelText::PlayTestOptions, label("", SMALL_VH, DIM_TEXT)));

            panel.spawn(header("Maps"));
            panel.spawn((FileList, list_node()));
            panel.spawn(row()).with_children(|r| {
                r.spawn(button("New map", EditorAction::NewMap));
                r.spawn(button("Refresh", EditorAction::RefreshFiles));
            });
        },
    );
}

/// The status line along the bottom of `screen`, despawned on leaving it.
pub(crate) fn spawn_status_line(commands: &mut Commands, screen: AppScreen, name: &'static str) {
    commands.spawn((
        Name::new(name),
        DespawnOnExit(screen),
        ShownIn(ClientMode::Editor),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(0),
            left: px(0),
            width: percent(100),
            height: vh(STATUS_VH),
            padding: UiRect::horizontal(vh(1.0)),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: vh(2.0),
            overflow: Overflow::clip(),
            border: UiRect::top(px(1)),
            ..default()
        },
        BackgroundColor(PANEL_BACKGROUND),
        BorderColor::all(BORDER),
        // The message never shrinks: when both don't fit, the info gives way, clipped at its end.
        children![
            (
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                children![(StatusText::Info, label("", SMALL_VH, TEXT), TextLayout::no_wrap())],
            ),
            (
                StatusText::Message,
                label("", SMALL_VH, TEXT),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ),
        ],
    ));
}

/// The F1 help of `screen`, showing `text`, despawned on leaving the screen. A play-test says so in the game's top
/// bar (`crate::hud::TopBarNote::PlayTest`), in place of the banner laid over it here, which covered its figures.
pub(crate) fn spawn_help(commands: &mut Commands, screen: AppScreen, name: &'static str, text: String) {
    commands.spawn((
        Name::new(name),
        DespawnOnExit(screen),
        HelpOverlay,
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        GlobalZIndex(10),
        Visibility::Hidden,
        children![(
            Node {
                padding: UiRect::all(vh(2.0)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(PANEL_BACKGROUND),
            BorderColor::all(BORDER),
            children![label(text, TEXT_VH, TEXT)],
        )],
    ));
}
