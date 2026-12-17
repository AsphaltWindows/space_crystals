//! The Syndicate's panels as plain data: the Tunnel's letters, its EjectMenu with its counts and its greyed tiles, the
//! Hideout's letters, its Guard and its Grenadier behind their prerequisites, each greyed with why, the Vehicle
//! Assembly's letters, the Aerospace Assembly's and the Forge's none, and the Grenadier's combat grid with its Attack
//! Ground. The ExpandMenu's are `super::expansions`'.

use std::collections::BTreeSet;

use sc_sim::TunnelCommand;
use sc_sim::construction::site::BuildPrice;
use sc_sim::defs::EJECT_MENU_ORDER;

use super::*;
use crate::command_ui::feedback::unavailable_text;

const TUNNEL: ObjectKind = ObjectKind::Tunnel;
const HIDEOUT: ObjectKind = ObjectKind::Hideout;
const AGENT: ObjectKind = ObjectKind::Agent;
const GRENADIER: ObjectKind = ObjectKind::Grenadier;
const VEHICLE_ASSEMBLY: ObjectKind = ObjectKind::VehicleAssembly;
const BIKE: ObjectKind = ObjectKind::AssaultBike;
const SHADEBRINGER: ObjectKind = ObjectKind::Shadebringer;
const AEROSPACE_ASSEMBLY: ObjectKind = ObjectKind::AerospaceAssembly;
const PHANTOM: ObjectKind = ObjectKind::Phantom;

/// What the panel's `slot` says when pressed greyed out, if it is.
fn why_text(panel: &Panel, slot: CommandSlot) -> Option<&'static str> {
    panel.get(slot)?.why.map(unavailable_text)
}

/// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`. Q sends the Upgrade and names its price; W opens
/// the ExpandMenu and E the EjectMenu; C awaits the rally point's target ([`the_tunnels_c_awaits_its_rally_point`]); X
/// cancels the Tunnel's operation, greyed while it performs none (`Reject::NoOperation`), and sends the Cancel once it
/// does (`factions/syndicate/tunnel_menus.md > Expansions under construction`), an upgrade's too. A greyed-out button
/// does nothing and says why.
#[test]
fn the_tunnel_has_q_upgrade_w_expand_e_eject_c_rally_and_x_cancel() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelOperation, EjectMenu, ExpandMenu, SetRallyPoint, UpgradeTunnel};
    let tunnel = Selection::new([(id(1), TUNNEL)]);
    let conditions = (Conditions::default().refusing(CancelOperation, Reject::NoOperation(id(1))))
        .pricing(UpgradeTunnel, BuildPrice::supplies(2));
    let shown_panel = panel(&tunnel, InterfaceState::DefaultState, &conditions);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(UpgradeTunnel), Common),
            (slot(0, 1), c(ExpandMenu), Common),
            (slot(0, 2), c(EjectMenu), Common),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelOperation), Disabled),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common),
        ]
    );
    let labels: Vec<&str> = shown_panel.slots().filter_map(|(_, s)| s.map(|s| s.label())).collect();
    assert_eq!(labels, ["Upgr.", "Expand", "Eject", "Cancel", "Rally"]);
    let names: Vec<String> = shown_panel
        .slots()
        .filter_map(|(slot, _)| shown_panel.name(slot))
        .collect();
    assert_eq!(
        names,
        [
            "Upgrade Tunnel",
            "Expand Tunnel",
            "Eject",
            "Cancel Operation",
            "Set Rally Point"
        ]
    );
    assert_eq!(
        shown_panel.get(slot(0, 0)).and_then(|s| s.price),
        Some(BuildPrice::supplies(2))
    );
    assert_eq!(why_text(&shown_panel, slot(0, 0)), None);
    assert_eq!(why_text(&shown_panel, slot(0, 1)), None);
    assert_eq!(why_text(&shown_panel, slot(0, 2)), None);
    assert_eq!(
        why_text(&shown_panel, CommandSlot::CANCEL_PRODUCTION),
        Some("Nothing to cancel")
    );
    assert_eq!(press(&shown_panel, CommandSlot::CANCEL_PRODUCTION), SlotPress::Nothing);
    assert_eq!(
        press(&shown_panel, slot(0, 0)),
        SlotPress::Tunnel(UpgradeTunnel, TunnelCommand::Upgrade)
    );
    assert_eq!(press(&shown_panel, slot(0, 1)), SlotPress::OpenExpandMenu);
    assert_eq!(press(&shown_panel, slot(0, 2)), SlotPress::OpenEjectMenu);
    assert_eq!(InterfaceTemplate::of(TUNNEL), Some(InterfaceTemplate::Tunnel));

    let building = panel(&tunnel, InterfaceState::DefaultState, &Conditions::default());
    assert_eq!(
        press(&building, CommandSlot::CANCEL_PRODUCTION),
        SlotPress::Tunnel(CancelOperation, TunnelCommand::Cancel)
    );
}

/// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > Rally point`: the Tunnel's C, Set Rally Point,
/// enters AwaitingTarget\[SetRallyPoint\] as a production building's does: the panel marks it and greys the rest, Z is
/// Back, and the state holds while the Tunnel is selected, not for units.
#[test]
fn the_tunnels_c_awaits_its_rally_point() {
    use ButtonLook::{Back, Disabled, Pending};
    use PanelCommand::{CancelOperation, EjectMenu, ExpandMenu, SetRallyPoint, UpgradeTunnel};
    let tunnel = Selection::new([(id(1), TUNNEL)]);
    let default = panel(&tunnel, InterfaceState::DefaultState, &Conditions::default());
    let c = CommandSlot::RALLY_POINT;
    assert_eq!(press(&default, c), SlotPress::AwaitTarget(SetRallyPoint));
    let rally = InterfaceState::awaiting(SetRallyPoint);
    let awaiting = panel(&tunnel, rally, &Conditions::default());
    let command = PanelButton::Command;
    assert_eq!(
        shown(&awaiting),
        [
            (slot(0, 0), command(UpgradeTunnel), Disabled),
            (slot(0, 1), command(ExpandMenu), Disabled),
            (slot(0, 2), command(EjectMenu), Disabled),
            (CommandSlot::BACK, PanelButton::Back, Back),
            (CommandSlot::CANCEL_PRODUCTION, command(CancelOperation), Disabled),
            (c, command(SetRallyPoint), Pending),
        ]
    );
    assert_eq!(press(&awaiting, slot(0, 0)), SlotPress::Nothing, "waits");
    assert_eq!(press(&awaiting, CommandSlot::BACK), SlotPress::Back);
    assert!(still_valid(rally, &tunnel, true, &Conditions::default()));
    let units = Selection::new([(id(2), AGENT)]);
    assert!(!still_valid(rally, &units, true, &Conditions::default()));
}

