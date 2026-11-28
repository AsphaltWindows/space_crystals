//! (M6-SL) The Laser Battery's two panels as plain data (`factions/syndicate/units/laser_battery.md > Amplify
//! (ability)`: "**Amplify** (hotkey **F**)"; its modes work like the Artillery Rig's, whose panel is
//! "BasicCombatUnitInterfaceState plus **R: Deploy** (mobile) / **R: Undeploy** (deployed)",
//! `factions/gdo/units/artillery_rig.md > Placeholder stats`).

use sc_sim::Ability;

use super::*;

const MOBILE: ObjectKind = ObjectKind::LaserBattery;
const DEPLOYED: ObjectKind = ObjectKind::LaserBatteryDeployed;

/// The mobile Battery's panel is the BasicCombatUnit's (Move, Reverse, Hold, Attack, Patrol, Stop) with R Deploy and F
/// Amplify; the deployed one's has R Undeploy and F Amplify, its Move, Reverse and Patrol greyed by the gate. Amplify
/// is an ability at once, which Shift doesn't queue, to every Battery of the ActiveGroup (it is Groupable), and its
/// slot F leaves the Relay's key free (slice M6-SR).
#[test]
fn both_batteries_have_r_for_the_switch_and_f_for_amplify() {
    use ButtonLook::Common;
    use PanelCommand::{Amplify, Attack, VehicleDeploy};
    let f = slot(1, 3);
    for (kind, into, label) in [(MOBILE, DEPLOYED, "Deploy"), (DEPLOYED, MOBILE, "Undep.")] {
        let selection = Selection::new([(id(1), kind)]);
        let shown_panel = panel(&selection, InterfaceState::DefaultState, &Conditions::default());
        let r = slot(0, 3);
        assert_eq!(
            shown_panel.get(r).map(|s| (s.button, s.look)),
            Some((PanelButton::Command(VehicleDeploy(into)), Common)),
            "{kind:?}"
        );
        assert_eq!(shown_panel.get(r).map(|s| s.label()), Some(label));
        assert_eq!(
            shown_panel.get(f).map(|s| (s.button, s.look)),
            Some((PanelButton::Command(Amplify), Common)),
            "{kind:?}"
        );
        assert_eq!(shown_panel.get(f).map(|s| s.label()), Some("Ampl."));
        assert_eq!(shown_panel.name(f), Some("Amplify".into()));
        assert_eq!(press(&shown_panel, f), SlotPress::UseAbility(Amplify, Ability::Amplify));
        assert_eq!(
            shown_panel.get(slot(1, 0)).map(|s| s.button),
            Some(PanelButton::Command(Attack)),
            "A: Attack"
        );
    }
    assert!(!Amplify.queues() && !Amplify.needs_target() && !Amplify.instance_only());
    let two = Selection::new([(id(1), MOBILE), (id(2), MOBILE)]);
    assert_eq!(two.groups().len(), 1, "Groupable");
    assert_eq!(recipients(&two, Amplify), [id(1), id(2)]);
    assert_eq!(templates::grid(ObjectKind::Guard)[7], None, "no other unit has it");
}
