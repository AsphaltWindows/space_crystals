//! A QA screen of the menus' widgets (`--widgets`): one of each, to look at and click. Not in the design.

use bevy::picking::Pickable;
use bevy::prelude::*;

use super::AppScreen;
use super::widgets::{self, ListRow, WidgetBox};

const SCREEN_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.03);

pub(super) struct GalleryPlugin;

impl Plugin for GalleryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppScreen::Widgets), spawn_gallery);
    }
}

fn spawn_gallery(mut commands: Commands) {
    let maps = (1..=12)
        .map(|i| match i {
            3 => ListRow::unavailable(format!("Map {i}"), "needs 4 players"),
            _ => ListRow::new(format!("Map {i}")),
        })
        .collect();
    commands
        .spawn((
            Name::new("Widget gallery"),
            DespawnOnExit(AppScreen::Widgets),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(SCREEN_BACKGROUND),
            Pickable::IGNORE,
            GlobalZIndex(i32::MAX),
        ))
        .with_children(|root| {
            root.spawn(widgets::menu_button(
                WidgetBox::new(-40.0, 10.0, 25.0, 6.0),
                "Start",
                true,
            ));
            root.spawn(widgets::menu_button(
                WidgetBox::new(-40.0, 18.0, 25.0, 6.0),
                "Back",
                false,
            ));
            let factions = ["GDO", "Colonists", "Syndicate", "Cults", "Random"];
            for (i, y) in [28.0, 36.0].into_iter().enumerate() {
                let options = factions.iter().map(|s| s.to_string()).collect();
                root.spawn(widgets::dropdown(WidgetBox::new(-40.0, y, 25.0, 6.0), options, i));
            }
            root.spawn(widgets::select_list(WidgetBox::new(-5.0, 10.0, 40.0, 24.0), maps));
        });
}
