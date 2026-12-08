//! The pointer's preview of a click (`systems/controls/hud.md > PointerDisplayType`): in DefaultState the
//! one thing the selected objects would all do on a right-click, or Mixed when they would do different things; while a
//! target is awaited, the pending command's look over a valid target, else Inactive ([`pointer_display`]). Split
//! from `super` (the resolution of the clicks themselves), whose rules it previews.

use std::collections::BTreeSet;

use sc_sim::{Ability, ObjectId, OrderKind};

use super::{
    MapTarget, Resolved, UnitCapabilities, object_right_click, relay_reach, repaired_by, target_resolution, tower_free,
};
use crate::command_ui::interface::{InterfaceState, PanelCommand};

/// `systems/controls/hud.md > PointerDisplayType > Types` that the game can show so far.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PointerDisplay {
    /// Nothing will happen on a click.
    Inactive,
    Move,
    Attack,
    AttackGround,
    Patrol,
    /// A worker gathers from this resource.
    GatherResources,
    /// A worker returns what it carries to this drop-off point.
    ReturnResources,
    /// A unit enters this object: the sim's Enter (`sc_sim::OrderKind::Enter`): an Agent that carries nothing, or any
    /// unit the Tunnel's tier lets into the network, over an own Tunnel in operation; never over a site, which takes no
    /// Enter. The Recruits' too, over an own building in operation that takes them in, the Armory, and never over its
    /// site; and the Garrison's four kinds' over an own Garrison. Not the Recruits' over one full and damaged, which
    /// they repair.
    Enter,
    /// `systems/controls/hud.md > Mixed Right-Click Preview`: the selected units
    /// would do different things on a right-click.
    Mixed,
    /// The Recruits' Assist Construction: over an own building under construction that the selection builds from
    /// outside, on a right-click (`factions/cults/units/recruit.md > Right-Click Resolution`) and while S awaits its
    /// target.
    Assist,
    /// The Recruits' Repair: over a damaged own structure or vehicle they can repair, and the Agents' over a
    /// damaged own Tunnel or Laser Turret, on a right-click and while D awaits its target. On a right-click, over a
    /// building the selection could enter only while it is full.
    Repair,
    /// A Shrine's cast (`factions/cults/structures/shrine.md > Placeholder stats`), over a point the player sees now,
    /// while Q or W awaits it: **Placeholder (not in the design's Types)**, a look of its own
    /// (`crate::command_ui::cursor`), with the ability's circle on the ground around the point
    /// (`crate::command_ui::indicators::cast`). Over a point out of vision, Inactive (`> Types`).
    Cast,
    /// A Laser Battery's Relay, over a Prism it can relay to, while C awaits its target
    /// (`systems/controls/hud.md > PointerDisplayType > Types`): **Placeholder (not in the design: the art pass)**, a
    /// look of its own (`crate::command_ui::cursor`).
    Relay,
}

impl PointerDisplay {
    /// The PointerDisplayType of an order a click gives: Attack for an AttackMove too (`systems/controls/hud.md >
    /// Resolution Rules > AwaitingTarget[CommandType]`); GatherResources for a Gather, ReturnResources for a Drop Off,
    /// Enter for an Enter, Assist for an Assist and Repair for a Repair. An aircraft's right-click on an own Airfield,
    /// a Rebase onto another or a Return to Base onto its own (`systems/mechanics/aircraft_landing.md > Assigned
    /// base`), shows Enter: **Placeholder (not in the design: `systems/controls/hud.md > Types` has no row for it; the
    /// aircraft flies there to land, as a unit goes into what it enters)**; and so does a Supply Chopper's Attach to
    /// Tower, the same placeholder, its Pick Up Supplies GatherResources and its Drop Off Supplies ReturnResources, an
    /// Agent's on a station and at its Tunnel (placeholders: no row names them). No click gives Hold, Stop, a Shroud, a
    /// Launch, a vehicle deploy or an Unload All.
    pub fn of_order(kind: OrderKind) -> Self {
        crate::command_ui::orders::row(kind).pointer
    }

    /// The PointerDisplayType of what a click gives an object: its order's, or Move for a rally point
    /// (`systems/controls/hud.md > Resolution Rules > DefaultState`; `systems/controls/hud.md > Resolution Rules >
    /// AwaitingTarget[CommandType]`). Set Drop-off over a drop-off shows ReturnResources: **placeholder**, the rules
    /// have no AwaitingTarget\[SetDropOffLocation\] row, and its target is the drop-off point the loads will return to.
    /// A cast shows Cast. A Schedule Deliveries shows GatherResources (`systems/controls/hud.md > Resolution Rules >
    /// AwaitingTarget[CommandType]`). A targeted unit cast shows Attack: **Placeholder (not in the design: no row names
    /// it; a cast picks its unit as an Attack does)**.
    pub fn of(resolved: Resolved) -> Self {
        match resolved {
            Resolved::Order(kind) => Self::of_order(kind),
            Resolved::Rally(_) => PointerDisplay::Move,
            Resolved::Ability(Ability::SetDropOff(_)) => PointerDisplay::ReturnResources,
            Resolved::Ability(_) => PointerDisplay::Inactive,
            Resolved::Cast(..) => PointerDisplay::Cast,
            Resolved::Schedule(_) => PointerDisplay::GatherResources,
            Resolved::CastOn(..) => PointerDisplay::Attack,
        }
    }
}

