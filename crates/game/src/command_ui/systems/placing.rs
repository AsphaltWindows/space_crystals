//! AwaitingPlacement's systems (`super`): the placement keys turn the ghost, a left-click places it, letting go of
//! Shift ends the Drones' and the Recruits' queued placement, and the input layer is told whether a building is being
//! placed.

use bevy::prelude::*;
use sc_sim::{ConstructionCommand, OrderKind, Reject, TunnelCommand};

use super::OrderOutbox;
use crate::ClientMode;
use crate::command_ui::interface::{
    Builder, InterfaceState, Placing, WhyUnavailable, commandable, deploy_at_recipient, deploy_recipient, recipients,
};
use crate::command_ui::{CommandRefused, InvalidPlacement};
use crate::editor::orientation::Turn;
use crate::input::{self, ActionState, Bindings, InputAction, MapClick};
use crate::placement::ghost::recruits_check;
use crate::selection::{ControlStates, LocalControl};
use crate::sim_driver::LocalPlayer;

/// `factions/gdo/structures/deployment_center.md > AwaitingPlacement`: the placement keys, which the input layer fires
/// in place of the command slots R and F while a building is placed ([`report_placing`]), the editor's own
/// (`InputAction::is_placement`, `Turn::of_action`). A Warp In's ghost turns about its Beacon's centre; a Deploy's
/// Beacon doesn't turn (`Placing::turned`).
pub(in crate::command_ui) fn turn_ghost(actions: Res<ActionState>, mut control: LocalControl) {
    let Some(placing) = control.state().interface.placing() else {
        return;
    };
    let turned = actions
        .pressed_actions()
        .filter_map(Turn::of_action)
        .fold(placing, Placing::turned);
    if turned != placing {
        control.update(|state| state.interface = InterfaceState::AwaitingPlacement(turned));
    }
}

/// `systems/controls/interface.md > AwaitingTarget > Shift while placing` (`systems/controls/interface.md > Exception,
/// Drones`): once a Shift-click has sent a Drone of the group to deploy and placement stayed for the next one
/// (`Builder::Drones::queued`), or queued the Recruits' Build and placement stayed for their next building
/// (`Builder::Recruits::queued`), letting go of Shift, the Queue modifier, ends placement: back to DefaultState. Before
/// the first Shift-click, letting go of it changes nothing, as for a target (`super::end_queued_targeting`, the
/// design's proposed default). It runs before the other input systems, as that one does, so that a command key pressed
/// as Shift is let go starts anew.
pub(in crate::command_ui) fn end_queued_placement(actions: Res<ActionState>, mut control: LocalControl) {
    let queued = control.state().interface.placing().is_some_and(|placing| {
        matches!(
            placing.builder,
            Builder::Drones { queued: true }
                | Builder::Prospectors { queued: true }
                | Builder::Recruits { queued: true }
        )
    });
    if queued && !actions.held(InputAction::Queue) {
        control.update(|state| state.interface = InterfaceState::DefaultState);
    }
}

