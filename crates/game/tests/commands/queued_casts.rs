//! Queued casts in the client (`systems/mechanics/energy_and_effects.md > Queueing`): Shift on a cast greyed only for
//! its cooldown or its energy queues it all the same, judged at its turn; a step dropped at its turn says why, as its
//! press would; the orders a queued Preservation drops as it goes off give the stasis's refusal once
//! (`systems/mechanics/stasis.md > Rules`, `factions/colonists/units/psion.md > Preservation`).

use bevy::prelude::*;
use sc_sim::defs::{OnSelfEffect, SpellKey};
use sc_sim::{AreaAbility, Command, ObjectId, OrderKind, PlayerId, Target};
use space_crystals::command_ui::feedback::{IN_STASIS_TEXT, NO_ANCHOR_TEXT, NOT_ENOUGH_ENERGY_TEXT, TargetFeedback};
use space_crystals::command_ui::{InterfaceState, PanelCommand};

use super::prayer_mobile::prayer_mobile_game;
use super::psion_ui::{GROUND, psion_game, steps};
use super::temple::said;
use super::*;
use KeyCode::{KeyD, KeyF, KeyR, ShiftLeft};

/// The Psion of [`psion_game`] and the Prayer-mobile of [`prayer_mobile_game`].
const PSION: u32 = 1;
const PRAYER_MOBILE: u32 = 1;
const PRESERVATION: OrderKind = OrderKind::CastSelf {
    spell: OnSelfEffect::Stasis,
};

fn clear_feedback(app: &mut App) {
    app.world_mut().resource_mut::<TargetFeedback>().since = None;
}

/// Updates until a feedback message shows, or `ticks` sim ticks have passed: the message.
fn said_within(app: &mut App, ticks: u32) -> Option<&'static str> {
    let ends = app.world().resource::<SimRes>().tick() + ticks;
    while said(app).is_none() && app.world().resource::<SimRes>().tick() < ends {
        app.update();
    }
    said(app)
}

/// The Psion pressed D: its stasis over, 50 of its energy left, too little for another Preservation, with no cooldown.
fn preservation_unaffordable() -> App {
    let mut app = psion_game();
    tap(&mut app, &[], KeyD);
    updates(&mut app, 2);
    let in_stasis = |app: &App| app.world().resource::<SimRes>().stasis_of(ObjectId(PSION)).is_some();
    assert!(in_stasis(&app), "Preservation went off");
    while in_stasis(&app) {
        updates(&mut app, 4);
    }
    let sim = app.world().resource::<SimRes>();
    let psion = sim.object(ObjectId(PSION)).unwrap();
    let left = sc_sim::ability_cooldown::left(psion, SpellKey::OnSelf(OnSelfEffect::Stasis));
    assert_eq!(left, None, "no cooldown");
    app
}

/// D on a Preservation the Psion can't afford is refused, as its greyed button says; Shift+D queues it, and at its
/// turn, its energy not enough, the step is dropped with the energy's message.
#[test]
fn shift_d_queues_an_unaffordable_preservation_which_drops_with_the_energy_message() {
    let mut app = preservation_unaffordable();
    let cooling = NOT_ENOUGH_ENERGY_TEXT;
    let given = orders(&app).len();
    clear_feedback(&mut app);
    tap(&mut app, &[], KeyD);
    assert_eq!(said(&app), Some(cooling));
    assert_eq!(orders(&app).len(), given, "nothing sent");
    clear_feedback(&mut app);
    tap(&mut app, &[ShiftLeft], KeyD);
    assert_eq!(orders(&app).last(), Some(&super::given(&[PSION], PRESERVATION, true)));
    assert_eq!(said_within(&mut app, 10), Some(cooling), "dropped at its turn");
    assert_eq!(steps(&app, PSION), [], "nothing left");
}

/// A caster greyed for something else than its cooldown or energy (a Psion in stasis) is refused with Shift too.
#[test]
fn shift_f_in_stasis_is_refused() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyD);
    updates(&mut app, 2);
    clear_feedback(&mut app);
    let given = orders(&app).len();
    tap(&mut app, &[ShiftLeft], KeyF);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(said(&app), Some(IN_STASIS_TEXT));
    assert_eq!(orders(&app).len(), given, "nothing sent");
}

