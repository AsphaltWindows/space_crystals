//! The playtest menu (`core/game_rules.md > Playtest menu (temporary)`): a simple temporary menu for playtests, in
//! games only (those of `crate::front_end::launch`). The map editor, its play-tests and a replay's playback keep their
//! own controls, and have no such menu.
//!
//! - **It opens** on F10 ([`InputAction::PlaytestMenu`]) and pauses the game: the sim doesn't step
//!   (`SimControl::paused`), the computer players don't think (`crate::ai_players`), QA's `--commands` wait for their
//!   tick, and no command reaches the sim, the command flow's input not running while the menu is open
//!   ([`menu_closed`]). It also opens when the game ends, with the outcome banner (`crate::hud::outcome`) above it
//!   ([`PlaytestMenu::GameEnd`]), and stays until Restart or Quit.
//! - **Its entries** ([`MenuButton`]): Resume, in F10's menu only, which closes it, as F10 again does; Restart; Quit.
//!   A click on a button chooses it.
//! - **An Arena fight's** (`Launch::is_fight`; `crate::editor::arena::after`) adds Edit before Quit, F10's during the
//!   fight (`core/arena.md > The fight`, Leaving mid-fight) and the end's (`core/arena.md > After a fight`): the
//!   fight left for its setup's screen, as it was left (`crate::editor::arena::after::edit_fight`). Its end's shows
//!   the fight's results above the buttons ([`MenuContent`]). Restart needs nothing more: the fight's own launch
//!   starts the same fight again, the combat AIs in the same modes.
//! - **Restart** ([`restart`]): starts again from the game's [`Launch`], in-process: a new sim, and every piece of the
//!   game's client state started over. The new game keeps its own replay (`crate::replay::record`).
//! - **Quit** (`crate::front_end::launch::quit_to_menu`): returns to the main menu (`core/game_flow.md`), the game's
//!   recording written one last time and the game torn down.
//! - **While it is open it holds the input** (`crate::input::Modal`): no selection, command, control group, camera key,
//!   wheel or edge pan reaches the game; F10, the full-screen toggle (F11, Alt + Enter) and the debug keys, which only
//!   change what the client shows (F2, F3), still work. The press that closes it does nothing else.
//! - **Its look** ([`panel`]), a placeholder: a simple centred panel with buttons, in the HUD's style.

mod panel;
pub(crate) mod restart;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use sc_sim::Sim;

use crate::ClientSystems;
use crate::command_ui::CommandUiSystems;
use crate::editor::arena::after::{FightResults, edit_fight};
use crate::front_end::launch::{Launch, quit_to_menu};
use crate::front_end::{AppScreen, world_shown};
use crate::input::{ActionState, InputAction, Modal, ReadActions};
use crate::platform::SurfaceSize;
use crate::sim_driver::{SimControl, SimRes};
pub use panel::{MenuLayout, MenuPart, MenuRoot, ResultsText};

/// Whether the playtest menu is open, and which (module docs).
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PlaytestMenu {
    #[default]
    Closed,
    /// F10's, during the game: the game is paused.
    Paused,
    /// The game is over: the menu shows under its result.
    GameEnd,
}

impl PlaytestMenu {
    /// The menu's entries, top down; an Arena fight's (`fight`) has Edit too (module docs).
    pub fn buttons(self, fight: bool) -> &'static [MenuButton] {
        use MenuButton::{Edit, Quit, Restart, Resume};
        match (self, fight) {
            (PlaytestMenu::Closed, _) => &[],
            (PlaytestMenu::Paused, false) => &[Resume, Restart, Quit],
            (PlaytestMenu::Paused, true) => &[Resume, Restart, Edit, Quit],
            (PlaytestMenu::GameEnd, false) => &[Restart, Quit],
            (PlaytestMenu::GameEnd, true) => &[Restart, Edit, Quit],
        }
    }
}

/// What the open menu shows besides its title: which buttons, and an Arena fight's results (module docs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuContent {
    /// Whether the game is an Arena fight (`Launch::is_fight`): its menu has Edit.
    pub fight: bool,
    /// The fight's results (`FightResults::lines`), above the buttons: at an Arena fight's end only.
    pub results: Vec<String>,
}

impl MenuContent {
    /// The content of `menu` in the game `launch` started, its sim `sim`: a game without a launch (a replay's
    /// playback, an editor's play-test) has no menu, so neither Edit nor results.
    pub fn of(menu: PlaytestMenu, launch: Option<&Launch>, sim: &Sim) -> Self {
        let fight = launch.is_some_and(Launch::is_fight);
        let results = match menu {
            PlaytestMenu::GameEnd if fight => FightResults::of(sim).map(|r| r.lines()).unwrap_or_default(),
            _ => Vec::new(),
        };
        Self { fight, results }
    }
}

