//! The replay viewer's own UI (`core/game_flow.md > Replays > Replay viewer`), over the world and the HUD while a
//! replay plays back (`crate::replay::playback`). Its controls are [`widgets`] buttons in the world view, below the
//! top bar and above the HUD Bar, placed again when the surface's shape changes ([`ReplayViewerButton::widget_box`]):
//! - **Vision**, in the top-left corner: full vision, and one view per player of the replay. Full vision is the fog
//!   off (`crate::fog::FogOfWar`); a player's view is the fog on with that player local (`LocalPlayer`), so the fog,
//!   the minimap, the object visuals and what can be selected all show that player's own sight: the sim keeps every
//!   player's vision and memory (`Sim::vision`, `PlayerVision::remembered`), at any tick. A replay starts in full
//!   vision (`crate::front_end::launch::start_playback`). The debug keys (F2, F3) change the same two resources, and
//!   the buttons show whichever is current ([`ReplayVision::shown`]).
//! - **Speed**, left of Leave: pause and the [`ReplaySpeed`]s (`Pace::Scaled`). A speed resumes a paused playback;
//!   pause pauses and resumes it. Leaving gives the pace from before the playback back (`launch::end_game`).
//! - **Leave**, in the top-right corner: ends the playback and returns to the main menu ([`quit_to_menu`]).
//! - **The progress bar** ([`progress`]), above the HUD Bar, and its Hide / Show toggle beside it. A click on the
//!   bar jumps to that moment of the replay, backward or forward (`crate::replay::seek`); while the jump takes, only
//!   Leave and the bar act.
//! - **The result** ([`result`]): at the end, a banner across the world view.
//!
//! The current vision, speed or pause has a bright border ([`CURRENT_BORDER`]).
//!
//! The viewer doesn't hold the input, so its buttons don't take the menus' modal clicks: a press of
//! `InputAction::Select` over one is its click. The buttons and the bar take the mouse's UI picking, so the click
//! doesn't reach the map under them.
//!
//! Placeholders, the design being silent on how the viewer looks: the places, sizes and labels of its parts.

mod progress;
mod result;

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_sim::PlayerId;

use super::AppScreen;
use super::launch::quit_to_menu;
use super::widgets::{self, MenuButton, WidgetBox};
use crate::fog::FogOfWar;
use crate::hud::{SECTION_BORDER, TOP_BAR_HEIGHT_VH};
use crate::input::{ActionState, InputAction};
use crate::platform::SurfaceSize;
use crate::replay::Playback;
use crate::replay::playback::SPEEDS;
use crate::sim_driver::{LocalPlayer, Pace, SimControl, SimRes};

pub use progress::{PROGRESS_BAR, ProgressBarShown, ReplayProgress, ReplayProgressBar, ReplayProgressText, tick_at};
pub use result::{ReplayResult, ReplayResultBanner, ReplayResultText};

/// Placeholder: the buttons' sizes, gaps and margins, in percent of the surface height.
const LEAVE_W_VH: f32 = 14.0;
const BUTTON_H_VH: f32 = 5.0;
const FULL_VISION_W_VH: f32 = 20.0;
const PLAYER_VIEW_W_VH: f32 = 15.0;
const SPEED_W_VH: f32 = 9.0;
const TOGGLE_W_VH: f32 = 15.0;
const GAP_VH: f32 = 0.5;
const MARGIN_VH: f32 = 1.0;
/// Over the HUD, the results screen and the outcome banner.
const VIEWER_Z: i32 = i32::MAX - 1;
/// The border of the current vision, speed or pause (placeholder).
pub const CURRENT_BORDER: Color = Color::srgb(0.95, 0.80, 0.35);

/// What the viewer shows: everything, or what one player saw.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplayVision {
    Full,
    Player(PlayerId),
}

impl ReplayVision {
    /// The vision shown with `fog` and `local` the local player: full while the fog is off, else the local player's.
    pub fn shown(fog: FogOfWar, local: PlayerId) -> Self {
        if fog.enabled {
            ReplayVision::Player(local)
        } else {
            ReplayVision::Full
        }
    }

    fn label(self) -> String {
        match self {
            ReplayVision::Full => "Full vision".to_string(),
            ReplayVision::Player(player) => format!("Player {}", player.0),
        }
    }

    /// Its place in the vision row, from the left.
    fn slot(self) -> f32 {
        match self {
            ReplayVision::Full => 0.0,
            ReplayVision::Player(player) => {
                FULL_VISION_W_VH + GAP_VH + f32::from(player.0.saturating_sub(1)) * (PLAYER_VIEW_W_VH + GAP_VH)
            }
        }
    }
}

/// The playback speeds the viewer offers, slowest first: the first four of [`SPEEDS`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplaySpeed {
    Half,
    Once,
    Twice,
    FourTimes,
}

impl ReplaySpeed {
    pub const ALL: [ReplaySpeed; 4] = [
        ReplaySpeed::Half,
        ReplaySpeed::Once,
        ReplaySpeed::Twice,
        ReplaySpeed::FourTimes,
    ];