/// The Tunnel's Q is greyed while the gate refuses its Upgrade (`Sim::can_upgrade`), with the gate's reason: already at
/// its top tier (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`), an operation under way, too few
/// Supplies, or something that blocks the larger area, never what (`factions/syndicate/tunnel_area_and_space.md >
/// Tunnel Area Non-Overlap Rule`). Pressed, it does nothing and says why; its price still shows.
#[test]
fn the_tunnels_upgrade_is_greyed_with_the_gates_reason() {
    use PanelCommand::UpgradeTunnel;
    let tunnel = Selection::new([(id(1), TUNNEL)]);
    let cases = [
        (Reject::TopTier(id(1)), "Already at the top tier"),
        (Reject::OperationUnderWay(id(1)), "This Tunnel is busy"),
        (Reject::InsufficientSupplies, "Not enough Supplies"),
        (Reject::UpgradeBlocked(id(1)), "Something blocks the upgrade"),
    ];
    for (reject, text) in cases {
        let conditions = Conditions::default()
            .refusing(UpgradeTunnel, reject)
            .pricing(UpgradeTunnel, BuildPrice::supplies(4));
        let shown_panel = panel(&tunnel, InterfaceState::DefaultState, &conditions);
        let q = shown_panel.get(slot(0, 0)).expect("Q");
        assert_eq!(
            (q.button, q.look),
            (PanelButton::Command(UpgradeTunnel), ButtonLook::Disabled)
        );
        assert_eq!(q.price, Some(BuildPrice::supplies(4)));
        assert_eq!(why_text(&shown_panel, slot(0, 0)), Some(text), "{reject:?}");
        assert_eq!(press(&shown_panel, slot(0, 0)), SlotPress::Nothing);
    }
}

