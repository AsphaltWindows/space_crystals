//! The Custom Game screen (`core/game_flow.md > Custom Game`): the two players' rows (Player 1's faction; Player 2's
//! faction and the computer's profile), the list of the maps in `maps/` that have two or more start positions, the
//! picked map's name and description, Start and Back.
//!
//! Start rolls the setup from the clock ([`GameSetup::skirmish`]: Random factions, distinct random start positions),
//! builds the [`Launch`] and starts the game ([`start_game`]); the launch keeps the rolled setup, so Restart plays
//! the same game. A map that can't be played, or that is not a map file, is listed greyed with its reason
//! ([`MapChoice`]); Start stays greyed until a map is picked.
//!
//! The widgets are placed in the units of [`WidgetBox`]; [`CustomGameWidget`] marks each, for the tests that click
//! them.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_ai::Profile;
use sc_sim::{Faction, FactionChoice, GameSetup, MapDef, PlayerId, Scenario};

use super::AppScreen;
use super::launch::{Launch, start_game};
use super::widgets::{self, Dropdown, ListRow, MenuButton, SelectList, WidgetBox, WidgetEvent, use_widgets};
use crate::ai_players::AiSlot;
use crate::editor::files::{default_maps_dir, list_maps, load};
use crate::hud::{LABEL_COLOR, TEXT_COLOR};
use crate::replay::RecordingNames;

/// Placeholder sizes, in percent of the surface height.
const TEXT_VH: f32 = 2.8;
const TITLE_VH: f32 = 4.0;
const ROW_H: f32 = 5.0;
const SCREEN_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.03);
/// The text of a refused start (placeholder).
const PROBLEM_COLOR: Color = Color::srgb(0.9, 0.4, 0.35);
const SCREEN_Z: i32 = i32::MAX;

/// The faction dropdowns' options, in the design's order, Random last.
pub const FACTION_OPTIONS: [(&str, FactionChoice); 5] = [
    ("GDO", FactionChoice::Faction(Faction::Gdo)),
    ("Colonists", FactionChoice::Faction(Faction::Colonists)),
    ("Syndicate", FactionChoice::Faction(Faction::Syndicate)),
    ("Cults", FactionChoice::Faction(Faction::Cults)),
    ("Random", FactionChoice::Random),
];

/// Player 1's name, and Player 2's with the computer's profile (`core/game_flow.md > Custom Game > Players`).
pub fn player_names(profile: Profile) -> [String; 2] {
    [
        "Player 1".to_string(),
        format!("Player 2 (computer \"{}\")", profile.name()),
    ]
}

/// The screen's parts, on the widgets and texts that make them.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum CustomGameWidget {
    Player1Faction,
    Player2Faction,
    Profile,
    MapList,
    Start,
    Back,
    /// A player's name (`0` or `1`).
    Name(usize),
    /// The picked map's name and description.
    Details,
    /// Why a start was refused.
    Problem,
}

/// The folder the games started from the menus are saved in as replays, named by their date and time; none records
/// nothing (`--no-record`, QA runs and tests, which set one when they want it).
#[derive(Resource, Clone, Debug, Default)]
pub struct MenuRecordings(pub Option<PathBuf>);

/// Where the screen looks for maps: `maps/` at the repository root. A test points it elsewhere.
#[derive(Resource, Clone, Debug)]
pub struct CustomGameMaps(pub PathBuf);

impl Default for CustomGameMaps {
    fn default() -> Self {
        Self(default_maps_dir())
    }
}

/// A map of the list: playable, or greyed with a reason.
#[derive(Clone, Debug)]
pub struct MapChoice {
    pub path: PathBuf,
    pub name: String,
    pub description: String,
    pub map: Option<MapDef>,
    pub unplayable: Option<String>,
}

impl MapChoice {
    fn row(&self) -> ListRow {
        match &self.unplayable {
            Some(reason) => ListRow::unavailable(&self.name, reason),
            None => ListRow::new(&self.name),
        }
    }
}

/// The list's maps, scanned when the screen is entered, in the list's order.
#[derive(Resource, Clone, Debug, Default)]
pub struct MapChoices(pub Vec<MapChoice>);

/// Every map file of `dir` with two or more start positions; a file that is no map is listed greyed too.
pub fn scan_maps(dir: &Path) -> Vec<MapChoice> {
    let mut choices = Vec::new();
    for path in list_maps(dir) {
        match load(&path) {
            Ok(map) => {
                if map.slots.len() < 2 {
                    continue;
                }
                let problems = Scenario::new(map.clone()).validate();
                let unplayable = problems.first().map(|first| match problems.len() - 1 {
                    0 => first.to_string(),
                    more => format!("{first} (and {more} more)"),
                });
                choices.push(MapChoice {
                    name: map.name.clone(),
                    description: map.description.clone(),
                    unplayable,
                    map: Some(map),
                    path,
                });
            }
            Err(error) => choices.push(MapChoice {
                name: path
                    .file_stem()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                description: String::new(),
                map: None,
                unplayable: Some(error),
                path,
            }),
        }
    }
    choices
}

