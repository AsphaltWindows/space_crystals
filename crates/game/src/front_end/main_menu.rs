//! The main menu (`core/game_flow.md > Main Menu`): a column of buttons in a panel centred on the surface, over a
//! background that covers it all, in the colours of the HUD's bars and sections; the button under the cursor lights
//! up. Only Exit works yet; the other options show greyed, and a click on one does nothing.
//!
//! [`MainMenuLayout`] places the buttons, and finds the one under a click, so both agree without UI picking (headless
//! tests have none), as the playtest menu's layout does (`crate::playtest_menu::MenuLayout`).

use bevy::picking::Pickable;
use bevy::prelude::*;

use super::AppScreen;
use crate::hud::{BAR_BACKGROUND, SECTION_BACKGROUND, SECTION_BORDER, TEXT_COLOR};
use crate::input::{ActionState, InputAction};
use crate::platform::SurfaceSize;

/// Placeholder sizes, in percent of the surface height: a button, the gap between two, the panel's padding and the
/// labels' text.
const BUTTON_WIDTH_VH: f32 = 30.0;
const BUTTON_HEIGHT_VH: f32 = 6.0;
const GAP_VH: f32 = 1.5;
const PADDING_VH: f32 = 2.5;
const LABEL_TEXT_VH: f32 = 2.8;
/// The panel's and the buttons' border, in logical pixels.
const BORDER_PX: f32 = 1.0;
/// The button under the cursor (placeholder).
const HOVERED_BACKGROUND: Color = Color::srgb(0.20, 0.23, 0.29);
/// The label of an option that doesn't work yet (placeholder).
const GREYED_TEXT: Color = Color::srgb(0.36, 0.39, 0.44);
/// Behind the panel, all over the surface: the world camera's clear colour, which is off on a menu (placeholder).
const SCREEN_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.03);
/// Over every other UI node, which a world screen may have left behind.
const SCREEN_Z: i32 = i32::MAX;

/// One of the main menu's options (`core/game_flow.md > Main Menu`), a button.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum MainMenuButton {
    CustomGame,
    MapEditor,
    LoadReplay,
    Exit,
}

impl MainMenuButton {
    /// The buttons, top down.
    pub const ALL: [MainMenuButton; 4] = [
        MainMenuButton::CustomGame,
        MainMenuButton::MapEditor,
        MainMenuButton::LoadReplay,
        MainMenuButton::Exit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MainMenuButton::CustomGame => "Custom Game",
            MainMenuButton::MapEditor => "Map Editor",
            MainMenuButton::LoadReplay => "Load Replay",
            MainMenuButton::Exit => "Exit",
        }
    }

    /// Whether the option works yet: the others show greyed until their screens exist.
    pub fn enabled(self) -> bool {
        self == MainMenuButton::Exit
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

    /// The layout on a surface of `surface` logical pixels.
    pub fn of(surface: Vec2) -> Self {
        let vh = surface.y / 100.0;
        let size = Self::panel_vh() * vh;
        let panel = Rect::from_center_size(surface / 2.0, size);
        let buttons = (MainMenuButton::ALL.iter())
            .enumerate()
            .map(|(i, &button)| {
                let top = panel.min.y + (PADDING_VH + i as f32 * (BUTTON_HEIGHT_VH + GAP_VH)) * vh;
                let left = panel.min.x + PADDING_VH * vh;
                let rect = Rect::new(left, top, left + BUTTON_WIDTH_VH * vh, top + BUTTON_HEIGHT_VH * vh);
                (button, rect)
            })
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
            .add_systems(Update, use_main_menu.run_if(in_state(AppScreen::MainMenu)));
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
                    padding: UiRect::all(Val::Vh(PADDING_VH)),
                    row_gap: Val::Vh(GAP_VH),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(BORDER_PX)),
                    ..default()
                },
                BackgroundColor(BAR_BACKGROUND),
                BorderColor::all(SECTION_BORDER),
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                for button in MainMenuButton::ALL {
                    let text = if button.enabled() { TEXT_COLOR } else { GREYED_TEXT };
                    panel.spawn((
                        Name::new(button.label()),
                        button,
                        Node {
                            width: Val::Vh(BUTTON_WIDTH_VH),
                            height: Val::Vh(BUTTON_HEIGHT_VH),
                            flex_shrink: 0.0,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(BORDER_PX)),
                            ..default()
                        },
                        BackgroundColor(SECTION_BACKGROUND),
                        BorderColor::all(SECTION_BORDER),
                        Pickable::IGNORE,
                        children![(
                            Text::new(button.label()),
                            TextFont::from_font_size(FontSize::Vh(LABEL_TEXT_VH)),
                            TextColor(text),
                            Pickable::IGNORE,
                        )],
                    ));
                }
            });
        });
}

/// Lights the working button under the cursor, and does what a click on one says: Exit closes the game at once.
fn use_main_menu(
    actions: Res<ActionState>,
    size: Res<SurfaceSize>,
    mut buttons: Query<(&MainMenuButton, &mut BackgroundColor)>,
    mut exit: MessageWriter<AppExit>,
) {
    let layout = MainMenuLayout::of(size.logical());
    let hovered = (actions.cursor())
        .and_then(|at| layout.button_at(at))
        .filter(|button| button.enabled());
    for (&button, mut background) in &mut buttons {
        let color = if hovered == Some(button) {
            HOVERED_BACKGROUND
        } else {
            SECTION_BACKGROUND
        };
        background.set_if_neq(BackgroundColor(color));
    }
    if !actions.modal_pressed(InputAction::Select) {
        return;
    }
    match hovered {
        Some(MainMenuButton::Exit) => {
            info!("Main menu: exit");
            exit.write(AppExit::Success);
        }
        Some(MainMenuButton::CustomGame | MainMenuButton::MapEditor | MainMenuButton::LoadReplay) | None => {}
    }
}
