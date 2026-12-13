//! The Colonists' panels as plain data: the Beacon's and its Warp In menus, the Drone's and which Drone a Deploy goes
//! to, the Cancel of whatever transforms, and why a greyed-out button is. The gathering commands are `gathering`'s.

use std::collections::BTreeSet;

use sc_sim::{ConstructionCommand, Reject};

use super::*;
use crate::command_ui::feedback::unavailable_text;
use crate::command_ui::resolution::UnitCapabilities;
use crate::editor::orientation::Turn;
use crate::selection::GroupType;

const BEACON: ObjectKind = ObjectKind::Beacon;
const DRONE: ObjectKind = ObjectKind::Drone;
const ROBO_PORTAL: ObjectKind = ObjectKind::RoboPortal;
const X: CommandSlot = CommandSlot::CANCEL_PRODUCTION;

/// `factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`: DefaultState opens Warp In (Basic) in Q and
/// Warp In (Advanced) in W, a second build menu beside Basic's; Basic has the three buildings in the game in
/// Q, W and E and the three refineries unavailable in A, S and D; Advanced the six tech buildings and the two defences live; each menu has
/// Back in Z. A building enters its placement on the Beacon, which goes back to its menu; an unavailable one does
/// nothing and says it isn't in the game yet.
#[test]
fn the_beacon_opens_two_warp_in_menus() {
    use ButtonLook::{Back, Common, Disabled, Unavailable};
    use PanelCommand::{BuildMenu as Menu, Planned as P, WarpIn};
    let beacon = Selection::new([(id(1), BEACON)]);
    let conditions = Conditions::default();
    let c = PanelButton::Command;
    let default = panel(&beacon, InterfaceState::DefaultState, &conditions);
    assert_eq!(
        shown(&default),
        [
            (slot(0, 0), c(Menu(BuildMenu::Basic)), Common),
            (slot(0, 1), c(Menu(BuildMenu::Advanced)), Common),
        ]
    );
    assert_eq!(press(&default, slot(0, 1)), SlotPress::OpenMenu(BuildMenu::Advanced));

    let basic = InterfaceState::BuildMenu(BuildMenu::Basic);
    let menu = panel(&beacon, basic, &conditions);
    assert_eq!(
        shown(&menu),
        [
            (slot(0, 0), c(WarpIn(ObjectKind::EgressNode)), Common),
            (slot(0, 1), c(WarpIn(ROBO_PORTAL)), Common),
            (slot(0, 2), c(WarpIn(ObjectKind::BioPortal)), Common),
            (slot(1, 0), c(P(Planned::AlloyFurnace)), Unavailable),
            (slot(1, 1), c(P(Planned::EssenceRefinery)), Unavailable),
            (slot(1, 2), c(P(Planned::FluxReactor)), Unavailable),
            (CommandSlot::BACK, PanelButton::Back, Back),
        ]
    );
    assert_eq!(press(&menu, slot(0, 1)), SlotPress::AwaitWarpIn(ROBO_PORTAL));
    assert_eq!(press(&menu, slot(1, 0)), SlotPress::Nothing);
    assert_eq!(menu.get(slot(1, 0)).and_then(|s| s.why), Some(WhyUnavailable::NotYet));
    assert_eq!(menu.get(slot(0, 1)).and_then(|s| s.why), None);
    assert_eq!(basic.back(&beacon), InterfaceState::DefaultState);
    assert!(still_valid(basic, &beacon, true, &conditions));

    let placing = InterfaceState::AwaitingPlacement(Placing::warp_in(id(1), ROBO_PORTAL));
    assert_eq!(placing.back(&beacon), basic, "back to its menu");
    let placed = panel(&beacon, placing, &conditions);
    assert_eq!(placed.get(slot(0, 1)).map(|s| s.look), Some(ButtonLook::Pending));
    assert_eq!(
        placed.get(slot(0, 0)).and_then(|s| s.why),
        Some(WhyUnavailable::Waiting)
    );
    assert!(still_valid(placing, &beacon, true, &conditions));

    let advanced = panel(&beacon, InterfaceState::BuildMenu(BuildMenu::Advanced), &conditions);
    let looks: Vec<ButtonLook> = shown(&advanced).into_iter().map(|(_, _, look)| look).collect();
    assert_eq!(
        looks,
        [Common, Common, Common, Common, Common, Common, Common, Common, Back]
    );
    for (s, kind) in [
        (slot(0, 0), ObjectKind::ExophysicsEngine),
        (slot(0, 1), ObjectKind::Skysling),
        (slot(0, 2), ObjectKind::FusionCore),
        (slot(0, 3), ObjectKind::PlasmaTurret),
        (slot(1, 0), ObjectKind::RelayArray),
        (slot(1, 1), ObjectKind::NavigationSpire),
        (slot(1, 2), ObjectKind::PsionicAmplifier),
        (slot(1, 3), ObjectKind::StructuralAnalyzer),
    ] {
        assert_eq!(press(&advanced, s), SlotPress::AwaitWarpIn(kind), "{kind:?}");
    }
    let no_core = Conditions::default().refusing(
        WarpIn(ObjectKind::PlasmaTurret),
        Reject::Requires(ObjectKind::FusionCore),
    );
    let no_core = panel(&beacon, InterfaceState::BuildMenu(BuildMenu::Advanced), &no_core);
    assert_eq!(
        no_core.get(slot(0, 3)).map(|s| s.look),
        Some(Disabled),
        "the Plasma Turret without a Fusion Core"
    );
    assert_eq!(
        no_core.get(slot(0, 3)).and_then(|s| s.why),
        Some(WhyUnavailable::Refused(Reject::Requires(ObjectKind::FusionCore)))
    );
    let no_engine = Conditions::default().refusing(
        WarpIn(ObjectKind::Skysling),
        Reject::Requires(ObjectKind::ExophysicsEngine),
    );
    let greyed = panel(&beacon, InterfaceState::BuildMenu(BuildMenu::Advanced), &no_engine);
    assert_eq!(
        greyed.get(slot(0, 1)).map(|s| s.look),
        Some(Disabled),
        "the Skysling without an Engine"
    );
    assert_eq!(
        greyed.get(slot(0, 1)).and_then(|s| s.why),
        Some(WhyUnavailable::Refused(Reject::Requires(ObjectKind::ExophysicsEngine)))
    );
    assert_eq!(menu_of(BEACON, ROBO_PORTAL), Some(BuildMenu::Basic));
    assert_eq!(menu_of(BEACON, ObjectKind::Generator), None);
}

