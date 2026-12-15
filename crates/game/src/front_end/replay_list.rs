//! The replay list (`core/game_flow.md > Replays > Load Replay`): the replays saved in the folder games are saved to
//! ([`replays_dir`]), newest first, each a row of two lines: its date and time and its map, then each player's name,
//! faction and result. Picking a row loads the replay and plays it back ([`start_playback`]); Back returns to the
//! main menu.
//!
//! The list reads each file's info only ([`read_info`]), never its inputs. A replay saved before the info existed shows
//! the date and time of its file name, and can still be picked; a file whose info can't be read is greyed with the
//! reason; so is one recorded at another simulation rate than this version plays (`core/scale.md > SimulationFrame`),
//! its details shown. A replay that fails to load when picked shows the error under the list, which stays.
//!
//! The widgets are placed in the units of [`WidgetBox`]; [`ReplayListWidget`] marks each, for the tests.

use std::path::{Path, PathBuf};

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_sim::{GameResult, PlayerId, ReplayInfo};

use super::AppScreen;
use super::custom_game::MenuRecordings;
use super::launch::start_playback;
use super::widgets::{self, ListRow, SelectList, WidgetBox, WidgetEvent, use_widgets};
use crate::PlaybackSource;
use crate::editor::objects::faction_name;
use crate::hud::{LABEL_COLOR, TEXT_COLOR};
use crate::replay::{REPLAYS_DIR, load_replay, read_head};

/// Placeholder sizes, in percent of the surface height.
const TEXT_VH: f32 = 2.8;
const TITLE_VH: f32 = 4.0;
/// A row: two lines of text.
pub const ROW_VH: f32 = 7.5;
/// The list's place: nine rows high, wide enough for two players' names on a 4:3 surface.
pub const LIST_BOX: WidgetBox = WidgetBox::new(-65.0, 11.0, 130.0, 9.0 * ROW_VH);
const SCREEN_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.03);
/// The text of a replay that failed to load (placeholder).
const PROBLEM_COLOR: Color = Color::srgb(0.9, 0.4, 0.35);
const SCREEN_Z: i32 = i32::MAX;
/// Between a row's fields.
const GAP: &str = "   ";

/// The screen's parts, on the widgets and texts that make them.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplayListWidget {
    List,
    Back,
    /// The line shown instead of the list when there is no replay.
    Empty,
    /// Why the picked replay can't be played.
    Problem,
}

/// The folder the list shows: the one games are saved to, else `replays/` (when games aren't saved, the replays saved
/// before are still there).
pub fn replays_dir(recordings: &MenuRecordings) -> PathBuf {
    recordings.0.clone().unwrap_or_else(|| PathBuf::from(REPLAYS_DIR))
}

/// A replay file of the list.
#[derive(Clone, Debug)]
pub struct ReplayChoice {
    pub path: PathBuf,
    /// Its date and time: its info's, else its file name's.
    pub started: String,
    /// Its info: none for a replay saved before the info existed, or when it can't be read.
    pub info: Option<ReplayInfo>,
    /// Why its info can't be read.
    pub unreadable: Option<String>,
    /// Why this version can't play it: it was recorded at another simulation rate.
    pub refused: Option<String>,
}

impl ReplayChoice {
    /// The file at `path`, its info read.
    fn read(path: PathBuf) -> Self {
        let (info, unreadable, refused) = match read_head(&path) {
            Ok(head) => {
                let refused = head.check_rate().err().map(|wrong| format!("Can't be played: {wrong}"));
                (head.info, None, refused)
            }
            Err(error) => {
                // The reason without the file's path, which its row shows already.
                let prefix = format!("{}: ", path.display());
                let reason = error.strip_prefix(&prefix).map_or(error.clone(), str::to_string);
                (None, Some(reason), None)
            }
        };
        let started = match &info {
            Some(info) => info.started.clone(),
            None => started_from_name(&path),
        };
        Self {
            path,
            started,
            info,
            unreadable,
            refused,
        }
    }

    /// The row's text: the date and time and the map, then the players; the date and time alone without the info
    /// (an unreadable one's reason shows beside it).
    pub fn text(&self) -> String {
        if self.unreadable.is_some() {
            return self.started.clone();
        }
        let Some(info) = &self.info else {
            return format!("{}\n(no details saved)", self.started);
        };
        let players: Vec<String> = (info.players.iter())
            .map(|player| {
                let mut text = format!("{} ({})", player.name, faction_name(player.faction));
                if let Some(result) = player.result {
                    text.push(' ');
                    text.push_str(result_name(result));
                }
                text
            })
            .collect();
        format!(
            "{}{GAP}{}\n{}",
            self.started,
            info.map,
            players.join(&format!("{GAP}vs{GAP}"))
        )
    }

    fn row(&self) -> ListRow {
        match self.unreadable.as_ref().or(self.refused.as_ref()) {
            Some(reason) => ListRow::unavailable(self.text(), reason),
            None => ListRow::new(self.text()),
        }
    }
}

fn result_name(result: GameResult) -> &'static str {
    match result {
        GameResult::Victory => "Victory",
        GameResult::Defeat => "Defeat",
        GameResult::Draw => "Draw",
    }
}