/// `factions/syndicate/tunnel_menus.md > EjectMenu`: a tile per unit type of the sim's list, in grid order, each with
/// its count, one with none inside there all the same, 0 and greyed, greyed while the gate refuses its Eject, with the
/// gate's reason; a tile ejects at once and leaves the menu open; Z goes back to DefaultState. Seven further units take
/// R to C, after the Grenadier (`factions/syndicate/units/README.md > Files`), each greyed with its 0, as none is ever
/// inside; a Phantom inside, F is greyed for the tier below Tier 3, whose air exit door it goes out by.
#[test]
fn the_eject_menu_shows_the_network_in_grid_order_with_counts() {
    use ButtonLook::{Back, Common, Disabled};
    use PanelCommand::Eject;
    let tunnel = Selection::new([(id(1), TUNNEL)]);
    let none_inside =
        |conditions: Conditions, kind: ObjectKind| conditions.refusing(Eject(kind), Reject::NotInNetwork(kind));
    let conditions = (EJECT_MENU_ORDER[1..].iter())
        .fold(Conditions::default().with_network([(AGENT, 3)]), |c, &kind| {
            none_inside(c, kind)
        });
    let menu = panel(&tunnel, InterfaceState::EjectMenu, &conditions);
    let c = PanelButton::Command;
    let greyed = |slot: CommandSlot, kind: ObjectKind| (slot, c(Eject(kind)), Disabled);
    assert_eq!(
        shown(&menu),
        [
            (slot(0, 0), c(Eject(AGENT)), Common),
            greyed(slot(0, 1), GUARD),
            greyed(slot(0, 2), GRENADIER),
            greyed(slot(0, 3), ObjectKind::AssaultBike),
            greyed(slot(1, 0), ObjectKind::Shadebringer),
            greyed(slot(1, 1), ObjectKind::LaserBattery),
            greyed(slot(1, 2), ObjectKind::SubterraneanTransport),
            greyed(slot(1, 3), ObjectKind::Phantom),
            (CommandSlot::BACK, PanelButton::Back, Back),
            greyed(slot(2, 1), ObjectKind::Specter),
            greyed(slot(2, 2), ObjectKind::Prism),
        ]
    );
    let tiles = || {
        menu.slots()
            .filter(|&(slot, _)| slot != CommandSlot::BACK)
            .filter_map(|(_, s)| s)
    };
    let counts: Vec<u32> = tiles().filter_map(|s| s.count).collect();
    assert_eq!(counts, [3, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let labels: Vec<&str> = tiles().map(|s| s.label()).collect();
    assert_eq!(
        labels,
        ["AG", "GD", "GR", "AB", "SBR", "LB", "STR", "PHM", "SPR", "PRM"]
    );
    assert_eq!(menu.name(slot(0, 2)).as_deref(), Some("Eject Grenadier"));
    assert_eq!(menu.name(slot(2, 2)).as_deref(), Some("Eject Prism"));
    assert_eq!(why_text(&menu, slot(2, 1)), Some("None in the Tunnel Network"));
    assert_eq!(press(&menu, slot(0, 3)), SlotPress::Nothing);
    assert_eq!(menu.name(slot(0, 0)).as_deref(), Some("Eject Agent"));
    assert_eq!(why_text(&menu, slot(0, 1)), Some("None in the Tunnel Network"));
    let eject = TunnelCommand::Eject { kind: AGENT };
    assert_eq!(press(&menu, slot(0, 0)), SlotPress::Tunnel(Eject(AGENT), eject));
    assert_eq!(press(&menu, slot(0, 1)), SlotPress::Nothing);
    assert_eq!(press(&menu, CommandSlot::BACK), SlotPress::Back);
    assert_eq!(InterfaceState::EjectMenu.back(&tunnel), InterfaceState::DefaultState);
    assert_eq!(InterfaceState::EjectMenu.pending(), None);
    assert!(!InterfaceState::EjectMenu.takes_map_clicks());

    // While every Agent only just walked in, its tile is greyed, and says so; a Tunnel whose tier doesn't let a type
    // out greys it too.
    let in_transit = Conditions::default()
        .with_network([(AGENT, 1), (GUARD, 1), (PHANTOM, 2)])
        .refusing(Eject(AGENT), Reject::InTransit(AGENT))
        .refusing(
            Eject(GUARD),
            Reject::NoTransit {
                tunnel: id(1),
                kind: Some(GUARD),
            },
        )
        .refusing(
            Eject(PHANTOM),
            Reject::NoTransit {
                tunnel: id(1),
                kind: Some(PHANTOM),
            },
        );
    let menu = panel(&tunnel, InterfaceState::EjectMenu, &in_transit);
    assert_eq!(why_text(&menu, slot(0, 0)), Some("Still in transit"));
    assert_eq!(why_text(&menu, slot(0, 1)), Some("This Tunnel's tier is too low"));
    assert_eq!(why_text(&menu, slot(1, 3)), Some("This Tunnel's tier is too low"));
    assert_eq!(
        menu.get(slot(1, 3)).map(|s| (s.look, s.count)),
        Some((Disabled, Some(2)))
    );
    assert_eq!(
        menu.get(slot(0, 0)).map(|s| (s.look, s.count)),
        Some((Disabled, Some(1)))
    );
}

/// The menu holds while a Tunnel is the ActiveGroup, and only then; a Tunnel's EjectMenu and tiles are its own: with
/// two Tunnels selected (Ungroupable), they go to the one Tabbed to.
#[test]
fn the_eject_menu_belongs_to_the_active_tunnel() {
    let conditions = Conditions::default();
    let tunnels = Selection::new([(id(1), TUNNEL), (id(2), TUNNEL)]);
    assert!(still_valid(InterfaceState::EjectMenu, &tunnels, true, &conditions));
    assert!(!still_valid(InterfaceState::EjectMenu, &tunnels, false, &conditions));
    let hideout = Selection::new([(id(3), HIDEOUT)]);
    assert!(!still_valid(InterfaceState::EjectMenu, &hideout, true, &conditions));
    let active = tunnels.active_group().unwrap().instances;
    assert_eq!(active.len(), 1, "a Tunnel is Ungroupable");
    for command in [PanelCommand::EjectMenu, PanelCommand::Eject(AGENT)] {
        assert_eq!(recipients(&tunnels, command), active);
    }
    // Another type's panel shows its own grid in the EjectMenu, until the state is validated.
    let shown_panel = panel(&hideout, InterfaceState::EjectMenu, &conditions);
    assert_eq!(
        shown_panel.get(slot(0, 0)).map(|s| s.button),
        Some(PanelButton::Command(PanelCommand::Train(AGENT)))
    );
    // The tiles are the Tunnel's commands, and no one else's.
    let offered: BTreeSet<PanelCommand> = commands(TUNNEL)
        .into_iter()
        .filter(|c| matches!(c, PanelCommand::Eject(_)))
        .collect();
    let listed: BTreeSet<PanelCommand> = EJECT_MENU_ORDER.iter().map(|&k| PanelCommand::Eject(k)).collect();
    assert_eq!(offered, listed);
    assert!(offers(TUNNEL, PanelCommand::Eject(GUARD)) && !offers(HIDEOUT, PanelCommand::Eject(GUARD)));
    assert!(!offers(TUNNEL, PanelCommand::Eject(ObjectKind::Peacekeeper)));
}

/// Every slot but Z's, Back, is used: an eleventh type would take V.
#[test]
fn the_eject_menu_takes_the_slots_in_order_but_z() {
    use templates::syndicate::eject_menu::{grid, grid_of};
    let kinds = [AGENT; 11];
    let filled: Vec<CommandSlot> = CommandSlot::all()
        .zip(grid_of(&kinds))
        .filter_map(|(slot, entry)| entry.map(|_| slot))
        .collect();
    let all_but_z: Vec<CommandSlot> = CommandSlot::all().filter(|&s| s != CommandSlot::BACK).collect();
    assert_eq!(filled, all_but_z);
    let first_three: Vec<Option<PanelCommand>> = grid()[..3].to_vec();
    let ejects = [AGENT, GUARD, GRENADIER].map(|kind| Some(PanelCommand::Eject(kind)));
    assert_eq!(first_three, ejects, "Agent Q, Guard W, Grenadier E");
}

/// `factions/syndicate/structures/hideout.md > ObjectInterfaceState[Hideout]`: Q Build Agent, W Build Guard, E Build
/// Grenadier, X Cancel Production, C Set Rally Point. W and E are the Guard's recipe and the Grenadier's, each greyed
/// while the gate refuses it for want of its prerequisite (an Optics Lab and a Chemical Plant: `Reject::Requires`), and
/// each trains its unit once the gate takes it.
#[test]
fn the_hideout_has_q_w_e_x_and_c() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    let hideout = Selection::new([(id(1), HIDEOUT)]);
    let no_lab = Conditions::default()
        .refusing(Train(GUARD), Reject::Requires(ObjectKind::OpticsLab))
        .refusing(Train(GRENADIER), Reject::Requires(ObjectKind::ChemicalPlant));
    let shown_panel = panel(&hideout, InterfaceState::DefaultState, &no_lab);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(Train(AGENT)), Common),
            (slot(0, 1), c(Train(GUARD)), Disabled),
            (slot(0, 2), c(Train(GRENADIER)), Disabled),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Common),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common),
        ]
    );
    let labels: Vec<&str> = shown_panel.slots().filter_map(|(_, s)| s.map(|s| s.label())).collect();
    assert_eq!(labels, ["AG", "GD", "GR", "Cancel", "Rally"]);
    assert_eq!(why_text(&shown_panel, slot(0, 1)), Some("Requires an Optics Lab"));
    assert_eq!(why_text(&shown_panel, slot(0, 2)), Some("Requires a Chemical Plant"));
    assert_eq!(shown_panel.name(slot(0, 1)).as_deref(), Some("Train Guard"));
    assert_eq!(shown_panel.name(slot(0, 2)).as_deref(), Some("Train Grenadier"));
    assert_eq!(press(&shown_panel, slot(0, 1)), SlotPress::Nothing);
    assert_eq!(press(&shown_panel, slot(0, 2)), SlotPress::Nothing);
    assert_eq!(
        press(&shown_panel, slot(0, 0)),
        SlotPress::Produce(Train(AGENT), ProductionCommand::Train(AGENT))
    );
    assert_eq!(
        press(&shown_panel, CommandSlot::RALLY_POINT),
        SlotPress::AwaitTarget(SetRallyPoint)
    );
    // An Optics Lab and a Chemical Plant owned: W trains Guards, and E Grenadiers.
    let owned = Conditions::default();
    let shown_panel = panel(&hideout, InterfaceState::DefaultState, &owned);
    for (slot, kind) in [(slot(0, 1), GUARD), (slot(0, 2), GRENADIER)] {
        assert_eq!(shown_panel.get(slot).map(|s| (s.look, s.why)), Some((Common, None)));
        assert_eq!(
            press(&shown_panel, slot),
            SlotPress::Produce(Train(kind), ProductionCommand::Train(kind))
        );
    }
}