/// `factions/colonists/economy.md > Warp In > Constructs List`: a Warp In the bank can't pay for is disabled, and says
/// so; where the building would stand is the ghost's to show, not the button's.
#[test]
fn a_warp_in_the_bank_cannot_pay_for_says_why() {
    let beacon = Selection::new([(id(1), BEACON)]);
    let robo = PanelCommand::WarpIn(ROBO_PORTAL);
    let poor = Conditions::default().refusing(robo, Reject::InsufficientCrystals);
    let menu = panel(&beacon, InterfaceState::BuildMenu(BuildMenu::Basic), &poor);
    let w = menu.get(slot(0, 1)).unwrap();
    assert_eq!(w.look, ButtonLook::Disabled);
    assert_eq!(w.why, Some(WhyUnavailable::Refused(Reject::InsufficientCrystals)));
    assert_eq!(press(&menu, slot(0, 1)), SlotPress::Nothing);
    // A Train alike, the reason the one the gate gives.
    let portal = Selection::new([(id(2), ROBO_PORTAL)]);
    let train = PanelCommand::Train(DRONE);
    let full = Conditions::default().refusing(train, Reject::QueueFull);
    let production = panel(&portal, InterfaceState::DefaultState, &full);
    assert_eq!(
        production.get(slot(0, 0)).and_then(|s| s.why),
        Some(WhyUnavailable::Refused(Reject::QueueFull))
    );
}