/// `systems/controls/hud.md > AwaitingPlacement`: a left-click on the map (the Select action's click, at the point
/// where it went down) confirms the ghost, where its builder puts it ([`Builder`]), if the check the ghost shows allows
/// it now; the sim checks it again as it applies.
///
/// - **A constructor's building** (`factions/gdo/structures/deployment_center.md >
///   ObjectInterfaceState[DeploymentCenter] > AwaitingPlacement`): the ghost under the click
///   ([`Placing::origin_under`]), if `Sim::placement_check` allows it: one `ConstructionCommand::Place` to the one
///   constructor, and back to DefaultState (`SimEvent::PlacementRefused` when the sim refuses it as it applies,
///   `super::feedback`). Shift (`systems/controls/interface.md > AwaitingTarget > Shift while placing`): a GDO
///   constructor has one building ready at a time, so a Shift-click ends placement as a plain one does.
/// - **A Beacon's Warp In** (`factions/colonists/economy.md > Warp In > Warp In Command`): wherever the click is, the
///   ghost standing on the Beacon, if `Sim::warp_in_check` allows it: one `ConstructionCommand::WarpIn` to the Beacon,
///   and back to DefaultState. The bank pays as it is given: a Warp In the gate refuses (too few Space Crystals since
///   its entry was pressed) sends nothing, says why ([`CommandRefused`]) and placement goes on.
/// - **The Drones' Beacon** (`factions/colonists/units/drone.md > Drone ObjectInterfaceState > W: Deploy`;
///   `systems/controls/selection.md > SelectionGroup > Groupable workers used up by a build`): the ghost under the
///   click, if `Sim::deploy_check` allows it for the Drone the click goes to ([`deploy_recipient`]): a plain click to
///   the first Drone of the group, replacing its orders, and back to DefaultState; a Shift-click to the first one with
///   no Deploy yet, queued, and placement stays while another Drone of the group has none
///   (`systems/controls/interface.md > AwaitingTarget > Shift while placing > Exception, Drones`), until Shift is let
///   go ([`end_queued_placement`]). **Reading**: a Shift-click while every Drone of the group has a Deploy already
///   sends nothing and ends placement.
/// - **An Agent's building** (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState > W: Build Tunnel`): the
///   ghost under the click, if `Sim::build_check` allows it: one `OrderKind::Build` to the Agent placing, queued with
///   Shift (`systems/controls/interface.md > AwaitingTarget > Shift while placing`, and placement ends like a plain
///   click's; Tab and W again place with the next Agent), and back to DefaultState. It is paid as it is given: a Build
///   the gate refuses (too few Supplies since W was pressed, the Agent building already) sends nothing, says why
///   ([`CommandRefused`]) and placement goes on, as a Warp In's.
/// - **A Tunnel's expansion** (`factions/syndicate/tunnel_menus.md > AwaitingPlacement (Expansion)`): the ghost held
///   within the Tunnel Area ([`Placing::origin`]), if `Sim::expansion_check` allows it, as far as the player knows: one
///   `TunnelCommand::Expand` to the Tunnel, and back to DefaultState. Shift changes nothing: a Tunnel performs one
///   operation at a time, with no queue (`factions/syndicate/tunnel_menus.md > Expansions under construction`), so, as
///   a GDO constructor's, a Shift-click places it and ends placement (`systems/controls/interface.md > AwaitingTarget >
///   Shift while placing`). It is paid as it is given: an Expand the gate refuses (too few Space Crystals since its
///   entry was pressed) sends nothing, says why ([`CommandRefused`]) and placement goes on; one the truth refuses as an
///   invalid click.
/// - **The Recruits' building**: the ghost under the click, if their group's check allows it
///   (`crate::placement::ghost::recruits_check`, the ghost's own): one `OrderKind::Build` to every Recruit of the
///   ActiveGroup (`recipients`), paid once as it is given, the gate refusing one the bank can't pay (said as a Warp
///   In's, [`CommandRefused`]). A plain click returns to DefaultState; a Shift-click queues it and placement stays
///   while Shift is held (`systems/controls/interface.md > AwaitingTarget > Shift while placing`), until it is let go
///   ([`end_queued_placement`]).
///
/// An invalid click sends nothing and placement goes on, with a short message ([`InvalidPlacement`]; placeholder: the
/// design gives feedback for invalid target clicks, `systems/controls/interface.md > AwaitingTarget > Invalid target
/// clicks`, and is silent for placement). Nothing while the selection isn't commandable (a defeated player's, or
/// anyone's once the game is over), and placement then ends ([`super::validate_interface`]).
pub(in crate::command_ui) fn place_on_click(
    mut clicks: MessageReader<MapClick>,
    bindings: Res<Bindings>,
    mut control: LocalControl,
    mut outbox: OrderOutbox,
    mut invalid: MessageWriter<InvalidPlacement>,
    mut refused: MessageWriter<CommandRefused>,
) {
    let clicks: Vec<MapClick> = clicks
        .read()
        .filter(|click| click.action == InputAction::Select)
        .copied()
        .collect();
    for click in clicks {
        let state = control.state();
        let player = control.player();
        let Some(placing) = state.interface.placing() else {
            return;
        };
        if !commandable(control.sim(), player, &state.selection) {
            return;
        }
        let tick = control.sim().tick();
        match placing.builder {
            Builder::Constructor(constructor) => {
                let Some(origin) = placing.origin_under(click.ground) else {
                    continue;
                };
                let check = control
                    .sim()
                    .placement_check(player, placing.kind, origin, placing.orientation);
                let place = ConstructionCommand::Place {
                    origin,
                    orientation: placing.orientation,
                };
                if check.is_valid() && outbox.construct(player, vec![constructor], place) {
                    control.update(|state| state.interface = InterfaceState::DefaultState);
                } else {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                }
            }
            Builder::Beacon(beacon) => {
                let Some(check) = control.sim().warp_in_check(beacon, placing.kind, placing.orientation) else {
                    continue;
                };
                if !check.is_valid() {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let warp_in = ConstructionCommand::WarpIn {
                    kind: placing.kind,
                    orientation: placing.orientation,
                };
                match outbox.try_construct(player, vec![beacon], warp_in) {
                    Ok(()) => control.update(|state| state.interface = InterfaceState::DefaultState),
                    Err(reject) => {
                        let why = WhyUnavailable::Refused(reject);
                        refused.write(CommandRefused { why, tick });
                    }
                }
            }
            Builder::Drones { .. } => {
                let Some(origin) = placing.origin_under(click.ground) else {
                    continue;
                };
                let queue = bindings.holds(InputAction::Queue, click.modifiers);
                let Some(drone) = deploy_recipient(&state.selection, queue, &outbox.deploying(player)) else {
                    control.update(|state| state.interface = InterfaceState::DefaultState);
                    continue;
                };
                let Some(check) = control.sim().deploy_check(drone, origin, queue) else {
                    continue;
                };
                if !check.is_valid() || !outbox.give(player, vec![drone], OrderKind::Deploy { origin }, queue) {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let next = deploy_recipient(&state.selection, true, &outbox.deploying(player))
                    .filter(|_| queue)
                    .map_or(InterfaceState::DefaultState, |_| {
                        let builder = Builder::Drones { queued: true };
                        InterfaceState::AwaitingPlacement(Placing { builder, ..placing })
                    });
                control.update(|state| state.interface = next);
            }
            Builder::Prospectors { .. } => {
                let Some(origin) = placing.origin_under(click.ground) else {
                    continue;
                };
                let into = placing.kind;
                let queue = bindings.holds(InputAction::Queue, click.modifiers);
                let deploying = outbox.deploying(player);
                let Some(unit) = deploy_at_recipient(&state.selection, into, queue, &deploying) else {
                    control.update(|state| state.interface = InterfaceState::DefaultState);
                    continue;
                };
                let orientation = placing.orientation;
                let Some(check) = control
                    .sim()
                    .vehicle_deploy_check(unit, into, (origin, orientation), queue)
                else {
                    continue;
                };
                let order = OrderKind::VehicleDeployAt {
                    into,
                    origin,
                    orientation,
                };
                if !check.is_valid() || !outbox.give(player, vec![unit], order, queue) {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let next = deploy_at_recipient(&state.selection, into, true, &outbox.deploying(player))
                    .filter(|_| queue)
                    .map_or(InterfaceState::DefaultState, |_| {
                        let builder = Builder::Prospectors { queued: true };
                        InterfaceState::AwaitingPlacement(Placing { builder, ..placing })
                    });
                control.update(|state| state.interface = next);
            }
            Builder::Agent(agent) => {
                let Some(origin) = placing.origin_under(click.ground) else {
                    continue;
                };
                let queue = bindings.holds(InputAction::Queue, click.modifiers);
                let (kind, orientation) = (placing.kind, placing.orientation);
                let Some(check) = control.sim().build_check(agent, kind, origin, orientation, queue) else {
                    continue;
                };
                if !check.is_valid() {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let build = OrderKind::Build {
                    kind,
                    origin,
                    orientation,
                };
                match outbox.try_give(player, vec![agent], build, queue) {
                    Ok(()) => control.update(|state| state.interface = InterfaceState::DefaultState),
                    Err(Reject::Unplaceable(problem)) => {
                        let problem = Some(problem);
                        invalid.write(InvalidPlacement { problem, tick });
                    }
                    Err(reject) => {
                        let why = WhyUnavailable::Refused(reject);
                        refused.write(CommandRefused { why, tick });
                    }
                }
            }
            Builder::Tunnel(tunnel) => {
                let Some(origin) = placing.origin(control.sim(), Some(click.ground)) else {
                    continue;
                };
                let (kind, orientation) = (placing.kind, placing.orientation);
                let Some(check) = control.sim().expansion_check(tunnel, kind, origin, orientation) else {
                    continue;
                };
                if !check.is_valid() {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let expand = TunnelCommand::Expand {
                    kind,
                    origin,
                    orientation,
                };
                match outbox.try_tunnel(player, tunnel, expand) {
                    Ok(()) => control.update(|state| state.interface = InterfaceState::DefaultState),
                    Err(Reject::Unplaceable(problem)) => {
                        let problem = Some(problem);
                        invalid.write(InvalidPlacement { problem, tick });
                    }
                    Err(reject) => {
                        let why = WhyUnavailable::Refused(reject);
                        refused.write(CommandRefused { why, tick });
                    }
                }
            }
            Builder::Recruits { .. } => {
                let Some(origin) = placing.origin_under(click.ground) else {
                    continue;
                };
                let queue = bindings.holds(InputAction::Queue, click.modifiers);
                let recruits = recipients(&state.selection, placing.command());
                let (kind, orientation) = (placing.kind, placing.orientation);
                let Some(check) = recruits_check(control.sim(), &recruits, kind, origin, orientation, queue) else {
                    continue;
                };
                if !check.is_valid() {
                    let problem = check.first_problem();
                    invalid.write(InvalidPlacement { problem, tick });
                    continue;
                }
                let build = OrderKind::Build {
                    kind,
                    origin,
                    orientation,
                };
                match outbox.try_give(player, recruits, build, queue) {
                    Ok(()) if queue => {
                        let builder = Builder::Recruits { queued: true };
                        let next = InterfaceState::AwaitingPlacement(Placing { builder, ..placing });
                        control.update(|state| state.interface = next);
                    }
                    Ok(()) => control.update(|state| state.interface = InterfaceState::DefaultState),
                    Err(Reject::Unplaceable(problem)) => {
                        let problem = Some(problem);
                        invalid.write(InvalidPlacement { problem, tick });
                    }
                    Err(reject) => {
                        let why = WhyUnavailable::Refused(reject);
                        refused.write(CommandRefused { why, tick });
                    }
                }
            }
        }
    }
}

/// Tells the input layer whether the local player places a building (`crate::input::Placing`), so that from the next
/// frame's input on R, Shift+R, F and Shift+F are the placement keys, which turn the ghost, instead of the command
/// slots R and F, as they turn the editor's structures. In the game modes only: the editor reports its own placements
/// (`crate::editor::input::report_placing`). Every other state ends it, so the keys never outlive the placement: it
/// runs even while the command input doesn't (once the game is over, for a defeated player, during a playback), when
/// the placement ends ([`super::validate_interface`]).
pub(in crate::command_ui) fn report_placing(
    mode: Res<ClientMode>,
    player: Res<LocalPlayer>,
    states: Res<ControlStates>,
    mut placing: ResMut<input::Placing>,
) {
    if mode.is_game() {
        placing.set_if_neq(input::Placing(states.of(player.0).interface.placing().is_some()));
    }
}
