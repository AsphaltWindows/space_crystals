//! The main menu (`core/game_flow.md > Main Menu`): a column of buttons in a panel centred on the surface, over a
//! background that covers it all, in the colours of the HUD's bars and sections; the button under the cursor lights
//! up. Custom Game, Arena, Map Editor and Load Replay open their screens, Exit closes the game.
//!
//! The options are [`widgets`] buttons; [`MainMenuLayout`] says where they are, for the tests that click them.

use bevy::picking::Pickable;
use bevy::prelude::*;

use super::AppScreen;
use super::widgets::{self, WidgetBox, WidgetEvent, use_widgets};
use crate::hud::{BAR_BACKGROUND, SECTION_BORDER};

/// Placeholder sizes, in percent of the surface height: a button, the gap between two and the panel's padding.
const BUTTON_WIDTH_VH: f32 = 30.0;
const BUTTON_HEIGHT_VH: f32 = 6.0;
const GAP_VH: f32 = 1.5;
const PADDING_VH: f32 = 2.5;
/// The panel's border, in logical pixels.
const BORDER_PX: f32 = 1.0;
/// Behind the panel, all over the surface: the world camera's clear colour, which is off on a menu (placeholder).
const SCREEN_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.03);
/// Over every other UI node, which a world screen may have left behind.
const SCREEN_Z: i32 = i32::MAX;

/// One of the main menu's options (`core/game_flow.md > Main Menu`), a button.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum MainMenuButton {
    CustomGame,
    /// An Arena setup (`core/arena.md`).
    Arena,
    MapEditor,
    LoadReplay,
    Exit,
}

impl MainMenuButton {
    /// The buttons, top down.
    pub const ALL: [MainMenuButton; 5] = [
        MainMenuButton::CustomGame,
        MainMenuButton::Arena,
        MainMenuButton::MapEditor,
        MainMenuButton::LoadReplay,
        MainMenuButton::Exit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MainMenuButton::CustomGame => "Custom Game",
            MainMenuButton::Arena => "Arena",
            MainMenuButton::MapEditor => "Map Editor",
            MainMenuButton::LoadReplay => "Load Replay",
            MainMenuButton::Exit => "Exit",
        }
    }
}

/// Where the main menu's panel and buttons are on the surface, in logical pixels from its top-left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct MainMenuLayout {
    pub panel: Rect,
    /// The buttons, top down.
    pub buttons: Vec<(MainMenuButton, Rect)>,
}

impl MainMenuLayout {
    /// The panel's size in percent of the surface height.
    fn panel_vh() -> Vec2 {
        let n = MainMenuButton::ALL.len() as f32;
        Vec2::new(
            BUTTON_WIDTH_VH + 2.0 * PADDING_VH,
            2.0 * PADDING_VH + n * BUTTON_HEIGHT_VH + (n - 1.0) * GAP_VH,
        )
    }

    /// Where a button is, as a widget.
    fn widget_box(index: usize) -> WidgetBox {
        let top = 50.0 - Self::panel_vh().y / 2.0 + PADDING_VH + index as f32 * (BUTTON_HEIGHT_VH + GAP_VH);
        WidgetBox::new(-BUTTON_WIDTH_VH / 2.0, top, BUTTON_WIDTH_VH, BUTTON_HEIGHT_VH)
    }

    /// The layout on a surface of `surface` logical pixels.
    pub fn of(surface: Vec2) -> Self {
        let vh = surface.y / 100.0;
        let panel = Rect::from_center_size(surface / 2.0, Self::panel_vh() * vh);
        let buttons = (MainMenuButton::ALL.iter())
            .enumerate()
            .map(|(i, &button)| (button, Self::widget_box(i).rect(surface)))
            .collect();
        Self { panel, buttons }
    }

    /// The button at `at`, if one is.
    pub fn button_at(&self, at: Vec2) -> Option<MainMenuButton> {
        (self.buttons.iter())
            .find(|(_, rect)| rect.contains(at))
            .map(|(button, _)| *button)
    }

    /// Where `button` is.
    pub fn button(&self, button: MainMenuButton) -> Rect {
        (self.buttons.iter())
            .find(|(b, _)| *b == button)
            .map(|(_, rect)| *rect)
            .expect("the main menu has every button")
    }
}

/// The main menu's root: the whole surface.
#[derive(Component)]
pub struct MainMenuRoot;

pub(super) struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppScreen::MainMenu), spawn_main_menu)
            .add_systems(
                Update,
                use_main_menu.after(use_widgets).run_if(in_state(AppScreen::MainMenu)),
            );
    }
}

/// Spawns the menu, for as long as the main menu shows. Its nodes are sized in the units [`MainMenuLayout`] uses, so
/// they stay where it says on any surface.
fn spawn_main_menu(mut commands: Commands) {
    let panel = MainMenuLayout::panel_vh();
    commands
        .spawn((
            Name::new("Main menu"),
            MainMenuRoot,
            DespawnOnExit(AppScreen::MainMenu),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(SCREEN_BACKGROUND),
            Pickable::IGNORE,
            GlobalZIndex(SCREEN_Z),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Vh(panel.x),
                    height: Val::Vh(panel.y),
                    border: UiRect::all(px(BORDER_PX)),
                    ..default()
                },
                BackgroundColor(BAR_BACKGROUND),
                BorderColor::all(SECTION_BORDER),
                Pickable::IGNORE,
            ));
            for (i, button) in MainMenuButton::ALL.into_iter().enumerate() {
                root.spawn((
                    button,
                    widgets::menu_button(MainMenuLayout::widget_box(i), button.label(), true),
                ));
            }
        });
}

/// Does what a click on an option says: Custom Game, Arena (on a new setup: `crate::editor::arena::enter_arena`), Map
/// Editor (on a new default map: `crate::editor::enter_editor`) and Load Replay open their screens, Exit closes the
/// game at once.
fn use_main_menu(
    mut events: MessageReader<WidgetEvent>,
    buttons: Query<&MainMenuButton>,
    mut exit: MessageWriter<AppExit>,
    mut next: ResMut<NextState<AppScreen>>,
) {
    for event in events.read() {
        let WidgetEvent::Clicked(entity) = event else { continue };
        match buttons.get(*entity) {
            Ok(MainMenuButton::CustomGame) => next.set(AppScreen::CustomGame),
            Ok(MainMenuButton::Arena) => next.set(AppScreen::ArenaSetup),
            Ok(MainMenuButton::MapEditor) => next.set(AppScreen::Editor),
            Ok(MainMenuButton::LoadReplay) => next.set(AppScreen::ReplayList),
            Ok(MainMenuButton::Exit) => {
                info!("Main menu: exit");
                exit.write(AppExit::Success);
            }
            _ => {}
        }
    }
}