/// `factions/syndicate/structures/vehicle_assembly.md > Placeholder stats`. Q, W, E and R are its recipes, which train
/// a Bike, a Shadebringer, a Laser Battery and a Transport, W greyed while the gate refuses it for want of its Vault
/// (`Reject::Requires`), E for want of an Optics Lab and R for want of its Forge
/// (`factions/syndicate/units/subterranean_transport.md > TechPrerequisite`); C awaits the rally point's target, and
/// the panel's right-click sets it.
#[test]
fn the_vehicle_assembly_has_q_w_e_r_x_and_c() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    const TRANSPORT: ObjectKind = ObjectKind::SubterraneanTransport;
    let assembly = Selection::new([(id(1), VEHICLE_ASSEMBLY)]);
    const LASER: ObjectKind = ObjectKind::LaserBattery;
    let no_forge = Conditions::default()
        .refusing(Train(TRANSPORT), Reject::Requires(ObjectKind::Forge))
        .refusing(Train(LASER), Reject::Requires(ObjectKind::OpticsLab));
    let shown_panel = panel(&assembly, InterfaceState::DefaultState, &no_forge);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(Train(BIKE)), Common),
            (slot(0, 1), c(Train(SHADEBRINGER)), Common),
            (slot(0, 2), c(Train(LASER)), Disabled),
            (slot(0, 3), c(Train(TRANSPORT)), Disabled),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Common),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common),
        ]
    );
    let labels: Vec<&str> = shown_panel.slots().filter_map(|(_, s)| s.map(|s| s.label())).collect();
    assert_eq!(labels, ["AB", "SBR", "LB", "STR", "Cancel", "Rally"]);
    let names: Vec<String> = shown_panel
        .slots()
        .filter_map(|(slot, _)| shown_panel.name(slot))
        .collect();
    assert_eq!(
        names[..4],
        [
            "Train Assault Bike",
            "Train Shadebringer",
            "Train Laser Battery",
            "Train Subterranean Transport"
        ]
    );
    assert_eq!(why_text(&shown_panel, slot(0, 2)), Some("Requires an Optics Lab"));
    assert_eq!(press(&shown_panel, slot(0, 2)), SlotPress::Nothing);
    let with_lab = panel(&assembly, InterfaceState::DefaultState, &Conditions::default());
    assert_eq!(
        press(&with_lab, slot(0, 2)),
        SlotPress::Produce(Train(LASER), ProductionCommand::Train(LASER))
    );
    assert_eq!(why_text(&shown_panel, slot(0, 3)), Some("Requires a Forge"));
    assert_eq!(press(&shown_panel, slot(0, 3)), SlotPress::Nothing);
    assert_eq!(
        press(&shown_panel, slot(0, 0)),
        SlotPress::Produce(Train(BIKE), ProductionCommand::Train(BIKE))
    );
    assert_eq!(
        press(&shown_panel, slot(0, 1)),
        SlotPress::Produce(Train(SHADEBRINGER), ProductionCommand::Train(SHADEBRINGER))
    );
    let no_vault = Conditions::default().refusing(Train(SHADEBRINGER), Reject::Requires(ObjectKind::Vault));
    let without = panel(&assembly, InterfaceState::DefaultState, &no_vault);
    assert_eq!(without.get(slot(0, 1)).map(|s| s.look), Some(Disabled));
    assert_eq!(why_text(&without, slot(0, 1)), Some("Requires a Vault"));
    assert_eq!(press(&without, slot(0, 1)), SlotPress::Nothing);
    assert_eq!(
        press(&shown_panel, CommandSlot::RALLY_POINT),
        SlotPress::AwaitTarget(SetRallyPoint)
    );
    // A Forge owned: R trains Transports.
    let with_forge = panel(&assembly, InterfaceState::DefaultState, &Conditions::default());
    assert_eq!(
        with_forge.get(slot(0, 3)).map(|s| (s.look, s.why)),
        Some((Common, None))
    );
    assert_eq!(
        press(&with_forge, slot(0, 3)),
        SlotPress::Produce(Train(TRANSPORT), ProductionCommand::Train(TRANSPORT))
    );
    assert_eq!(
        InterfaceTemplate::of(VEHICLE_ASSEMBLY),
        Some(InterfaceTemplate::Production)
    );
}

