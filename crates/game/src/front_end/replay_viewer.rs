//! The replay viewer's own UI (`core/game_flow.md > Replays > Replay viewer`), over the world and the HUD while a
//! replay plays back (`crate::replay::playback`): Leave, a [`widgets`] button in the world view's top-right corner,
//! below the top bar, which ends the playback and returns to the main menu ([`quit_to_menu`]).
//!
//! The viewer doesn't hold the input, so its buttons don't take the menus' modal clicks: a press of
//! `InputAction::Select` over one is its click. The button takes the mouse's UI picking, so the click doesn't reach
//! the map under it.

use bevy::picking::Pickable;
use bevy::prelude::*;

use super::AppScreen;
use super::launch::quit_to_menu;
use super::widgets::{self, MenuButton, WidgetBox};
use crate::hud::TOP_BAR_HEIGHT_VH;
use crate::input::{ActionState, InputAction};
use crate::platform::SurfaceSize;

/// Placeholder: the Leave button's size and its gap to the corner, in percent of the surface height.
const BUTTON_W_VH: f32 = 14.0;
const BUTTON_H_VH: f32 = 5.0;
const MARGIN_VH: f32 = 1.0;
/// Over the HUD, the results screen and the outcome banner.
const VIEWER_Z: i32 = i32::MAX - 1;

/// The viewer's buttons.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplayViewerButton {
    Leave,
}

impl ReplayViewerButton {
    /// Where the button is on a surface of `surface` logical pixels: Leave in the top-right corner below the top bar.
    pub fn widget_box(self, surface: Vec2) -> WidgetBox {
        let half_width_vh = surface.x / surface.y.max(1.0) * 50.0;
        WidgetBox::new(
            half_width_vh - MARGIN_VH - BUTTON_W_VH,
            TOP_BAR_HEIGHT_VH + MARGIN_VH,
            BUTTON_W_VH,
            BUTTON_H_VH,
        )
    }
}

pub(super) struct ReplayViewerPlugin;

impl Plugin for ReplayViewerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppScreen::ReplayViewer), spawn_viewer_ui)
            .add_systems(
                Update,
                (place_buttons, use_buttons)
                    .chain()
                    .run_if(in_state(AppScreen::ReplayViewer)),
            );
    }
}

fn spawn_viewer_ui(mut commands: Commands, size: Res<SurfaceSize>) {
    let button = ReplayViewerButton::Leave;
    // The menus' buttons ignore picking; this one takes it, over the map.
    commands
        .spawn((
            button,
            widgets::menu_button(button.widget_box(size.logical()), "Leave", true),
            DespawnOnExit(AppScreen::ReplayViewer),
            GlobalZIndex(VIEWER_Z),
        ))
        .insert(Pickable::default());
}

/// Keeps the buttons in their corner when the surface's shape changes.
fn place_buttons(size: Res<SurfaceSize>, mut buttons: Query<(&ReplayViewerButton, &mut WidgetBox, &mut Node)>) {
    for (button, mut at, mut node) in &mut buttons {
        let wanted = button.widget_box(size.logical());
        if *at != wanted {
            *at = wanted;
            node.margin.left = Val::Vh(wanted.x);
        }
    }
}

/// A press of Select over a button is its click: Leave ends the playback for the main menu.
fn use_buttons(
    actions: Res<ActionState>,
    size: Res<SurfaceSize>,
    buttons: Query<(&ReplayViewerButton, &WidgetBox, &MenuButton)>,
    mut commands: Commands,
) {
    let Some(at) = actions.cursor().filter(|_| actions.just_pressed(InputAction::Select)) else {
        return;
    };
    for (button, b, state) in &buttons {
        if state.enabled && b.rect(size.logical()).contains(at) {
            match button {
                ReplayViewerButton::Leave => commands.queue(quit_to_menu),
            }
        }
    }
}
