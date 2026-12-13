//! The Shield Battery's panel as plain data (`factions/colonists/units/shield_battery.md > Placeholder stats`): the
//! movement commands, R and F awaiting a unit target, which Shift queues, and D empty (its Regeneration Field is
//! passive).

use sc_sim::defs::OnUnitEffect;

use super::*;
use crate::command_ui::feedback::{TARGET_BEING_TRANSPORTED_TEXT, TARGET_IN_STASIS_TEXT, unavailable_text};

const SB: ObjectKind = ObjectKind::ShieldBattery;
const R: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Overcharge);
const F: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Stasis);

fn panel_with(conditions: &Conditions) -> Panel {
    panel(&Selection::new([(id(1), SB)]), InterfaceState::DefaultState, conditions)
}

/// The movement commands and no attack command; R and F, the two casts, await a unit target (the click's cast is in
/// `resolution`'s tests); D is empty.
#[test]
fn the_shield_batterys_panel_has_movement_and_two_unit_casts() {
    use PanelCommand::{HoldPosition, Move, Patrol, Reverse, Stop};
    let shown_panel = panel_with(&Conditions::with_modes(Modes::default()));
    let commands: Vec<_> = (shown(&shown_panel).into_iter())
        .map(|(at, button, _)| (at, button))
        .collect();
    let c = PanelButton::Command;
    let (r, f) = (slot(0, 3), slot(1, 3));
    assert_eq!(
        commands,
        [
            (slot(0, 0), c(Move)),
            (slot(0, 1), c(Reverse)),
            (slot(0, 2), c(HoldPosition)),
            (r, c(R)),
            (slot(1, 1), c(Patrol)),
            (f, c(F)),
            (slot(2, 1), c(Stop)),
        ]
    );
    assert!(shown_panel.get(slot(1, 2)).is_none(), "D is empty");
    assert_eq!(press(&shown_panel, r), SlotPress::AwaitTarget(R));
    assert_eq!(press(&shown_panel, f), SlotPress::AwaitTarget(F));
    // A Shift-click queues them (`systems/mechanics/energy_and_effects.md > Queueing`).
    assert!(R.queues() && F.queues());
}

/// A Stasis Shield refused for its target says so: the unit is in stasis, or is being transported.
#[test]
fn the_stasis_shields_refusals_have_their_texts() {
    use sc_sim::Reject;
    let refused = |reject| {
        let conditions = Conditions::with_modes(Modes::default()).refusing(F, reject);
        let shown = panel_with(&conditions);
        shown.get(slot(1, 3)).and_then(|s| s.why).map(unavailable_text)
    };
    assert_eq!(refused(Reject::TargetInStasis), Some(TARGET_IN_STASIS_TEXT));
    assert_eq!(
        refused(Reject::TargetBeingTransported),
        Some(TARGET_BEING_TRANSPORTED_TEXT)
    );
}