/// `factions/colonists/units/drone.md > Drone ObjectInterfaceState`: Q Move, W Deploy, S Set Drop-off (`gathering`), X
/// Stop, and no A, the Drones alone (no selected unit can attack). W enters AwaitingPlacement for a Beacon (a
/// StateOnlyTransition), the Deploy marked and Back in Z, which returns to DefaultState; the placement holds while the
/// ActiveGroup is Drones. The Beacon doesn't turn.
#[test]
fn the_drone_deploys_with_w() {
    use ButtonLook::Common;
    use PanelCommand::{Deploy, Move, SetDropOff, Stop};
    let drones = Selection::new([(id(1), DRONE), (id(2), DRONE)]);
    let conditions = Conditions::default();
    let default = panel(&drones, InterfaceState::DefaultState, &conditions);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&default),
        [
            (slot(0, 0), c(Move), Common),
            (slot(0, 1), c(Deploy), Common),
            (slot(1, 1), c(SetDropOff), Common),
            (X, c(Stop), Common)
        ]
    );
    assert_eq!(press(&default, slot(0, 1)), SlotPress::AwaitDeploy);
    assert_eq!(press(&default, slot(1, 0)), SlotPress::Nothing, "no A");
    assert_eq!(press(&default, X), SlotPress::Issue(Stop, OrderKind::Stop));

    let placing = InterfaceState::AwaitingPlacement(Placing::deploy());
    let placed = panel(&drones, placing, &conditions);
    assert_eq!(placed.get(slot(0, 1)).map(|s| s.look), Some(ButtonLook::Pending));
    assert_eq!(placed.get(CommandSlot::BACK).map(|s| s.look), Some(ButtonLook::Back));
    assert_eq!(placing.back(&drones), InterfaceState::DefaultState);
    assert!(still_valid(placing, &drones, true, &conditions));
    let beacon = Selection::new([(id(3), BEACON)]);
    assert!(!still_valid(placing, &beacon, true, &conditions), "no Drones");
    assert_eq!(Placing::deploy().turned(Turn::Clockwise), Placing::deploy());
    assert_eq!(Placing::deploy().command(), Deploy);
    assert_eq!(Placing::deploy().size(), Some((2, 2)));
}

/// A Deploy goes to one Drone of the ActiveGroup, the first in selection order: a plain click's to the first one,
/// whatever it has; a Shift-click's to the first Drone without a Deploy in its queue yet, none once they all have
/// one. Never to a Drone outside the ActiveGroup.
#[test]
fn a_deploy_goes_to_one_drone_in_portrait_order() {
    let mut selection = Selection::new([(id(7), DRONE), (id(3), DRONE), (id(5), DRONE), (id(9), BEACON)]);
    assert_eq!(selection.active().map(|k| k.kind), Some(DRONE));
    let deploying = |ids: &[u32]| -> BTreeSet<ObjectId> { ids.iter().map(|&n| id(n)).collect() };
    assert_eq!(deploy_recipient(&selection, false, &deploying(&[])), Some(id(3)));
    assert_eq!(deploy_recipient(&selection, false, &deploying(&[3, 5])), Some(id(3)));
    assert_eq!(deploy_recipient(&selection, true, &deploying(&[])), Some(id(3)));
    assert_eq!(deploy_recipient(&selection, true, &deploying(&[3])), Some(id(5)));
    assert_eq!(deploy_recipient(&selection, true, &deploying(&[3, 5])), Some(id(7)));
    assert_eq!(deploy_recipient(&selection, true, &deploying(&[3, 5, 7])), None);
    selection.cycle(true);
    assert_eq!(selection.active().map(|k| k.kind), Some(BEACON));
    assert_eq!(
        deploy_recipient(&selection, false, &deploying(&[])),
        None,
        "the Beacon's group"
    );
}

