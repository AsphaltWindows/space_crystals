//! The replay viewer's result (`core/game_flow.md > Replays > Replay viewer`): when the playback is over, at the
//! recording's last tick or the game's end, a banner across the world view gives the result neutrally, from the
//! game played back (`Sim::outcome`): who won, or a draw, and each player's own result. A player who left the game
//! (their `Command::Leave` in the recording) was defeated by it, and is said to have left. The game's own banner and
//! results screen, a player's Victory or Defeat (`crate::hud::outcome`, `crate::hud::results`), don't show in a
//! playback. The banner never takes the pointer.
//!
//! Placeholders, the design being silent on how it looks: its texts, its band and sizes.

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_sim::{Command, GameResult, PlayerId, Replay, Sim};

use super::VIEWER_Z;
use crate::editor::objects::faction_name;
use crate::front_end::AppScreen;
use crate::hud::TEXT_COLOR;
use crate::replay::Playback;
use crate::sim_driver::SimRes;

/// Placeholder look: the band, the title's colour and the sizes of the title and the lines (percent of the surface
/// height), and where the band's top is (the middle of the world view).
const BAND_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
const TITLE_COLOR: Color = Color::srgb(0.62, 0.80, 0.95);
const TITLE_VH: f32 = 6.0;
const LINE_VH: f32 = 2.4;
const TOP_VH: f32 = 30.0;

/// What the banner says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayResult {
    /// Who won, or a draw; or that the recording ends before the game did.
    pub title: String,
    /// Each player in id order: their name, faction and result.
    pub lines: Vec<String>,
}

impl ReplayResult {
    /// The result of `sim`, played back from `replay`.
    pub fn of(sim: &Sim, replay: &Replay) -> Self {
        let name = |id: PlayerId| {
            sim.player(id)
                .map_or_else(|| format!("Player {}", id.0), |p| p.name.clone())
        };
        let title = match sim.outcome() {
            None => "The recording ends before the game did".to_string(),
            Some(outcome) if outcome.is_draw() => "Draw".to_string(),
            Some(outcome) => {
                let winners: Vec<String> = outcome.winners.iter().map(|&id| name(id)).collect();
                format!("{} wins", winners.join(" and "))
            }
        };
        let lines = sim
            .players()
            .iter()
            .map(|p| {
                let result = match (sim.outcome(), p.defeated_at) {
                    (Some(outcome), _) => match GameResult::of(outcome, p.id) {
                        GameResult::Victory => "Victory",
                        GameResult::Defeat => "Defeat",
                        GameResult::Draw => "Draw",
                    },
                    (None, Some(_)) => "Defeated",
                    (None, None) => "Still playing",
                };
                let left = if left_the_game(replay, p.id) {
                    ", left the game"
                } else {
                    ""
                };
                format!("{} ({}): {result}{left}", p.name, faction_name(p.faction))
            })
            .collect();
        ReplayResult { title, lines }
    }
}

/// Whether `player` left the recorded game.
fn left_the_game(replay: &Replay, player: PlayerId) -> bool {
    replay
        .inputs
        .iter()
        .flat_map(|inputs| &inputs.commands)
        .any(|c| c.player == player && matches!(c.command, Command::Leave))
}

/// The banner.
#[derive(Component)]
pub struct ReplayResultBanner;

/// The banner's texts.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplayResultText {
    /// [`ReplayResult::title`].
    Title,
    /// [`ReplayResult::lines`], one per line.
    Lines,
}

pub(super) fn spawn_banner(mut commands: Commands) {
    let text = |part: ReplayResultText, size_vh: f32, color: Color| {
        (
            part,
            Text::new(""),
            TextFont::from_font_size(FontSize::Vh(size_vh)),
            TextColor(color),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        )
    };
    commands.spawn((
        Name::new("Replay result"),
        ReplayResultBanner,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width: percent(100),
            top: Val::Vh(TOP_VH),
            padding: UiRect::axes(Val::Vh(1.0), Val::Vh(1.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Vh(0.8),
            ..default()
        },
        BackgroundColor(BAND_COLOR),
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppScreen::ReplayViewer),
        GlobalZIndex(VIEWER_Z - 1),
        children![
            text(ReplayResultText::Title, TITLE_VH, TITLE_COLOR),
            text(ReplayResultText::Lines, LINE_VH, TEXT_COLOR),
        ],
    ));
}

/// Shows the banner once the playback is over, with the result; hides it before.
pub(super) fn show_banner(
    sim: Res<SimRes>,
    playback: Option<Res<Playback>>,
    mut banners: Query<&mut Visibility, With<ReplayResultBanner>>,
    mut texts: Query<(&ReplayResultText, &mut Text)>,
) {
    let over = playback
        .as_ref()
        .is_some_and(|playback| sim.tick() >= playback.end_tick() || sim.outcome().is_some());
    let visibility = if over {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let mut appeared = false;
    for mut banner in &mut banners {
        appeared |= *banner != visibility && over;
        banner.set_if_neq(visibility);
    }
    let Some(playback) = playback.filter(|_| over && (appeared || sim.is_changed())) else {
        return;
    };
    let result = ReplayResult::of(&sim, &playback.replay);
    for (part, mut text) in &mut texts {
        let value = match part {
            ReplayResultText::Title => result.title.clone(),
            ReplayResultText::Lines => result.lines.join("\n"),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