/// A queued Preservation going off drops the two Moves behind it, which give the stasis's refusal once
/// (`systems/mechanics/stasis.md > Rules`).
#[test]
fn the_moves_a_queued_preservation_drops_say_in_stasis_once() {
    let mut app = psion_game();
    // On one tick, as a Psion's own queue would hold them: a Preservation alone in it goes off at once.
    let queued = |kind| Command::Order {
        units: vec![ObjectId(PSION)],
        kind,
        queue: true,
    };
    let to = |x, y| OrderKind::Move(Target::Point(Vec2::new(x, y)));
    for kind in [PRESERVATION, to(900.0, 1000.0), to(900.0, 1200.0)] {
        submit(&mut app, PlayerId(1), queued(kind));
    }
    clear_feedback(&mut app);
    let in_stasis = |app: &App| app.world().resource::<SimRes>().stasis_of(ObjectId(PSION)).is_some();
    let (mut shown, mut entered) = (Vec::new(), false);
    for _ in 0..40 {
        app.update();
        entered |= in_stasis(&app);
        let feedback = app.world().resource::<TargetFeedback>();
        if let Some(since) = feedback.since
            && !shown.contains(&(since, feedback.text))
        {
            shown.push((since, feedback.text));
        }
    }
    assert!(entered, "Preservation went off");
    assert_eq!(steps(&app, PSION), [], "the Moves dropped");
    assert_eq!(
        shown.iter().map(|&(_, text)| text).collect::<Vec<_>>(),
        [IN_STASIS_TEXT]
    );
}

/// A Phase Shift queued behind a long Move while the anchor flies, the anchor gone by its turn: dropped with the
/// no-anchor message.
#[test]
fn a_queued_phase_shift_whose_anchor_landed_says_no_anchor() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyF);
    click(&mut app, GROUND, &[]);
    updates(&mut app, 2);
    let flies = app.world().resource::<SimRes>().anchor_of(ObjectId(PSION)).is_some();
    assert!(flies, "the anchor flies");
    let away = OrderKind::Move(Target::Point(Vec2::new(300.0, 1000.0)));
    submit(
        &mut app,
        PlayerId(1),
        Command::Order {
            units: vec![ObjectId(PSION)],
            kind: away,
            queue: false,
        },
    );
    app.update();
    tap(&mut app, &[ShiftLeft], KeyF);
    assert_eq!(
        orders(&app).last(),
        Some(&super::given(&[PSION], OrderKind::PhaseShift, true))
    );
    clear_feedback(&mut app);
    assert_eq!(said_within(&mut app, 2000), Some(NO_ANCHOR_TEXT));
    let sim = app.world().resource::<SimRes>();
    assert!(sim.anchor_of(ObjectId(PSION)).is_none());
}

/// R short of energy is refused; Shift+R queues the Inspire, cast round the Prayer-mobile at its turn.
#[test]
fn shift_r_queues_an_inspire_short_of_energy() {
    let mut app = prayer_mobile_game(0);
    click(&mut app, Vec2::new(1400.0, 900.0), &[]);
    let given = orders(&app).len();
    clear_feedback(&mut app);
    tap(&mut app, &[], KeyR);
    assert_eq!(said(&app), Some(NOT_ENOUGH_ENERGY_TEXT));
    assert_eq!(orders(&app).len(), given, "nothing sent");
    tap(&mut app, &[ShiftLeft], KeyR);
    let last = orders(&app).last().cloned().expect("queued");
    assert!(
        last.units == [PRAYER_MOBILE]
            && last.queue
            && matches!(
                last.kind,
                OrderKind::CastToward {
                    ability: AreaAbility::Inspire,
                    ..
                }
            ),
        "{last:?}"
    );
}

