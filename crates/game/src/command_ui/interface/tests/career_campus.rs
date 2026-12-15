//! The Career Campus's panel (`factions/gdo/structures/career_campus.md > Panel`): its three one-off research keys as
//! plain data, each gone once its technology is researched.

use sc_sim::Tech;

use super::*;

const CAMPUS: ObjectKind = ObjectKind::CareerCampus;
const ST: Tech = Tech::ShieldTraining;
const ME: Tech = Tech::MechanicalExpertise;
const IC: Tech = Tech::ImprovedCommunications;

/// The Career Campus's DefaultState with no research done: Q Shield Training, W Mechanical Expertise and E Improved
/// Communications, labelled with their initials and named after the technology, each issued at once as its Research; X
/// Cancel Upgrade, the last research. Nothing else: no rally point. It offers its three and no other technology.
#[test]
fn the_career_campus_keys_research_its_three_one_offs() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, Research};
    let campus = Selection::new([(id(1), CAMPUS)]);
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    let shown = panel(&campus, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    assert_eq!(InterfaceTemplate::of(CAMPUS), Some(InterfaceTemplate::Structure));
    assert_eq!(
        CommandSlot::all()
            .filter_map(|at| Some((at, shown.get(at).map(|s| (s.button, s.look))?)))
            .collect::<Vec<_>>(),
        [
            (slot(0, 0), (command(Research(ST)), Common)),
            (slot(0, 1), (command(Research(ME)), Common)),
            (slot(0, 2), (command(Research(IC)), Common)),
            (CommandSlot::CANCEL_PRODUCTION, (command(CancelProduction), Disabled)),
        ]
    );
    let labels: Vec<&str> = shown.slots().filter_map(|(_, s)| Some(s?.label())).collect();
    assert_eq!(labels, ["ST", "ME", "IC", "Cancel"]);
    let names: Vec<String> = shown.slots().filter_map(|(slot, _)| shown.name(slot)).collect();
    assert_eq!(
        names,
        [
            "Research Shield Training",
            "Research Mechanical Expertise",
            "Research Improved Communications",
            "Cancel Upgrade",
        ]
    );
    assert_eq!(
        press(&shown, slot(0, 1)),
        SlotPress::Produce(Research(ME), ProductionCommand::Research(ME))
    );
    for tech in [ST, ME, IC] {
        assert!(offers(CAMPUS, Research(tech)), "{tech:?}");
    }
    for tech in [Tech::MissileWeaponsL1, Tech::EnhancedConstitutionL1] {
        assert!(!offers(CAMPUS, Research(tech)), "{tech:?}");
    }
}

/// A one-off's key is gone while it is queued or in progress and once it is researched (`core/tech_and_research.md >
/// Research > Research buttons`); the others stay.
#[test]
fn a_one_offs_key_is_gone_once_it_is_queued_or_researched() {
    use ButtonLook::Common;
    use PanelCommand::Research;
    let campus = Selection::new([(id(1), CAMPUS)]);
    let keys = |conditions: &Conditions| {
        let shown = panel(&campus, InterfaceState::DefaultState, conditions);
        [slot(0, 0), slot(0, 1), slot(0, 2)].map(|at| shown.get(at).map(|s| (s.button, s.look)))
    };
    let command = PanelButton::Command;
    let st = Some((command(Research(ST)), Common));
    let ic = Some((command(Research(IC)), Common));
    let under_way = Conditions::default().refusing(Research(ME), Reject::ResearchUnderWay(ME));
    assert_eq!(keys(&under_way), [st, None, ic]);
    let done = Conditions::default().refusing(Research(ME), Reject::Researched(ME));
    assert_eq!(keys(&done), [st, None, ic]);
    // The same at another Campus of the player's, and back once the research is cancelled.
    let other = Selection::new([(id(2), CAMPUS)]);
    let other_keys = |conditions: &Conditions| {
        let shown = panel(&other, InterfaceState::DefaultState, conditions);
        [slot(0, 0), slot(0, 1), slot(0, 2)].map(|at| shown.get(at).map(|s| (s.button, s.look)))
    };
    assert_eq!(other_keys(&under_way), [st, None, ic]);
    let me = Some((command(Research(ME)), Common));
    assert_eq!(other_keys(&Conditions::default()), [st, me, ic]);
}