    /// The pace it sets.
    pub fn pace(self) -> Pace {
        SPEEDS[self as usize]
    }

    fn label(self) -> &'static str {
        match self {
            ReplaySpeed::Half => "0.5x",
            ReplaySpeed::Once => "1x",
            ReplaySpeed::Twice => "2x",
            ReplaySpeed::FourTimes => "4x",
        }
    }
}

/// The viewer's buttons.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReplayViewerButton {
    Leave,
    Vision(ReplayVision),
    Pause,
    Speed(ReplaySpeed),
    /// Hides and shows the progress bar ([`ProgressBarShown`]).
    ToggleBar,
}

impl ReplayViewerButton {
    /// Where the button is on a surface of `surface` logical pixels: Leave in the top-right corner below the top bar,
    /// pause and the speeds left of it, the visions in the top-left corner; the bar's toggle right of the bar.
    pub fn widget_box(self, surface: Vec2) -> WidgetBox {
        let half_width_vh = surface.x / surface.y.max(1.0) * 50.0;
        let top = TOP_BAR_HEIGHT_VH + MARGIN_VH;
        let leave_x = half_width_vh - MARGIN_VH - LEAVE_W_VH;
        let speed_x = |slot: usize| {
            let after = (ReplaySpeed::ALL.len() + 1 - slot) as f32;
            leave_x - 2.0 * GAP_VH - after * SPEED_W_VH - (after - 1.0) * GAP_VH
        };
        match self {
            ReplayViewerButton::Leave => WidgetBox::new(leave_x, top, LEAVE_W_VH, BUTTON_H_VH),
            ReplayViewerButton::Vision(vision) => {
                let w = match vision {
                    ReplayVision::Full => FULL_VISION_W_VH,
                    ReplayVision::Player(_) => PLAYER_VIEW_W_VH,
                };
                WidgetBox::new(-half_width_vh + MARGIN_VH + vision.slot(), top, w, BUTTON_H_VH)
            }
            ReplayViewerButton::Pause => WidgetBox::new(speed_x(0), top, SPEED_W_VH, BUTTON_H_VH),
            ReplayViewerButton::Speed(speed) => {
                WidgetBox::new(speed_x(speed as usize + 1), top, SPEED_W_VH, BUTTON_H_VH)
            }
            ReplayViewerButton::ToggleBar => WidgetBox::new(
                PROGRESS_BAR.x + PROGRESS_BAR.w + 2.0 * GAP_VH,
                PROGRESS_BAR.y + (PROGRESS_BAR.h - BUTTON_H_VH) / 2.0,
                TOGGLE_W_VH,
                BUTTON_H_VH,
            ),
        }
    }

    /// Whether it is the current choice: the vision shown, pause while paused, the pace while playing.
    pub fn is_current(self, vision: ReplayVision, paused: bool, pace: Pace) -> bool {
        match self {
            ReplayViewerButton::Vision(v) => v == vision,
            ReplayViewerButton::Pause => paused,
            ReplayViewerButton::Speed(speed) => !paused && speed.pace() == pace,
            ReplayViewerButton::Leave | ReplayViewerButton::ToggleBar => false,
        }
    }

    fn label(self, bar_shown: bool) -> String {
        match self {
            ReplayViewerButton::Leave => "Leave".to_string(),
            ReplayViewerButton::Vision(vision) => vision.label(),
            ReplayViewerButton::Pause => "Pause".to_string(),
            ReplayViewerButton::Speed(speed) => speed.label().to_string(),
            ReplayViewerButton::ToggleBar => toggle_label(bar_shown).to_string(),
        }
    }
}

/// The bar's toggle says what a click does.
fn toggle_label(bar_shown: bool) -> &'static str {
    if bar_shown { "Hide bar" } else { "Show bar" }
}

pub(super) struct ReplayViewerPlugin;

impl Plugin for ReplayViewerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProgressBarShown>()
            .add_systems(
                OnEnter(AppScreen::ReplayViewer),
                (spawn_viewer_ui, progress::spawn_bar, result::spawn_banner),
            )
            .add_systems(
                Update,
                (
                    place_buttons,
                    use_buttons.before(crate::replay::seek::advance_seek),
                    mark_current,
                    progress::show_bar,
                    result::show_banner,
                )
                    .chain()
                    .run_if(in_state(AppScreen::ReplayViewer)),
            );
    }
}

/// The buttons: Leave, a vision per player of the replay and full vision, pause and the speeds, the bar's toggle.
fn spawn_viewer_ui(
    mut commands: Commands,
    size: Res<SurfaceSize>,
    sim: Res<SimRes>,
    mut shown: ResMut<ProgressBarShown>,
) {
    shown.0 = true;
    let visions = std::iter::once(ReplayVision::Full).chain(sim.players().iter().map(|p| ReplayVision::Player(p.id)));
    let buttons = [ReplayViewerButton::Leave, ReplayViewerButton::Pause]
        .into_iter()
        .chain(visions.map(ReplayViewerButton::Vision))
        .chain(ReplaySpeed::ALL.map(ReplayViewerButton::Speed))
        .chain([ReplayViewerButton::ToggleBar]);
    for button in buttons {
        // The menus' buttons ignore picking; these take it, over the map.
        commands
            .spawn((
                button,
                widgets::menu_button(button.widget_box(size.logical()), button.label(true), true),
                DespawnOnExit(AppScreen::ReplayViewer),
                GlobalZIndex(VIEWER_Z),
            ))
            .insert(Pickable::default());
    }
}

