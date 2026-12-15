//! Orders and commands to units all in stasis are refused with the unavailable-command feedback
//! (`systems/mechanics/stasis.md > Rules`; `systems/controls/interface.md > Pressing an unavailable command`), once per
//! press or click, by a right-click, plain or Shift, and by the panel's orders, targeted or not: their buttons grey and
//! say why. A selection with others besides gives the others the order and says nothing. The Psion's Preservation puts
//! it in stasis (`factions/colonists/units/psion.md > Preservation`).

use sc_sim::Reject;
use space_crystals::command_ui::CommandRefused;
use space_crystals::command_ui::feedback::{IN_STASIS_TEXT, TargetFeedback};
use space_crystals::command_ui::interface::WhyUnavailable;

use super::detection::drawn_at;
use super::psion_ui::{GROUND, psion_game, steps};
use super::*;
use KeyCode::{KeyD, KeyQ, KeyX, ShiftLeft};

/// The objects of [`psion_game`], by id: player 1's Psion and Lancer.
const PSION: u32 = 1;
const LANCER: u32 = 4;

/// How many refusals the client has said so far ([`CommandRefused`]).
#[derive(Resource, Default)]
struct Refusals(Vec<CommandRefused>);

fn count_refusals(mut said: MessageReader<CommandRefused>, mut refusals: ResMut<Refusals>) {
    refusals.0.extend(said.read().copied());
}

/// [`psion_game`] with its Psion put in stasis by its Preservation (D), and the refusals counted from then on.
fn psion_in_stasis() -> App {
    let mut app = psion_game();
    tap(&mut app, &[], KeyD);
    updates(&mut app, 2);
    still_in_stasis(&app);
    app.init_resource::<Refusals>().add_systems(Update, count_refusals);
    app.update();
    app.world_mut().resource_mut::<TargetFeedback>().since = None;
    app
}

/// The Psion's stasis (a tick a frame here) outlasted the test's presses and clicks.
fn still_in_stasis(app: &App) {
    assert!(app.world().resource::<SimRes>().stasis_of(ObjectId(PSION)).is_some());
}

/// The refusals said since the last call, and the message the line shows, cleared for the next.
fn said(app: &mut App) -> (Vec<CommandRefused>, Option<&'static str>) {
    let refusals = std::mem::take(&mut app.world_mut().resource_mut::<Refusals>().0);
    let mut feedback = app.world_mut().resource_mut::<TargetFeedback>();
    let shown = feedback.since.take().map(|_| feedback.text);
    (refusals, shown)
}

/// One refusal, for the stasis, and its message shown.
fn refused_once(app: &mut App) {
    let (refusals, shown) = said(app);
    let why: Vec<WhyUnavailable> = refusals.iter().map(|refused| refused.why).collect();
    assert_eq!(why, [WhyUnavailable::Refused(Reject::InStasis)]);
    assert_eq!(shown, Some(IN_STASIS_TEXT));
}

/// A right-click on the ground, plain then with Shift, and one on the Lancer, each says the stasis once and orders
/// nothing.
#[test]
fn a_right_click_refused_for_stasis_says_so_once() {
    let mut app = psion_in_stasis();
    let before = orders(&app).len();
    right_click(&mut app, GROUND, &[]);
    refused_once(&mut app);
    right_click(&mut app, GROUND, &[ShiftLeft]);
    refused_once(&mut app);
    let lancer = pos(&app, LANCER);
    right_click(&mut app, lancer, &[]);
    refused_once(&mut app);
    assert_eq!(orders(&app).len(), before);
    still_in_stasis(&app);
}

/// The panel's Move (Q, targeted) and Stop (X, instant) are greyed for the stasis: a press, by its hotkey or its
/// button, with Shift too, says so once, awaits no target and orders nothing.
#[test]
fn the_panels_orders_refused_for_stasis_say_so() {
    let mut app = psion_in_stasis();
    let before = orders(&app).len();
    for (key, at) in [(KeyQ, slot(0, 0)), (KeyX, slot(2, 1))] {
        tap(&mut app, &[], key);
        refused_once(&mut app);
        tap(&mut app, &[ShiftLeft], key);
        refused_once(&mut app);
        click_button(&mut app, at, &[]);
        refused_once(&mut app);
        assert_eq!(interface(&app), InterfaceState::DefaultState);
    }
    assert_eq!(orders(&app).len(), before);
    still_in_stasis(&app);
}

/// With the Lancer selected besides, a right-click moves the Lancer and a Stop stops it, the Psion left out by the
/// gate, and nothing is said.
#[test]
fn a_selection_with_others_gives_them_the_order_and_says_nothing() {
    let mut app = psion_in_stasis();
    let (psion, lancer) = (drawn_at(&mut app, PSION), drawn_at(&mut app, LANCER));
    select_around(&mut app, &[psion, lancer], &[PSION, LANCER]);
    said(&mut app);
    let before = orders(&app).len();
    right_click(&mut app, GROUND, &[]);
    assert_eq!(orders(&app).len(), before + 1);
    assert!(
        matches!(steps(&app, LANCER)[..], [OrderKind::Move(_)]),
        "{:?}",
        steps(&app, LANCER)
    );
    tap(&mut app, &[], KeyX);
    let stop = orders(&app).last().map(|given| given.kind);
    assert_eq!((orders(&app).len(), stop), (before + 2, Some(OrderKind::Stop)));
    assert_eq!(steps(&app, PSION), Vec::new());
    let (refusals, shown) = said(&mut app);
    assert_eq!((refusals, shown), (Vec::new(), None));
    still_in_stasis(&app);
}