/// `factions/syndicate/structures/aerospace_assembly.md > Placeholder stats`. Q is its recipe, which trains a Phantom,
/// greyed while the gate refuses it for want of its prerequisite (`Reject::Requires`); W the Specter's, greyed alike
/// without a Vault, and E the Prism's, without an Orbital Command; C awaits the rally point's target. The Forge has no panel (`factions/syndicate/structures/forge.md`).
#[test]
fn the_aerospace_assembly_has_q_w_e_x_and_c() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    let assembly = Selection::new([(id(1), AEROSPACE_ASSEMBLY)]);
    let prism = ObjectKind::Prism;
    let specter = ObjectKind::Specter;
    let no_lab = (Conditions::default().refusing(Train(PHANTOM), Reject::Requires(ObjectKind::OpticsLab)))
        .refusing(Train(specter), Reject::Requires(ObjectKind::Vault))
        .refusing(Train(prism), Reject::Requires(ObjectKind::OrbitalCommand));
    let shown_panel = panel(&assembly, InterfaceState::DefaultState, &no_lab);
    let c = PanelButton::Command;
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(Train(PHANTOM)), Disabled),
            (slot(0, 1), c(Train(specter)), Disabled),
            (slot(0, 2), c(Train(prism)), Disabled),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Common),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common),
        ]
    );
    let labels: Vec<&str> = shown_panel.slots().filter_map(|(_, s)| s.map(|s| s.label())).collect();
    assert_eq!(labels, ["PHM", "SPR", "PRM", "Cancel", "Rally"]);
    let names: Vec<String> = shown_panel
        .slots()
        .filter_map(|(slot, _)| shown_panel.name(slot))
        .collect();
    assert_eq!(names[..3], ["Train Phantom", "Train Specter", "Train Prism"]);
    assert_eq!(why_text(&shown_panel, slot(0, 0)), Some("Requires an Optics Lab"));
    assert_eq!(press(&shown_panel, slot(0, 0)), SlotPress::Nothing);
    assert_eq!(why_text(&shown_panel, slot(0, 1)), Some("Requires a Vault"));
    assert_eq!(press(&shown_panel, slot(0, 1)), SlotPress::Nothing);
    assert_eq!(why_text(&shown_panel, slot(0, 2)), Some("Requires an Orbital Command"));
    assert_eq!(press(&shown_panel, slot(0, 2)), SlotPress::Nothing);
    assert_eq!(
        press(&shown_panel, CommandSlot::RALLY_POINT),
        SlotPress::AwaitTarget(SetRallyPoint)
    );
    // An Optics Lab owned: Q trains Phantoms.
    let with_lab = panel(&assembly, InterfaceState::DefaultState, &Conditions::default());
    assert_eq!(with_lab.get(slot(0, 0)).map(|s| (s.look, s.why)), Some((Common, None)));
    assert_eq!(
        press(&with_lab, slot(0, 0)),
        SlotPress::Produce(Train(PHANTOM), ProductionCommand::Train(PHANTOM))
    );
    assert_eq!(
        InterfaceTemplate::of(AEROSPACE_ASSEMBLY),
        Some(InterfaceTemplate::Production)
    );
}

/// Each research expansion's DefaultState with no research done (`factions/syndicate/structures/*.md > Research >
/// Panel`): its lines' first levels and its one-offs from Q in its research's order, each issued at once as its
/// Research, and X Cancel Upgrade; nothing else. A level refused for want of a Tunnel tier is greyed with
/// `Requires a Tier 2 Tunnel` (`sc_sim::Reject::RequiresTunnelTier`).
#[test]
fn each_research_expansion_keys_its_research_in_its_panels_order() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, Research};
    use sc_sim::Tech::{self, *};
    let labs: [(ObjectKind, &[Tech], &[&str]); 5] = [
        (
            ObjectKind::OpticsLab,
            &[LaserWeaponsL1, Refract, HighDensityBatteries, PrecisionCollimators],
            &["LW L1", "Ref", "HDB", "PC"],
        ),
        (
            ObjectKind::ChemicalPlant,
            &[ExplosiveWeaponsL1, PressurizedTanks, ConcussiveCharges],
            &["EW L1", "PT", "CC"],
        ),
        (
            ObjectKind::Forge,
            &[CombatSuitsL1, ArmoredChassisL1, HardenedFuselagesL1],
            &["CS L1", "AC L1", "HF L1"],
        ),
        (ObjectKind::NullChamber, &[Premonition, Urgency], &["Pre", "Urg"]),
        (
            ObjectKind::OrbitalCommand,
            &[ReserveBoosters, WideFieldOptics],
            &["RBo", "WFO"],
        ),
    ];
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    for (kind, techs, labels) in labs {
        let lab = Selection::new([(id(1), kind)]);
        let shown = panel(&lab, InterfaceState::DefaultState, &conditions);
        assert_eq!(
            InterfaceTemplate::of(kind),
            Some(InterfaceTemplate::Structure),
            "{kind:?}"
        );
        let mut expected: Vec<_> = (techs.iter().enumerate())
            .map(|(i, &tech)| (slot(0, i as u8), PanelButton::Command(Research(tech)), Common))
            .collect();
        expected.push((
            CommandSlot::CANCEL_PRODUCTION,
            PanelButton::Command(CancelProduction),
            Disabled,
        ));
        let keys: Vec<_> = (CommandSlot::all())
            .filter_map(|at| shown.get(at).map(|s| (at, s.button, s.look)))
            .collect();
        assert_eq!(keys, expected, "{kind:?}");
        let shown_labels: Vec<&str> = shown.slots().filter_map(|(_, s)| Some(s?.label())).collect();
        assert_eq!(shown_labels[..labels.len()], *labels, "{kind:?}");
        assert_eq!(
            shown.name(CommandSlot::CANCEL_PRODUCTION).as_deref(),
            Some("Cancel Upgrade")
        );
    }
    let lab = Selection::new([(id(1), ObjectKind::OpticsLab)]);
    let tier = Conditions::default().refusing(Research(LaserWeaponsL1), Reject::RequiresTunnelTier(2));
    let greyed = panel(&lab, InterfaceState::DefaultState, &tier);
    assert_eq!(why_text(&greyed, slot(0, 0)), Some("Requires a Tier 2 Tunnel"));
}