/// The date and time of a saved replay's file name (`2026-12-12 14-30-05_2.json`), as its info writes them
/// (`2026-12-12 14:30:05`); the file name itself if it is not one of those.
fn started_from_name(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let date_time = stem.get(..19).filter(|text| {
        text.char_indices().all(|(i, c)| match i {
            4 | 7 => c == '-',
            10 => c == ' ',
            13 | 16 => c == '-',
            _ => c.is_ascii_digit(),
        })
    });
    match date_time {
        Some(text) => format!("{} {}", &text[..10], text[11..].replace('-', ":")),
        None => stem,
    }
}

/// The replay files of `dir` (`*.json`), newest first: by their date and time, then by their file name, both as
/// text. None if the folder doesn't exist.
pub fn scan_replays(dir: &Path) -> Vec<ReplayChoice> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut choices: Vec<ReplayChoice> = (entries.flatten())
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "json"))
        .map(ReplayChoice::read)
        .collect();
    choices.sort_by(|a, b| (&b.started, b.path.file_name()).cmp(&(&a.started, a.path.file_name())));
    choices
}

/// The list's replays, scanned when the screen is entered, in the list's order.
#[derive(Resource, Clone, Debug, Default)]
pub struct ReplayChoices(pub Vec<ReplayChoice>);

pub(super) struct ReplayListPlugin;

impl Plugin for ReplayListPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ReplayChoices>()
            .add_systems(OnEnter(AppScreen::ReplayList), spawn_replay_list)
            .add_systems(
                Update,
                use_replay_list
                    .after(use_widgets)
                    .run_if(in_state(AppScreen::ReplayList)),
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
fn text_at(at: WidgetBox, part: ReplayListWidget, content: impl Into<String>, color: Color) -> impl Bundle {
    (part, at, at.node(), text(content, TEXT_VH, color))
}

fn spawn_replay_list(mut commands: Commands, recordings: Res<MenuRecordings>) {
    let choices = scan_replays(&replays_dir(&recordings));
    let rows: Vec<ListRow> = choices.iter().map(ReplayChoice::row).collect();
    let empty = rows.is_empty();
    commands.insert_resource(ReplayChoices(choices));
    commands
        .spawn((
            Name::new("Load Replay"),
            DespawnOnExit(AppScreen::ReplayList),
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
                WidgetBox::new(LIST_BOX.x, 3.0, LIST_BOX.w, TITLE_VH).node(),
                text("Load Replay", TITLE_VH, TEXT_COLOR),
            ));
            if empty {
                let at = WidgetBox::new(LIST_BOX.x, LIST_BOX.y, LIST_BOX.w, ROW_VH);
                root.spawn(text_at(
                    at,
                    ReplayListWidget::Empty,
                    "No replays saved yet.",
                    LABEL_COLOR,
                ));
            } else {
                root.spawn((
                    ReplayListWidget::List,
                    widgets::select_list_of_rows(LIST_BOX, rows, ROW_VH),
                ));
            }
            root.spawn(text_at(
                WidgetBox::new(LIST_BOX.x, LIST_BOX.y + LIST_BOX.h + 1.0, LIST_BOX.w, 6.0),
                ReplayListWidget::Problem,
                "",
                PROBLEM_COLOR,
            ));
            root.spawn((
                ReplayListWidget::Back,
                widgets::menu_button(WidgetBox::new(LIST_BOX.x, 88.0, 20.0, 6.0), "Back", true),
            ));
        });
}

/// The replay of `choice`, loaded to be played back, or why it can't be.
pub fn load_choice(choice: &ReplayChoice) -> Result<PlaybackSource, String> {
    let replay = load_replay(&choice.path)?;
    if let Some(problem) = replay.scenario.validate().first() {
        return Err(format!("{} can't be played back: {problem}", choice.path.display()));
    }
    Ok(PlaybackSource {
        file: choice.path.clone(),
        replay,
    })
}

/// Back, and a pick in the list: the replay loaded and played back, or the error shown.
fn use_replay_list(
    mut events: MessageReader<WidgetEvent>,
    parts: Query<&ReplayListWidget>,
    choices: Res<ReplayChoices>,
    mut texts: Query<(&ReplayListWidget, &mut Text)>,
    mut lists: Query<&mut SelectList>,
    mut next: ResMut<NextState<AppScreen>>,
    mut commands: Commands,
) {
    for event in events.read() {
        match *event {
            WidgetEvent::Clicked(entity) if parts.get(entity) == Ok(&ReplayListWidget::Back) => {
                next.set(AppScreen::MainMenu);
            }
            WidgetEvent::Selected { list, index } if parts.get(list) == Ok(&ReplayListWidget::List) => {
                let Some(choice) = choices.0.get(index) else { continue };
                match load_choice(choice) {
                    Ok(source) => {
                        info!("Load Replay: {}", choice.path.display());
                        commands.queue(move |world: &mut World| start_playback(world, source, PlayerId(1)));
                    }
                    Err(error) => {
                        warn!("Load Replay: {error}");
                        for (part, mut shown) in &mut texts {
                            if *part == ReplayListWidget::Problem {
                                shown.0.clone_from(&error);
                            }
                        }
                        if let Ok(mut list) = lists.get_mut(list) {
                            list.selected = None;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