/// One of the menu's entries (`core/game_rules.md > Playtest menu (temporary) > Options`), a button.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MenuButton {
    Resume,
    Restart,
    /// An Arena fight's only (module docs).
    Edit,
    Quit,
}

impl MenuButton {
    pub const ALL: [MenuButton; 4] = [
        MenuButton::Resume,
        MenuButton::Restart,
        MenuButton::Edit,
        MenuButton::Quit,
    ];

    /// The button's label. Placeholder wording.
    pub fn label(self) -> &'static str {
        match self {
            MenuButton::Resume => "Resume (F10)",
            MenuButton::Restart => "Restart",
            MenuButton::Edit => "Edit",
            MenuButton::Quit => "Quit",
        }
    }
}

/// The playtest menu of the games started by `crate::front_end::launch::start_game`: it runs while a game's
/// [`Launch`] is there, so not in the map editor, its play-tests or a replay's playback. Add it after
/// `SimDriverPlugin` and `HudPlugin`.
pub struct PlaytestMenuPlugin;

impl Plugin for PlaytestMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlaytestMenu>()
            .configure_sets(Update, CommandUiSystems::Input.run_if(menu_closed))
            .add_systems(Startup, panel::spawn_menu)
            // Right after the frame's input is read, so that the pause holds from this frame's step on, and the frame's
            // systems already see the input the menu holds.
            .add_systems(
                PreUpdate,
                use_menu
                    .after(ReadActions)
                    .run_if(world_shown)
                    .run_if(resource_exists::<Launch>),
            )
            .add_systems(Update, panel::show_menu.in_set(ClientSystems::Present))
            // Leaving the game hides the menu, which the world's sets no longer update.
            .add_systems(OnExit(AppScreen::InGame), panel::show_menu);
    }
}

/// Whether the playtest menu is closed: only then does the command flow's input run.
pub fn menu_closed(menu: Res<PlaytestMenu>) -> bool {
    *menu == PlaytestMenu::Closed
}

/// The game the menu is shown over, which decides its content ([`MenuContent::of`]): its launch, if a game runs, and
/// its sim.
#[derive(SystemParam)]
struct MenuGame<'w> {
    launch: Option<Res<'w, Launch>>,
    sim: Res<'w, SimRes>,
}

impl MenuGame<'_> {
    fn content(&self, menu: PlaytestMenu) -> MenuContent {
        MenuContent::of(menu, self.launch.as_deref(), &self.sim)
    }
}

/// What the menu changes: itself, the pause and the input it holds.
#[derive(SystemParam)]
struct MenuState<'w> {
    menu: ResMut<'w, PlaytestMenu>,
    control: ResMut<'w, SimControl>,
    modal: ResMut<'w, Modal>,
}

/// Opens and closes the menu, and does what its buttons say (module docs). The menu holds the input from the next
/// frame on (`Modal`).
fn use_menu(
    actions: Res<ActionState>,
    size: Res<SurfaceSize>,
    sim: Res<SimRes>,
    launch: Res<Launch>,
    state: MenuState,
    mut commands: Commands,
) {
    let MenuState {
        mut menu,
        mut control,
        mut modal,
    } = state;
    let opened = *menu;
    let clicked = (actions.modal_pressed(InputAction::Select))
        .then(|| actions.cursor())
        .flatten()
        .and_then(|cursor| {
            let content = MenuContent::of(opened, Some(&launch), &sim);
            MenuLayout::of_content(opened, &content, size.logical())?.button_at(cursor)
        });
    if sim.outcome().is_some() && opened != PlaytestMenu::GameEnd {
        *menu = PlaytestMenu::GameEnd;
    } else if actions.just_pressed(InputAction::PlaytestMenu) && opened != PlaytestMenu::GameEnd {
        // F10 opens the menu, and closes it again; the game end's stays.
        *menu = match opened {
            PlaytestMenu::Closed => PlaytestMenu::Paused,
            _ => PlaytestMenu::Closed,
        };
    } else if let Some(button) = clicked {
        match button {
            MenuButton::Resume => *menu = PlaytestMenu::Closed,
            MenuButton::Restart => {
                info!("Playtest menu: restarting the game");
                commands.queue(restart::restart);
            }
            MenuButton::Edit => {
                info!("Playtest menu: editing the fight");
                commands.queue(edit_fight);
            }
            MenuButton::Quit => {
                info!("Playtest menu: quitting to the main menu");
                commands.queue(quit_to_menu);
            }
        }
    }
    // The game pauses while F10's menu is open; the game end's stops it anyway (`SimControl::may_step`).
    if *menu != opened {
        control.paused = *menu == PlaytestMenu::Paused;
    }
    modal.set_if_neq(Modal(*menu != PlaytestMenu::Closed));
}