/// Shift+F short of energy awaits Suppress's target, though its button is greyed; a click without Shift is refused
/// with the energy message; a Shift-click queues it, and at its turn, still short, it drops with the energy message.
#[test]
fn a_queued_suppress_short_of_energy_says_so() {
    let mut app = prayer_mobile_game(0);
    click(&mut app, Vec2::new(1400.0, 900.0), &[]);
    tap(&mut app, &[ShiftLeft], KeyF);
    assert_eq!(
        interface(&app),
        InterfaceState::awaiting(PanelCommand::Cast(AreaAbility::Suppress))
    );
    // A click without Shift goes to the gate, which refuses it for the energy, the target still awaited.
    let given = orders(&app).len();
    clear_feedback(&mut app);
    click(&mut app, Vec2::new(2000.0, 900.0), &[]);
    assert_eq!(said(&app), Some(NOT_ENOUGH_ENERGY_TEXT));
    assert_eq!(orders(&app).len(), given, "nothing sent");
    assert_eq!(
        interface(&app),
        InterfaceState::awaiting(PanelCommand::Cast(AreaAbility::Suppress))
    );
    // The step, alone in the queue, is judged at once: the message may come before the click's last frame.
    clear_feedback(&mut app);
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    super::shift_targeting::bare_click(&mut app, Vec2::new(2000.0, 900.0));
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    let last = orders(&app).last().cloned().expect("queued");
    assert!(
        matches!(
            last.kind,
            OrderKind::CastToward {
                ability: AreaAbility::Suppress,
                ..
            }
        ) && last.queue,
        "{last:?}"
    );
    assert_eq!(said_within(&mut app, 60), Some(NOT_ENOUGH_ENERGY_TEXT));
    assert_eq!(steps(&app, PRAYER_MOBILE), []);
}

const SONIC: PanelCommand = PanelCommand::Cast(AreaAbility::SonicGrenade);

/// Player 1's Grenadier (1) at the view point (1400, 900), player 2's far off, and player 1's Vault on tiles (0, 0) to
/// (1, 1), which the grenade needs (`factions/syndicate/structures/vault.md`).
fn grenadier_game() -> App {
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Faction, TilePos};
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(PlayerId(1), Faction::Syndicate)
        .faction(PlayerId(2), Faction::Syndicate)
        .spawn(ObjectKind::Grenadier, Some(PlayerId(1)), point(1400.0, 900.0))
        .spawn(ObjectKind::Grenadier, Some(PlayerId(2)), point(3800.0, 2900.0))
        .spawn(ObjectKind::Vault, Some(PlayerId(1)), SpawnAt::Tile(TilePos::new(0, 0)));
    game_of(builder.build())
}

/// The Grenadier of [`grenadier_game`] selected and sent on a long Move, then R pressed: the Sonic Grenade awaits
/// its spot.
fn moving_grenadier_awaiting_its_spot() -> App {
    let mut app = grenadier_game();
    click(&mut app, Vec2::new(1400.0, 900.0), &[]);
    assert_eq!(selected(&app), [1]);
    right_click(&mut app, Vec2::new(2000.0, 900.0), &[]);
    let moved = orders(&app).last().map(|given| given.kind);
    assert!(matches!(moved, Some(OrderKind::Move { .. })), "{moved:?}");
    tap(&mut app, &[], KeyR);
    assert_eq!(interface(&app), InterfaceState::awaiting(SONIC));
    app
}

/// R, then a Shift+left-click on a spot (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`): the
/// throw (`OrderKind::ThrowGrenade`) is queued behind the Grenadier's Move.
#[test]
fn a_shift_click_queues_the_sonic_grenade_throw_behind_a_move() {
    let mut app = moving_grenadier_awaiting_its_spot();
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    super::shift_targeting::bare_click(&mut app, Vec2::new(2050.0, 1000.0));
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    let last = orders(&app).last().cloned().expect("queued");
    assert!(
        matches!(last.kind, OrderKind::ThrowGrenade { .. }) && last.queue && last.units == [1],
        "{last:?}"
    );
    updates(&mut app, 4);
    let steps = steps(&app, 1);
    assert!(
        matches!(steps[..], [OrderKind::Move { .. }, OrderKind::ThrowGrenade { .. }]),
        "{steps:?}"
    );
}

/// R, then a plain left-click in range: no order queued; the Grenadier throws at once, its Move dropped.
#[test]
fn a_plain_click_throws_the_sonic_grenade_at_once() {
    let mut app = moving_grenadier_awaiting_its_spot();
    let given = orders(&app).len();
    click(&mut app, Vec2::new(1500.0, 1000.0), &[]);
    updates(&mut app, 8);
    assert_eq!(orders(&app).len(), given, "a cast, not a queued order");
    let thrown = |app: &App| {
        let sim = app.world().resource::<SimRes>();
        sim.object(ObjectId(1)).is_some_and(|o| o.grenade_thrown)
    };
    assert!(thrown(&app), "thrown");
    assert_eq!(steps(&app, 1), [], "the Move dropped");
}