/// An unfinished building shows only the Cancel command, X, issued at once: so does the panel of the group of a type's
/// unfinished buildings. Their menus, placements and targets don't apply, and a
/// right-click resolves nothing for them. But a portal under Warp In, which will produce units, adds C: Set Rally Point
/// next to Cancel: C awaits its target, which still holds while it warps in, and its right-click sets its rally point.
/// The Beacon deploying and the Egress Node, which produce nothing, show Cancel alone.
#[test]
fn whatever_transforms_shows_cancel_and_a_portal_its_rally_point() {
    let transforming = Conditions::default();
    let set_rally = PanelCommand::SetRallyPoint;
    for kind in [BEACON, ROBO_PORTAL, ObjectKind::BioPortal, ObjectKind::EgressNode] {
        let portal = matches!(kind, ROBO_PORTAL | ObjectKind::BioPortal);
        let selection = Selection::new([(id(1), GroupType::unfinished(kind))]);
        let shown_panel = panel(&selection, InterfaceState::DefaultState, &transforming);
        let cancel = PanelButton::Command(PanelCommand::CancelTransform);
        let mut expected = vec![(X, cancel, ButtonLook::Common)];
        if portal {
            expected.push((
                CommandSlot::RALLY_POINT,
                PanelButton::Command(set_rally),
                ButtonLook::Common,
            ));
        }
        assert_eq!(shown(&shown_panel), expected, "{kind:?}");
        assert_eq!(shown_panel.get(X).unwrap().label(), "Cancel");
        assert_eq!(
            press(&shown_panel, X),
            SlotPress::Construct(PanelCommand::CancelTransform, ConstructionCommand::CancelTransform)
        );
        let c = press(&shown_panel, CommandSlot::RALLY_POINT);
        assert_eq!(
            c,
            if portal {
                SlotPress::AwaitTarget(set_rally)
            } else {
                SlotPress::Nothing
            },
            "{kind:?}"
        );
    }
    let beacon = Selection::new([(id(1), BEACON)]);
    let deploying = Selection::new([(id(1), GroupType::unfinished(BEACON))]);
    let menu = InterfaceState::BuildMenu(BuildMenu::Basic);
    assert!(still_valid(menu, &beacon, true, &transforming));
    assert!(!still_valid(menu, &deploying, true, &transforming));
    let placing = InterfaceState::AwaitingPlacement(Placing::warp_in(id(1), ROBO_PORTAL));
    assert!(still_valid(placing, &beacon, true, &transforming));
    assert!(!still_valid(placing, &deploying, true, &transforming));
    let portal = Selection::new([(id(2), ROBO_PORTAL)]);
    let warping = Selection::new([(id(2), GroupType::unfinished(ROBO_PORTAL))]);
    let rally = InterfaceState::awaiting(set_rally);
    assert!(still_valid(rally, &portal, true, &transforming));
    assert!(
        still_valid(rally, &warping, true, &transforming),
        "a rally point while it warps in"
    );
    assert!(
        !still_valid(rally, &deploying, true, &transforming),
        "a Beacon has none"
    );

    let modes = Modes::default().with_transforming([id(1), id(2)]);
    let warping_in = UnitCapabilities::of(id(2), ROBO_PORTAL, &modes).template;
    assert_eq!(
        warping_in,
        Some(InterfaceTemplate::Production),
        "its right-click rallies"
    );
    let working = UnitCapabilities::of(id(3), ROBO_PORTAL, &modes).template;
    assert_eq!(working, Some(InterfaceTemplate::Production));
    assert_eq!(
        UnitCapabilities::of(id(1), ObjectKind::EgressNode, &modes).template,
        None
    );
}