/// `systems/controls/hud.md > PointerDisplayType > Resolution Rules` over `target`, for the selected `units` (none:
/// nothing commandable is selected, `systems/controls/interface.md > CommandPanel`). In a build menu, a Tunnel's
/// EjectMenu or ExpandMenu, a pool building's KindMenu or an Altar's AugmentMenus the right-click previewed as in
/// DefaultState, since it does its normal right-click there. AwaitingPlacement has no pointer display type, the
/// building ghost serving as the cursor (`crate::command_ui::cursor` shows none): Inactive here.
pub fn pointer_display(interface: InterfaceState, units: &[UnitCapabilities], target: &MapTarget) -> PointerDisplay {
    pointer_display_reaching(interface, units, target, &[])
}

/// [`pointer_display`] while the Relay awaits its target: `reachable` is the Prisms the selected Batteries reach
/// (`sc_sim::Sim::relay_targets`), the set a click is judged by ([`relay_reach`]). While a targeted unit cast awaits
/// its target, `reachable` is the hovered object if the gate would take the cast on it (`crate::command_ui::cursor`).
pub fn pointer_display_reaching(
    interface: InterfaceState,
    units: &[UnitCapabilities],
    target: &MapTarget,
    reachable: &[ObjectId],
) -> PointerDisplay {
    if units.is_empty() {
        return PointerDisplay::Inactive;
    }
    match interface {
        InterfaceState::DefaultState
        | InterfaceState::BuildMenu(_)
        | InterfaceState::EjectMenu
        | InterfaceState::ExpandMenu
        | InterfaceState::KindMenu(_)
        | InterfaceState::AugmentMenu(_)
        | InterfaceState::AugmentStateMenu(..) => right_click_display(units, target),
        InterfaceState::AwaitingTarget { pending, .. } => awaiting_display(pending, units, target, reachable),
        InterfaceState::AwaitingPlacement(_) => PointerDisplay::Inactive,
    }
}

/// `systems/controls/hud.md > Resolution Rules > DefaultState` and
/// `systems/controls/hud.md > Mixed Right-Click Preview`: the right-click preview,
/// from the action each of `units` would take ([`object_right_click`]). One action shows its pointer, more than one
/// Mixed, none Inactive. An action is a PointerDisplayType, so a Move to the location, a Follow and a rally point are
/// all Move.
pub fn right_click_display(units: &[UnitCapabilities], target: &MapTarget) -> PointerDisplay {
    let actions: BTreeSet<PointerDisplay> = units
        .iter()
        .filter_map(|&unit| object_right_click(unit, target))
        .map(PointerDisplay::of)
        .collect();
    let mut actions = actions.into_iter();
    match (actions.next(), actions.next()) {
        (None, _) => PointerDisplay::Inactive,
        (Some(action), None) => action,
        (Some(_), Some(_)) => PointerDisplay::Mixed,
    }
}

/// `systems/controls/hud.md > Resolution Rules > AwaitingTarget[CommandType]`: the pending command's look over a target
/// it can use, else Inactive (Reverse's over the ground). A Repair's over a damaged own object that one of the selected
/// `units` repairs ([`repaired_by`]): over one that none of them repairs, an Agent's over a Storage, the gate would
/// refuse the click. A Supply Chopper's Drop Off Supplies' and Attach to Tower's over an own Supply Tower free for one
/// of them ([`tower_free`]): over one another chopper is attached to, the gate would refuse the click
/// (`sc_sim::Reject::TowerTaken`). A Relay's over a Prism that is not one of `reachable`: Inactive. So is a
/// targeted unit cast's over an object that is not one of `reachable`, the units the gate would let it take.
fn awaiting_display(
    pending: PanelCommand,
    units: &[UnitCapabilities],
    target: &MapTarget,
    reachable: &[ObjectId],
) -> PointerDisplay {
    match (pending, target.target) {
        (PanelCommand::Relay, _) if !relay_reach(pending, target, reachable) => PointerDisplay::Inactive,
        (PanelCommand::CastOn(_), on) if !on.object().is_some_and(|id| reachable.contains(&id)) => {
            PointerDisplay::Inactive
        }
        (PanelCommand::Repair, _) if !repaired_by(units, target) => PointerDisplay::Inactive,
        (PanelCommand::DropOffSupplies | PanelCommand::AttachToTower, _) if !tower_free(units, target) => {
            PointerDisplay::Inactive
        }
        _ => target_resolution(pending, target).map_or(PointerDisplay::Inactive, PointerDisplay::of),
    }
}