pub(super) struct CustomGamePlugin;

impl Plugin for CustomGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CustomGameMaps>()
            .init_resource::<MenuRecordings>()
            .init_resource::<MapChoices>()
            .add_systems(OnEnter(AppScreen::CustomGame), spawn_custom_game)
            .add_systems(
                Update,
                (use_custom_game, show_custom_game)
                    .chain()
                    .after(use_widgets)
                    .run_if(in_state(AppScreen::CustomGame)),
            );
    }
}

fn text(content: impl Into<String>, vh: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(FontSize::Vh(vh)),
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// A text at a [`WidgetBox`]'s place (it is no widget).
fn text_at(at: WidgetBox, part: CustomGameWidget, content: impl Into<String>, color: Color) -> impl Bundle {
    (
        part,
        Node {
            align_items: AlignItems::Center,
            ..at.node()
        },
        text(content, TEXT_VH, color),
    )
}

fn options(names: impl IntoIterator<Item = impl ToString>) -> Vec<String> {
    names.into_iter().map(|s| s.to_string()).collect()
}

fn spawn_custom_game(mut commands: Commands, dir: Res<CustomGameMaps>) {
    let choices = scan_maps(&dir.0);
    let rows = choices.iter().map(MapChoice::row).collect();
    commands.insert_resource(MapChoices(choices));
    let names = player_names(Profile::ALL[0]);
    let faction_options = || options(FACTION_OPTIONS.iter().map(|(name, _)| name));
    commands
        .spawn((
            Name::new("Custom Game"),
            DespawnOnExit(AppScreen::CustomGame),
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
            GlobalZIndex(SCREEN_Z),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    margin: UiRect::left(Val::Vh(-46.0)),
                    top: Val::Vh(3.0),
                    ..default()
                },
                text("Custom Game", TITLE_VH, TEXT_COLOR),
            ));
            // The players' rows.
            root.spawn(text_at(
                WidgetBox::new(-46.0, 12.0, 44.0, ROW_H),
                CustomGameWidget::Name(0),
                &names[0],
                TEXT_COLOR,
            ));
            root.spawn((
                CustomGameWidget::Player1Faction,
                widgets::dropdown(WidgetBox::new(0.0, 12.0, 18.0, ROW_H), faction_options(), 0),
            ));
            root.spawn(text_at(
                WidgetBox::new(-46.0, 20.0, 44.0, ROW_H),
                CustomGameWidget::Name(1),
                &names[1],
                TEXT_COLOR,
            ));
            root.spawn((
                CustomGameWidget::Player2Faction,
                widgets::dropdown(WidgetBox::new(0.0, 20.0, 18.0, ROW_H), faction_options(), 0),
            ));
            root.spawn((
                CustomGameWidget::Profile,
                widgets::dropdown(
                    WidgetBox::new(20.0, 20.0, 18.0, ROW_H),
                    options(Profile::ALL.iter().map(|p| p.name())),
                    0,
                ),
            ));
            // The map list and the picked map's details.
            root.spawn((
                CustomGameWidget::MapList,
                widgets::select_list(WidgetBox::new(-46.0, 30.0, 44.0, 44.0), rows),
            ));
            root.spawn(text_at(
                WidgetBox::new(2.0, 30.0, 44.0, 44.0),
                CustomGameWidget::Details,
                "Pick a map.",
                LABEL_COLOR,
            ));
            root.spawn(text_at(
                WidgetBox::new(-46.0, 76.0, 90.0, ROW_H),
                CustomGameWidget::Problem,
                "",
                PROBLEM_COLOR,
            ));
            root.spawn((
                CustomGameWidget::Back,
                widgets::menu_button(WidgetBox::new(-46.0, 86.0, 20.0, 6.0), "Back", true),
            ));
            root.spawn((
                CustomGameWidget::Start,
                widgets::menu_button(WidgetBox::new(26.0, 86.0, 20.0, 6.0), "Start", false),
            ));
        });
}

/// A dropdown's selected index, by its part.
fn selected(dropdowns: &Query<(&CustomGameWidget, &Dropdown)>, part: CustomGameWidget) -> usize {
    (dropdowns.iter())
        .find(|(p, _)| **p == part)
        .map_or(0, |(_, d)| d.selected)
}