/// The research keys that need a building besides their lab (`factions/syndicate/structures/{optics_lab,chemical_plant,
/// null_chamber}.md > Research`), each greyed with its `Requires ...` reason (`Reject::Requires`, and a Tier 3 Tunnel's
/// for the Null Chamber's Premonition) while its owner lacks the building, as the panels' snapshot shows them, and
/// ready once it stands.
#[test]
fn the_labs_greyed_reasons_name_the_building_each_research_needs() {
    use PanelCommand::Research;
    use sc_sim::Tech::{self, *};
    const VAULT: ObjectKind = ObjectKind::Vault;
    let cases: [(ObjectKind, Tech, u8, Reject, &str); 6] = [
        (
            ObjectKind::OpticsLab,
            Refract,
            1,
            Reject::Requires(VEHICLE_ASSEMBLY),
            "Requires a Vehicle Assembly",
        ),
        (
            ObjectKind::OpticsLab,
            HighDensityBatteries,
            2,
            Reject::Requires(VEHICLE_ASSEMBLY),
            "Requires a Vehicle Assembly",
        ),
        (
            ObjectKind::OpticsLab,
            PrecisionCollimators,
            3,
            Reject::Requires(AEROSPACE_ASSEMBLY),
            "Requires an Aerospace Assembly",
        ),
        (
            ObjectKind::ChemicalPlant,
            PressurizedTanks,
            1,
            Reject::Requires(VEHICLE_ASSEMBLY),
            "Requires a Vehicle Assembly",
        ),
        (
            ObjectKind::ChemicalPlant,
            ConcussiveCharges,
            2,
            Reject::Requires(VAULT),
            "Requires a Vault",
        ),
        (
            ObjectKind::NullChamber,
            Premonition,
            0,
            Reject::RequiresTunnelTier(3),
            "Requires a Tier 3 Tunnel",
        ),
    ];
    for (kind, tech, at, reject, text) in cases {
        let lab = Selection::new([(id(1), kind)]);
        let key = slot(0, at);
        let missing = Conditions::default().refusing(Research(tech), reject);
        let greyed = panel(&lab, InterfaceState::DefaultState, &missing);
        assert_eq!(
            greyed.get(key).map(|s| (s.button, s.look)),
            Some((PanelButton::Command(Research(tech)), ButtonLook::Disabled)),
            "{tech:?}"
        );
        assert_eq!(why_text(&greyed, key), Some(text), "{tech:?}");
        assert_eq!(press(&greyed, key), SlotPress::Nothing, "{tech:?} greyed");
        let ready = panel(&lab, InterfaceState::DefaultState, &Conditions::default());
        assert_eq!(
            ready.get(key).map(|s| (s.button, s.look)),
            Some((PanelButton::Command(Research(tech)), ButtonLook::Common)),
            "{tech:?}"
        );
        assert_eq!(why_text(&ready, key), None, "{tech:?}");
        assert_eq!(
            press(&ready, key),
            SlotPress::Produce(Research(tech), sc_sim::ProductionCommand::Research(tech)),
            "{tech:?}"
        );
    }
}

/// `factions/syndicate/structures/optics_lab.md > Research > Panel`: a one-off queued or in progress leaves the key, at
/// that Optics Lab and at another, and stays gone once researched; cancelling it brings it back. Laser Weapons with
/// Level 1 completed and Level 2 queued shows Level 3 greyed, saying `Requires Laser Weapons Level 2`, and Level 3 is
/// pressable once Level 2 completes (`core/tech_and_research.md > Research > Research buttons`).
#[test]
fn a_queued_one_off_leaves_every_optics_labs_panel_and_a_line_shows_its_next_level() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::Research;
    use sc_sim::Tech::{HighDensityBatteries, LaserWeaponsL1, LaserWeaponsL2, LaserWeaponsL3, Refract};
    let labs = Selection::new([(id(1), ObjectKind::OpticsLab)]);
    let other = Selection::new([(id(2), ObjectKind::OpticsLab)]);
    let ws = |selection: &Selection, conditions: &Conditions| {
        let shown = panel(selection, InterfaceState::DefaultState, conditions);
        [slot(0, 1), slot(0, 2)].map(|at| shown.get(at).map(|s| s.button))
    };
    let (refract, hdb) = (
        PanelButton::Command(Research(Refract)),
        PanelButton::Command(Research(HighDensityBatteries)),
    );
    let queued = Conditions::default().refusing(Research(Refract), Reject::ResearchUnderWay(Refract));
    for selection in [&labs, &other] {
        assert_eq!(ws(selection, &queued), [None, Some(hdb)]);
        let done = Conditions::default().refusing(Research(Refract), Reject::Researched(Refract));
        assert_eq!(ws(selection, &done), [None, Some(hdb)]);
        assert_eq!(
            ws(selection, &Conditions::default()),
            [Some(refract), Some(hdb)],
            "cancelled"
        );
    }
    let key = |conditions: &Conditions| {
        let shown = panel(&labs, InterfaceState::DefaultState, conditions);
        (
            shown.get(slot(0, 0)).map(|s| (s.button, s.look)),
            why_text(&shown, slot(0, 0)),
        )
    };
    let level = |tech| PanelButton::Command(Research(tech));
    let two_queued = Conditions::default()
        .refusing(Research(LaserWeaponsL1), Reject::Researched(LaserWeaponsL1))
        .refusing(Research(LaserWeaponsL2), Reject::ResearchUnderWay(LaserWeaponsL2))
        .refusing(Research(LaserWeaponsL3), Reject::RequiresTech(LaserWeaponsL2));
    assert_eq!(
        key(&two_queued),
        (
            Some((level(LaserWeaponsL3), Disabled)),
            Some("Requires Laser Weapons Level 2")
        )
    );
    let two_done = Conditions::default()
        .refusing(Research(LaserWeaponsL1), Reject::Researched(LaserWeaponsL1))
        .refusing(Research(LaserWeaponsL2), Reject::Researched(LaserWeaponsL2));
    assert_eq!(key(&two_done), (Some((level(LaserWeaponsL3), Common)), None));
    let three_queued = two_done.refusing(Research(LaserWeaponsL3), Reject::ResearchUnderWay(LaserWeaponsL3));
    assert_eq!(key(&three_queued).0, None);
}