/// 2 finished Bio Portals and 1 warping in are two groups, each with its panel. The finished group's commands go to the
/// finished portals only, group commands (the unfinished one doesn't offer them), beside the units not in the game yet;
/// Tab to the other group shows X Cancel, which goes to the portal warping in. C, which every portal offers now, is a
/// common command in either group: it goes to all three.
#[test]
fn finished_and_unfinished_portals_have_their_own_panels() {
    use PanelCommand::{CancelProduction, CancelTransform, SetRallyPoint, Train};
    let bio = ObjectKind::BioPortal;
    let sabre = ObjectKind::SabreLegionnaire;
    let mut portals = Selection::new([
        (id(1), bio.into()),
        (id(2), bio.into()),
        (id(3), GroupType::unfinished(bio)),
    ]);
    let conditions = Conditions::default();
    let finished = panel(&portals, InterfaceState::DefaultState, &conditions);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&finished),
        [
            (slot(0, 0), c(Train(sabre)), ButtonLook::Group),
            (slot(0, 1), c(Train(ObjectKind::SlingerMissile)), ButtonLook::Group),
            (slot(0, 2), c(Train(ObjectKind::Psion)), ButtonLook::Group),
            (X, c(CancelProduction), ButtonLook::Group),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), ButtonLook::Common),
            (
                slot(2, 3),
                c(PanelCommand::Upgrade(ObjectKind::HeavyPortal)),
                ButtonLook::Group
            ),
        ]
    );
    for command in [Train(sabre), CancelProduction] {
        assert_eq!(recipients(&portals, command), [id(1), id(2)], "{command:?}");
    }
    assert!(portals.cycle(true));
    let unfinished = panel(&portals, InterfaceState::DefaultState, &conditions);
    assert_eq!(
        shown(&unfinished),
        [
            (X, c(CancelTransform), ButtonLook::Group),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), ButtonLook::Common),
        ]
    );
    assert_eq!(recipients(&portals, CancelTransform), [id(3)]);
    assert_eq!(recipients(&portals, SetRallyPoint), [id(1), id(2), id(3)]);
    assert_eq!(press(&unfinished, slot(0, 0)), SlotPress::Nothing);
}