/// The clock, as the seed of a roll.
fn clock_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// The game of the screen's settings on `choice`'s map: the roll of `seed`, the players' names, the computer's slot.
pub fn build_launch(
    choice: &MapChoice,
    factions: [FactionChoice; 2],
    profile: Profile,
    seed: u64,
    recordings: Option<&Path>,
) -> Result<Launch, String> {
    let map = choice.map.clone().ok_or("the map can't be read")?;
    let mut setup = GameSetup::skirmish(&map, &factions, seed).map_err(|e| e.to_string())?;
    // The map explored (`core/vision.md > Starting exploration`: on by default) and the infantry's start jitter, on
    // in every game the client launches (`SimConfig::start_explored`, `SimConfig::start_jitter`).
    setup.config.start_explored = true;
    setup.config.start_jitter = true;
    for (player, name) in setup.players.iter_mut().zip(player_names(profile)) {
        player.name = name;
    }
    let scenario = Scenario {
        map,
        setup,
        arena: None,
    };
    if let Some(problem) = scenario.validate().first() {
        return Err(problem.to_string());
    }
    Ok(Launch {
        scenario,
        player: PlayerId(1),
        ai: vec![AiSlot {
            player: PlayerId(2),
            profile,
        }],
        combat: Vec::new(),
        recording: recordings.map(|dir| (dir.to_path_buf(), RecordingNames::Saved)),
        restarts: 0,
    })
}

/// Back and Start. Start builds the game (module docs) and, if the roll is refused, shows why.
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
fn use_custom_game(
    mut events: MessageReader<WidgetEvent>,
    parts: Query<&CustomGameWidget>,
    dropdowns: Query<(&CustomGameWidget, &Dropdown)>,
    lists: Query<&SelectList>,
    choices: Res<MapChoices>,
    recordings: Res<MenuRecordings>,
    mut texts: Query<(&CustomGameWidget, &mut Text)>,
    mut next: ResMut<NextState<AppScreen>>,
    mut commands: Commands,
) {
    for event in events.read() {
        let WidgetEvent::Clicked(entity) = event else { continue };
        match parts.get(*entity) {
            Ok(CustomGameWidget::Back) => next.set(AppScreen::MainMenu),
            Ok(CustomGameWidget::Start) => {
                let Some(choice) = (lists.iter().next())
                    .and_then(|list| list.selected)
                    .and_then(|i| choices.0.get(i))
                else {
                    continue;
                };
                let faction = |part| FACTION_OPTIONS[selected(&dropdowns, part)].1;
                let profile = Profile::ALL[selected(&dropdowns, CustomGameWidget::Profile)];
                let factions = [
                    faction(CustomGameWidget::Player1Faction),
                    faction(CustomGameWidget::Player2Faction),
                ];
                let result = build_launch(choice, factions, profile, clock_seed(), recordings.0.as_deref());
                for (part, mut shown) in &mut texts {
                    if *part == CustomGameWidget::Problem {
                        shown.0 = result.as_ref().err().cloned().unwrap_or_default();
                    }
                }
                match result {
                    Ok(launch) => commands.queue(move |world: &mut World| start_game(world, launch)),
                    Err(error) => warn!("Custom Game: {error}"),
                }
            }
            _ => {}
        }
    }
}

/// Keeps the texts and Start in step with the widgets: Player 2's name with the profile, the picked map's details,
/// Start enabled once a map is picked.
fn show_custom_game(
    dropdowns: Query<(&CustomGameWidget, &Dropdown)>,
    lists: Query<&SelectList>,
    choices: Res<MapChoices>,
    mut texts: Query<(&CustomGameWidget, &mut Text)>,
    mut buttons: Query<(&CustomGameWidget, &mut MenuButton)>,
) {
    let picked = (lists.iter().next())
        .and_then(|list| list.selected)
        .and_then(|i| choices.0.get(i));
    let names = player_names(Profile::ALL[selected(&dropdowns, CustomGameWidget::Profile)]);
    for (part, mut shown) in &mut texts {
        let wanted = match part {
            CustomGameWidget::Name(i) => names[*i].clone(),
            CustomGameWidget::Details => match picked {
                Some(map) => format!("{}\n\n{}", map.name, map.description),
                None => "Pick a map.".to_string(),
            },
            _ => continue,
        };
        if shown.0 != wanted {
            shown.0 = wanted;
        }
    }
    for (part, mut button) in &mut buttons {
        if *part == CustomGameWidget::Start && button.enabled != picked.is_some() {
            button.enabled = picked.is_some();
        }
    }
}