/// `factions/syndicate/units/grenadier.md > ObjectInterfaceState: BasicCombatUnitInterfaceState`: the Grenadier's panel
/// is the generic combat grid, whose D, Attack Ground, it can take, as every attack that can miss (`systems/combat.md >
/// AttackType > CanTargetGround`: true for a DoublyDisjointed one), where the Guard's laser can't. Common to
/// Grenadiers, D awaits its target and goes to them all; beside a Guard, it is their group's command, which goes to the
/// Grenadiers alone while they are the ActiveGroup. Like every infantry, it can't reverse. R, its Sonic Grenade,
/// awaits the spot it is thrown at.
#[test]
fn the_grenadier_gets_the_combat_grid_and_attack_ground() {
    use ButtonLook::{Common, Unavailable};
    use PanelCommand::{Attack, AttackGround, HoldPosition, Move, Patrol, Reverse, Stop};
    const SONIC: PanelCommand = PanelCommand::Cast(sc_sim::defs::AreaAbility::SonicGrenade);
    let grenadiers = Selection::new([(id(1), GRENADIER), (id(2), GRENADIER)]);
    let shown_panel = panel(&grenadiers, InterfaceState::DefaultState, &Conditions::default());
    let c = PanelButton::Command;
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(Move), Common),
            (slot(0, 1), c(Reverse), Unavailable),
            (slot(0, 2), c(HoldPosition), Common),
            (slot(0, 3), c(SONIC), Common),
            (slot(1, 0), c(Attack), Common),
            (slot(1, 1), c(Patrol), Common),
            (slot(1, 2), c(AttackGround), Common),
            (slot(2, 1), c(Stop), Common),
        ]
    );
    assert_eq!(press(&shown_panel, slot(0, 3)), SlotPress::AwaitTarget(SONIC));
    assert_eq!(press(&shown_panel, slot(1, 2)), SlotPress::AwaitTarget(AttackGround));
    assert_eq!(recipients(&grenadiers, AttackGround), [id(1), id(2)]);
    assert_eq!(
        InterfaceTemplate::of(GRENADIER),
        Some(InterfaceTemplate::BasicCombatUnit)
    );
    assert!(offers(GRENADIER, AttackGround) && !offers(GUARD, AttackGround));

    let mut with_guard = Selection::new([(id(1), GRENADIER), (id(3), GUARD)]);
    assert!(!is_common(&with_guard, AttackGround));
    while !with_guard.in_active_group(id(1)) {
        assert!(with_guard.cycle(true), "Tab");
    }
    assert_eq!(recipients(&with_guard, AttackGround), [id(1)]);
}

/// A Grenadier's R, read from a game (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`): once it has
/// thrown its grenade, greyed `No sonic grenade` alone, pressing nothing; beside a Grenadier that still carries one,
/// live and awaiting its spot (every selected Grenadier with a grenade throws). Its owner has a Vault, which the
/// grenade needs (`factions/syndicate/structures/vault.md`).
#[test]
fn r_is_greyed_while_no_selected_grenadier_carries_its_grenade() {
    use bevy::math::Vec2;
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Command, Faction, PlayerId, SpawnAt};

    use crate::command_ui::feedback::NO_SONIC_GRENADE_TEXT;
    const SONIC: PanelCommand = PanelCommand::Cast(sc_sim::defs::AreaAbility::SonicGrenade);
    let (p1, r) = (PlayerId(1), slot(0, 3));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(p1, Faction::Syndicate)
        .spawn(GRENADIER, Some(p1), SpawnAt::Point(Vec2::new(500.0, 300.0)))
        .spawn(GRENADIER, Some(p1), SpawnAt::Point(Vec2::new(500.0, 400.0)))
        .spawn(
            sc_sim::ObjectKind::Vault,
            Some(p1),
            SpawnAt::Tile(sc_sim::TilePos::new(0, 0)),
        )
        .start();
    t.without_auto_targeting();
    let throw = Command::Cast {
        casters: vec![id(1)],
        ability: sc_sim::defs::AreaAbility::SonicGrenade,
        at: Vec2::new(650.0, 300.0),
    };
    t.at(2, p1, throw);
    for _ in 0..200 {
        if t.sim().object(id(1)).is_some_and(|o| o.grenade_thrown) {
            break;
        }
        t.step();
    }
    assert!(
        t.sim().object(id(1)).is_some_and(|o| o.grenade_thrown),
        "thrown by 200 ticks"
    );
    let panel_of = |selection: &Selection| {
        panel(
            selection,
            InterfaceState::DefaultState,
            &Conditions::of(t.sim(), p1, selection),
        )
    };
    let thrown = panel_of(&Selection::new([(id(1), GRENADIER)]));
    assert_eq!(
        thrown.get(r).map(|s| (s.button, s.look)),
        Some((PanelButton::Command(SONIC), ButtonLook::Disabled))
    );
    assert_eq!(why_text(&thrown, r), Some(NO_SONIC_GRENADE_TEXT));
    assert_eq!(NO_SONIC_GRENADE_TEXT, "No sonic grenade");
    assert_eq!(press(&thrown, r), SlotPress::Nothing, "greyed");
    let both = panel_of(&Selection::new([(id(1), GRENADIER), (id(2), GRENADIER)]));
    assert_eq!(
        both.get(r).map(|s| (s.button, s.look)),
        Some((PanelButton::Command(SONIC), ButtonLook::Common))
    );
    assert_eq!(press(&both, r), SlotPress::AwaitTarget(SONIC));
}