/// Every command a Colonists type may show, in any state (`commands`), which the panel's conditions ask the gate about:
/// the Beacon's menus and its three Warp Ins; a portal's production; the Drone's four, no Cancel (it never transforms
/// itself, its Beacon does); the Egress Node's F. An unfinished Beacon, portal or node, in a group of its own, shows
/// its Cancel (an unfinished type has both Cancels, the panel shows the one it is: a site's), and a portal its C
/// besides. They go to the ActiveGroup only (`PanelCommand::instance_only`), but the Drone's.
#[test]
fn the_colonists_commands() {
    use PanelCommand::{
        BuildMenu as Menu, CancelTransform, Deploy, Move, SelectReturningDrones, SetDropOff, Stop, WarpIn,
    };
    let sorted = |mut commands: Vec<PanelCommand>| {
        commands.sort_unstable();
        commands
    };
    let beacon = vec![
        Menu(BuildMenu::Basic),
        Menu(BuildMenu::Advanced),
        WarpIn(ObjectKind::EgressNode),
        WarpIn(ROBO_PORTAL),
        WarpIn(ObjectKind::BioPortal),
        WarpIn(ObjectKind::ExophysicsEngine),
        WarpIn(ObjectKind::FusionCore),
        WarpIn(ObjectKind::RelayArray),
        WarpIn(ObjectKind::NavigationSpire),
        WarpIn(ObjectKind::PsionicAmplifier),
        WarpIn(ObjectKind::StructuralAnalyzer),
        WarpIn(ObjectKind::Skysling),
        WarpIn(ObjectKind::PlasmaTurret),
    ];
    assert_eq!(commands(BEACON), sorted(beacon));
    assert!(commands(ROBO_PORTAL).contains(&PanelCommand::Train(DRONE)));
    assert!(!commands(ROBO_PORTAL).contains(&CancelTransform));
    for kind in [BEACON, ROBO_PORTAL, ObjectKind::EgressNode] {
        let cancels = [PanelCommand::CancelConstruction, CancelTransform];
        // And a portal's C.
        let rally = (kind == ROBO_PORTAL).then_some(PanelCommand::SetRallyPoint);
        assert_eq!(
            commands(GroupType::unfinished(kind)),
            sorted(rally.into_iter().chain(cancels).collect()),
            "{kind:?}: either Cancel, a site's too"
        );
        assert!(offers(GroupType::unfinished(kind), CancelTransform) && !offers(kind, CancelTransform));
    }
    assert!(!offers(GroupType::unfinished(ROBO_PORTAL), PanelCommand::Train(DRONE)));
    assert_eq!(commands(DRONE), sorted(vec![Move, Deploy, Stop, SetDropOff]));
    assert_eq!(commands(ObjectKind::EgressNode), [SelectReturningDrones]);
    // The Lancer's panel is the basic combat unit's without D: its beam needs a unit to hit.
    let lancer = commands(ObjectKind::Lancer);
    assert!(lancer.contains(&PanelCommand::Attack) && !lancer.contains(&PanelCommand::AttackGround));
    assert!(lancer.contains(&Move) && lancer.contains(&Stop));
    // The Talon's is the Lancer's: it flies and shoots up as well as down.
    let talon = commands(ObjectKind::Talon);
    assert!(talon.contains(&PanelCommand::Attack) && talon.contains(&Move) && talon.contains(&Stop));
    // The Star Portal trains the Talon, and has no upgrade of its own; the Heavy Portal's is live.
    let star = commands(ObjectKind::StarPortal);
    assert!(star.contains(&PanelCommand::Train(ObjectKind::Talon)) && star.contains(&PanelCommand::SetRallyPoint));
    assert!(star.contains(&PanelCommand::CancelProduction));
    assert!(!star.iter().any(|c| matches!(c, PanelCommand::Upgrade(_))));
    assert!(commands(ObjectKind::HeavyPortal).contains(&PanelCommand::Upgrade(ObjectKind::StarPortal)));
    for command in [WarpIn(ROBO_PORTAL), Deploy, CancelTransform, SelectReturningDrones] {
        assert!(command.instance_only(), "{command:?}");
    }
    assert!(
        !SetDropOff.instance_only(),
        "every selected Drone's (question Q0040 point 9)"
    );
    assert!(Deploy.queues() && !WarpIn(ROBO_PORTAL).queues());
    assert!(!PanelCommand::Planned(Planned::AlloyFurnace).has_sim_command());
    assert_eq!(Planned::AlloyFurnace.name(), "Alloy Furnace");
    assert_eq!(
        [
            WarpIn(ObjectKind::EgressNode),
            WarpIn(ROBO_PORTAL),
            WarpIn(ObjectKind::BioPortal)
        ]
        .map(PanelCommand::label),
        ["EN", "RP", "BP"]
    );
}

/// The Star Portal's panel: Q trains the Talon, W the Carrier, X cancels production, C sets the rally point; the Heavy Portal's V
/// upgrades it.
#[test]
fn the_star_portal_trains_a_talon() {
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    let star = Selection::new([(id(1), GroupType::from(ObjectKind::StarPortal))]);
    let conditions = Conditions::default();
    let panel_of = panel(&star, InterfaceState::DefaultState, &conditions);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&panel_of),
        [
            (slot(0, 0), c(Train(ObjectKind::Talon)), ButtonLook::Common),
            (slot(0, 1), c(Train(ObjectKind::Carrier)), ButtonLook::Common),
            (X, c(CancelProduction), ButtonLook::Common),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), ButtonLook::Common),
        ]
    );
    let heavy = Selection::new([(id(1), GroupType::from(ObjectKind::HeavyPortal))]);
    let panel_of = panel(&heavy, InterfaceState::DefaultState, &conditions);
    assert!(
        shown(&panel_of)
            .iter()
            .any(|(_, b, _)| *b == c(PanelCommand::Upgrade(ObjectKind::StarPortal)))
    );
}

