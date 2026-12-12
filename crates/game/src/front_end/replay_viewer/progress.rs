//! The replay viewer's progress bar (`core/game_flow.md > Replays > Replay viewer`): how far into the game the
//! playback is, the share of the recording played (its tick against `Playback::end_tick`) filled from the left, with
//! the game time played and the replay's length. Its toggle hides and shows it ([`ProgressBarShown`]). It takes the
//! mouse's UI picking, so a click on it doesn't reach the map; the click jumps to the tick at its share of the bar
//! ([`tick_at`]). While the jump takes, the bar shows how far it has got (`Playback::shown_tick`).

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_sim::Tick;

use super::VIEWER_Z;
use crate::front_end::AppScreen;
use crate::front_end::widgets::WidgetBox;
use crate::hud::results::game_time;
use crate::hud::{BAR_BACKGROUND, HUD_BAR_HEIGHT_VH, SECTION_BORDER, TEXT_COLOR};
use crate::replay::Playback;
use crate::sim_driver::SimRes;

/// Placeholder: the bar's height and its gap to the HUD Bar (percent of the surface height), its text's size, the
/// played part's colour.
const BAR_H_VH: f32 = 4.0;
const BAR_GAP_VH: f32 = 1.0;
const TEXT_VH: f32 = 2.4;
const PLAYED_COLOR: Color = Color::srgb(0.22, 0.42, 0.62);

/// Where the bar is: centred across the world view, just above the HUD Bar.
pub const PROGRESS_BAR: WidgetBox = WidgetBox::new(
    -60.0,
    100.0 - HUD_BAR_HEIGHT_VH - BAR_GAP_VH - BAR_H_VH,
    100.0,
    BAR_H_VH,
);

/// Whether the progress bar shows; it does when a playback starts.
#[derive(Resource, Debug, PartialEq, Eq)]
pub struct ProgressBarShown(pub bool);

impl Default for ProgressBarShown {
    fn default() -> Self {
        ProgressBarShown(true)
    }
}

/// What the bar shows at a tick.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplayProgress {
    /// The share played, 0 to 1.
    pub share: f32,
    /// The game time played, minutes and seconds.
    pub played: String,
    /// The replay's length, minutes and seconds.
    pub length: String,
}

impl ReplayProgress {
    /// At `tick` of a replay that ends at `end`. An empty replay is all played.
    pub fn at(tick: Tick, end: Tick) -> Self {
        let tick = tick.min(end);
        let share = if end == 0 { 1.0 } else { tick as f32 / end as f32 };
        ReplayProgress {
            share,
            played: game_time(tick),
            length: game_time(end),
        }
    }

    /// The bar's text.
    pub fn text(&self) -> String {
        format!("{} / {}", self.played, self.length)
    }
}

/// The tick a click at `x` on `bar`, the bar's rectangle, jumps to in a replay that ends at `end`: the click's share
/// of the bar's width times `end`, rounded, and within `0..=end`.
pub fn tick_at(bar: Rect, x: f32, end: Tick) -> Tick {
    let share = ((x - bar.min.x) / bar.width().max(1.0)).clamp(0.0, 1.0);
    ((f64::from(share) * f64::from(end)).round() as Tick).min(end)
}

/// The bar's root.
#[derive(Component)]
pub struct ReplayProgressBar;

/// The played part.
#[derive(Component)]
pub struct PlayedPart;

/// The bar's text ([`ReplayProgress::text`]).
#[derive(Component)]
pub struct ReplayProgressText;

pub(super) fn spawn_bar(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Replay progress bar"),
            ReplayProgressBar,
            PROGRESS_BAR,
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..PROGRESS_BAR.node()
            },
            BackgroundColor(BAR_BACKGROUND),
            BorderColor::all(SECTION_BORDER),
            DespawnOnExit(AppScreen::ReplayViewer),
            GlobalZIndex(VIEWER_Z),
            children![
                (
                    PlayedPart,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        height: percent(100),
                        width: percent(0),
                        ..default()
                    },
                    BackgroundColor(PLAYED_COLOR),
                    Pickable::IGNORE,
                ),
                (
                    ReplayProgressText,
                    Text::new(""),
                    TextFont::from_font_size(FontSize::Vh(TEXT_VH)),
                    TextColor(TEXT_COLOR),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .insert(Pickable::default());
}

/// Shows or hides the bar, and fills it to the tick played.
pub(super) fn show_bar(
    shown: Res<ProgressBarShown>,
    sim: Res<SimRes>,
    playback: Option<Res<Playback>>,
    mut bars: Query<&mut Visibility, With<ReplayProgressBar>>,
    mut played: Query<&mut Node, With<PlayedPart>>,
    mut texts: Query<&mut Text, With<ReplayProgressText>>,
) {
    let visibility = if shown.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut bar in &mut bars {
        bar.set_if_neq(visibility);
    }
    let Some(playback) = playback else {
        return;
    };
    let progress = ReplayProgress::at(playback.shown_tick(sim.tick()), playback.end_tick());
    for mut node in &mut played {
        let width = percent(progress.share * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    let text = progress.text();
    for mut t in &mut texts {
        if t.0 != text {
            t.0.clone_from(&text);
        }
    }
}