/// A Guard's R, read from a game (`factions/syndicate/units/guard.md > EMP Grenade (ability)`): once it has thrown its
/// grenade, greyed `No EMP grenade` alone, pressing nothing; beside a Guard that still carries one, live and awaiting
/// its spot. Its owner has a Vault, which the grenade needs (`factions/syndicate/structures/vault.md`).
#[test]
fn r_is_greyed_while_no_selected_guard_carries_its_grenade() {
    use bevy::math::Vec2;
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Command, Faction, PlayerId, SpawnAt};

    use crate::command_ui::feedback::NO_EMP_GRENADE_TEXT;
    const EMP: PanelCommand = PanelCommand::Cast(sc_sim::defs::AreaAbility::EmpGrenade);
    let (p1, r) = (PlayerId(1), slot(0, 3));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(p1, Faction::Syndicate)
        .spawn(GUARD, Some(p1), SpawnAt::Point(Vec2::new(500.0, 300.0)))
        .spawn(GUARD, Some(p1), SpawnAt::Point(Vec2::new(500.0, 400.0)))
        .spawn(
            sc_sim::ObjectKind::Vault,
            Some(p1),
            SpawnAt::Tile(sc_sim::TilePos::new(0, 0)),
        )
        .start();
    t.without_auto_targeting();
    let throw = Command::Cast {
        casters: vec![id(1)],
        ability: sc_sim::defs::AreaAbility::EmpGrenade,
        at: Vec2::new(650.0, 300.0),
    };
    t.at(2, p1, throw);
    for _ in 0..200 {
        if t.sim().object(id(1)).is_some_and(|o| o.grenade_thrown) {
            break;
        }
        t.step();
    }
    assert!(
        t.sim().object(id(1)).is_some_and(|o| o.grenade_thrown),
        "thrown by 200 ticks"
    );
    let panel_of = |selection: &Selection| {
        panel(
            selection,
            InterfaceState::DefaultState,
            &Conditions::of(t.sim(), p1, selection),
        )
    };
    let thrown = panel_of(&Selection::new([(id(1), GUARD)]));
    assert_eq!(
        thrown.get(r).map(|s| (s.button, s.look)),
        Some((PanelButton::Command(EMP), ButtonLook::Disabled))
    );
    assert_eq!(why_text(&thrown, r), Some(NO_EMP_GRENADE_TEXT));
    assert_eq!(NO_EMP_GRENADE_TEXT, "No EMP grenade");
    assert_eq!(press(&thrown, r), SlotPress::Nothing, "greyed");
    let both = panel_of(&Selection::new([(id(1), GUARD), (id(2), GUARD)]));
    assert_eq!(
        both.get(r).map(|s| (s.button, s.look)),
        Some((PanelButton::Command(EMP), ButtonLook::Common))
    );
    assert_eq!(press(&both, r), SlotPress::AwaitTarget(EMP));
}

/// The Specter's F, Return to Base (`factions/syndicate/units/specter.md > Placeholder stats`), read from a game:
/// greyed, `No Tier 3 Tunnel`, while its owner's one Tunnel is at Tier 1, and pressed it gives nothing; available
/// once the Tunnel is at Tier 3, an Enter on it then.
#[test]
fn the_specters_return_to_base_is_greyed_without_a_tier_3_tunnel() {
    use bevy::math::Vec2;
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Command, DebugCommand, Faction, PlayerId, SpawnAt, TilePos};

    use crate::command_ui::feedback::NO_NETWORK_BASE_TEXT;
    let (p1, f, specter) = (PlayerId(1), slot(1, 3), ObjectId(2));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(p1, Faction::Syndicate)
        .spawn(TUNNEL, Some(p1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::Specter, Some(p1), SpawnAt::Point(Vec2::new(500.0, 300.0)))
        .start();
    t.run_until(1);
    let one = Selection::new([(specter, ObjectKind::Specter)]);
    let panel_now =
        |t: &sc_sim::testing::TestSim| panel(&one, InterfaceState::DefaultState, &Conditions::of(t.sim(), p1, &one));
    let greyed = panel_now(&t);
    assert_eq!(greyed.name(f).as_deref(), Some("Return to Base"));
    assert_eq!(greyed.get(f).map(|shown| shown.look), Some(ButtonLook::Disabled));
    assert_eq!(why_text(&greyed, f), Some(NO_NETWORK_BASE_TEXT));
    assert_eq!(press(&greyed, f), SlotPress::Nothing, "greyed");

    t.at(
        2,
        p1,
        Command::Debug(DebugCommand::SetTier {
            id: ObjectId(1),
            tier: 3,
        }),
    );
    t.run_until(2);
    let open = panel_now(&t);
    assert_eq!(open.get(f).map(|shown| shown.look), Some(ButtonLook::Common));
    assert_eq!(
        press(&open, f),
        SlotPress::Issue(PanelCommand::ReturnToBase, OrderKind::ReturnToBase)
    );
}