/// `factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`: the Heavy Portal's R trains the Demolisher,
/// greyed as the gate refuses it (`Reject::Requires`), saying `Requires a Structural Analyzer`, until its owner has one.
#[test]
fn the_heavy_portals_r_trains_the_demolisher_once_a_structural_analyzer_stands() {
    use PanelCommand::Train;
    const DEMOLISHER: ObjectKind = ObjectKind::Demolisher;
    let heavy = Selection::new([(id(1), GroupType::from(ObjectKind::HeavyPortal))]);
    let r = slot(0, 3);
    let without = Conditions::default().refusing(Train(DEMOLISHER), Reject::Requires(ObjectKind::StructuralAnalyzer));
    let menu = panel(&heavy, InterfaceState::DefaultState, &without);
    let shown = menu.get(r).expect("R is shown");
    assert_eq!(
        (shown.button, shown.look),
        (PanelButton::Command(Train(DEMOLISHER)), ButtonLook::Disabled)
    );
    assert_eq!(shown.why.map(unavailable_text), Some("Requires a Structural Analyzer"));
    assert_eq!(press(&menu, r), SlotPress::Nothing);
    let with = panel(&heavy, InterfaceState::DefaultState, &Conditions::default());
    let shown = with.get(r).expect("R is shown");
    assert_eq!(
        (shown.button, shown.look),
        (PanelButton::Command(Train(DEMOLISHER)), ButtonLook::Common)
    );
}

/// The Demolisher's panel is the basic combat unit's without Attack Ground: its beam needs a unit to hit.
#[test]
fn the_demolisher_has_the_basic_combat_panel_without_attack_ground() {
    let demolisher = commands(ObjectKind::Demolisher);
    assert!(demolisher.contains(&PanelCommand::Attack) && !demolisher.contains(&PanelCommand::AttackGround));
    assert!(demolisher.contains(&PanelCommand::Move) && demolisher.contains(&PanelCommand::Stop));
}

/// `factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`: the Bio Portal's E trains the Psion,
/// greyed as the gate refuses it, saying `Requires a Psionic Amplifier`, until its owner has one.
#[test]
fn the_bio_portals_e_trains_the_psion_once_a_psionic_amplifier_stands() {
    use PanelCommand::Train;
    const PSION: ObjectKind = ObjectKind::Psion;
    let bio = Selection::new([(id(1), GroupType::from(ObjectKind::BioPortal))]);
    let e = slot(0, 2);
    let without = Conditions::default().refusing(Train(PSION), Reject::Requires(ObjectKind::PsionicAmplifier));
    let menu = panel(&bio, InterfaceState::DefaultState, &without);
    let shown = menu.get(e).expect("E is shown");
    assert_eq!(
        (shown.button, shown.look),
        (PanelButton::Command(Train(PSION)), ButtonLook::Disabled)
    );
    assert_eq!(shown.why.map(unavailable_text), Some("Requires a Psionic Amplifier"));
    assert_eq!(press(&menu, e), SlotPress::Nothing);
    let with = panel(&bio, InterfaceState::DefaultState, &Conditions::default());
    let shown = with.get(e).expect("E is shown");
    assert_eq!(
        (shown.button, shown.look),
        (PanelButton::Command(Train(PSION)), ButtonLook::Common)
    );
}

/// The Psion's panel is the basic combat unit's without Attack Ground: a melee attack needs a unit to hit.
#[test]
fn the_psion_has_the_basic_combat_panel_without_attack_ground() {
    let psion = commands(ObjectKind::Psion);
    assert!(psion.contains(&PanelCommand::Attack) && !psion.contains(&PanelCommand::AttackGround));
    assert!(psion.contains(&PanelCommand::Move) && psion.contains(&PanelCommand::Stop));
}

/// The Warden's panel is the basic combat unit's with D, Attack Ground (its torpedoes); its Reverse is not offered (a hover vehicle
/// can't back up).
#[test]
fn the_warden_has_the_basic_combat_panel_with_attack_ground_and_no_reverse() {
    let warden = commands(ObjectKind::Warden);
    assert!(warden.contains(&PanelCommand::Attack) && warden.contains(&PanelCommand::AttackGround));
    assert!(warden.contains(&PanelCommand::Move) && warden.contains(&PanelCommand::Stop));
}