/// Keeps the buttons in their places when the surface's shape changes.
fn place_buttons(size: Res<SurfaceSize>, mut buttons: Query<(&ReplayViewerButton, &mut WidgetBox, &mut Node)>) {
    for (button, mut at, mut node) in &mut buttons {
        let wanted = button.widget_box(size.logical());
        if *at != wanted {
            *at = wanted;
            node.margin.left = Val::Vh(wanted.x);
        }
    }
}

/// The resources the buttons change.
#[derive(bevy::ecs::system::SystemParam)]
struct ViewerControls<'w> {
    sim: Res<'w, SimRes>,
    playback: Option<ResMut<'w, Playback>>,
    fog: ResMut<'w, FogOfWar>,
    local: ResMut<'w, LocalPlayer>,
    control: ResMut<'w, SimControl>,
    pace: ResMut<'w, Pace>,
    bar_shown: ResMut<'w, ProgressBarShown>,
}

impl ViewerControls<'_> {
    /// The playback is over: at the recording's end, or the game's.
    fn over(&self) -> bool {
        self.playback
            .as_ref()
            .is_none_or(|playback| self.sim.tick() >= playback.end_tick())
            || self.sim.outcome().is_some()
    }

    /// What a click on `button` does, but Leave's.
    fn press(&mut self, button: ReplayViewerButton) {
        match button {
            ReplayViewerButton::Leave => {}
            ReplayViewerButton::Vision(ReplayVision::Full) => {
                self.fog.set_if_neq(FogOfWar { enabled: false });
            }
            ReplayViewerButton::Vision(ReplayVision::Player(player)) => {
                self.fog.set_if_neq(FogOfWar { enabled: true });
                self.local.set_if_neq(LocalPlayer(player));
            }
            ReplayViewerButton::Pause => {
                if !self.over() {
                    self.control.paused = !self.control.paused;
                }
            }
            ReplayViewerButton::Speed(speed) => {
                self.pace.set_if_neq(speed.pace());
                if !self.over() && self.control.paused {
                    self.control.paused = false;
                }
            }
            ReplayViewerButton::ToggleBar => self.bar_shown.0 = !self.bar_shown.0,
        }
    }
}

/// A press of Select over a button is its click: Leave ends the playback for the main menu; the others change the
/// vision, the pace, the pause or the bar ([`ViewerControls::press`]). A click on the progress bar, while it shows,
/// jumps to the tick at its share of the bar ([`progress::tick_at`], `Playback::seek_to`). While a seek is under
/// way, only Leave and the bar act.
fn use_buttons(
    actions: Res<ActionState>,
    size: Res<SurfaceSize>,
    buttons: Query<(&ReplayViewerButton, &WidgetBox, &MenuButton)>,
    mut controls: ViewerControls,
    mut commands: Commands,
) {
    let Some(at) = actions.cursor().filter(|_| actions.just_pressed(InputAction::Select)) else {
        return;
    };
    let seeking = controls.playback.as_ref().is_some_and(|p| p.seeking().is_some());
    for (&button, b, state) in &buttons {
        if state.enabled && b.rect(size.logical()).contains(at) {
            match button {
                ReplayViewerButton::Leave => commands.queue(quit_to_menu),
                _ if seeking => {}
                _ => controls.press(button),
            }
        }
    }
    let bar = PROGRESS_BAR.rect(size.logical());
    if controls.bar_shown.0
        && bar.contains(at)
        && let Some(playback) = controls.playback.as_mut()
    {
        let target = progress::tick_at(bar, at.x, playback.end_tick());
        playback.seek_to(target, &controls.sim);
    }
}

/// Borders the current choices ([`ReplayViewerButton::is_current`]) and names the bar's toggle after what it does.
fn mark_current(
    fog: Res<FogOfWar>,
    local: Res<LocalPlayer>,
    control: Res<SimControl>,
    pace: Res<Pace>,
    bar_shown: Res<ProgressBarShown>,
    mut buttons: Query<(&ReplayViewerButton, &mut BorderColor, &mut MenuButton)>,
) {
    let vision = ReplayVision::shown(*fog, local.0);
    for (&button, mut border, mut state) in &mut buttons {
        let color = if button.is_current(vision, control.paused, *pace) {
            CURRENT_BORDER
        } else {
            SECTION_BORDER
        };
        border.set_if_neq(BorderColor::all(color));
        if button == ReplayViewerButton::ToggleBar && state.label != toggle_label(bar_shown.0) {
            state.label = toggle_label(bar_shown.0).to_string();
        }
    }
}
