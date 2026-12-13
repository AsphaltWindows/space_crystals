//! The command panel's systems (`super`): the ObjectInterfaceState validated every frame, Esc, and the command slots
//! pressed by hotkey or by a click on their button.

use bevy::prelude::*;
use sc_sim::OrderKind;
use sc_sim::construction::site::shares_builds;

use super::OrderOutbox;
use crate::ClientMode;
use crate::command_ui::CommandRefused;
use crate::command_ui::interface::{
    Conditions, InterfaceState, PanelCommand, Placing, SlotPress, commandable, panel, press, press_queued, recipients,
    still_valid,
};
use crate::hud::layout::CommandGrid;
use crate::input::{ActionState, CommandSlot, InputAction};
use crate::platform::SurfaceSize;
use crate::selection::LocalControl;

/// `systems/controls/interface.md > ObjectInterfaceState`: an AwaitingTarget whose command the ActiveGroup no longer
/// offers, a build menu whose ActiveGroup is no Deployment Center or Beacon, an AwaitingPlacement whose constructor no
/// longer holds the building ready, whose ActiveGroup is no longer Drones or the Beacon, or one under deployment, or
/// any of them whose selection is no longer commandable (no longer all the player's, or the game is over), goes back to
/// DefaultState. A selected unit that died has already left the selection (`crate::selection`), and with the
/// ActiveGroup left the target is still awaited.
pub(in crate::command_ui) fn validate_interface(mut control: LocalControl) {
    let state = control.state();
    if state.interface == InterfaceState::DefaultState {
        return;
    }
    let commandable = commandable(control.sim(), control.player(), &state.selection);
    let conditions = Conditions::of(control.sim(), control.player(), &state.selection);
    if !still_valid(state.interface, &state.selection, commandable, &conditions) {
        control.update(|state| state.interface = InterfaceState::DefaultState);
    }
}

/// `systems/controls/interface.md > AwaitingTarget`; in the other multi-stage states Esc goes back one state
/// (`InterfaceState::back`): from AwaitingPlacement to the Deployment Center's build menu, the Beacon's Warp In menu,
/// or the Extraction Facility's or the Drones' DefaultState, from a build menu to DefaultState. Esc is the Cancel
/// action; right-click is [`super::right_click_orders`] (straight to DefaultState from a target or a placement, the
/// normal right-click in a menu), Back (Z) [`press_command_slots`].
pub(in crate::command_ui) fn cancel_on_escape(actions: Res<ActionState>, mut control: LocalControl) {
    let state = control.state();
    if actions.just_pressed(InputAction::Cancel) && state.interface != InterfaceState::DefaultState {
        let back = state.interface.back(&state.selection);
        control.update(|state| state.interface = back);
    }
}

/// `systems/controls/interface.md > DefaultState`: a command hotkey (`InputAction::CommandSlot`) or a click on a panel
/// button (a press of the Select action over the button, found by the panel's geometry like the SelectionPanel's
/// portraits) enters AwaitingTarget for a command that needs a target, or issues an immediate one: a common command to
/// the whole selection, a group command to the ActiveGroup (`systems/controls/interface.md > CommandPanel`), a Train or
/// a Cancel Production to every producer among them as one command. A mode toggle (Raise and Lower Shield, Convert)
/// switches the type of the units it goes to at the press, and their merged group becomes the ActiveGroup, so that the
/// next press, the next frame or even before the sim's next tick, reaches them all. A constructor's enter its build
/// menu (`InterfaceState::BuildMenu`) or the placement of its building ready to place
/// (`InterfaceState::AwaitingPlacement`; from the Deployment Center's E: Place, a placement that Escape leaves for
/// DefaultState: `Placing::shortcut`), or give its one constructor a construction command and return to DefaultState. A
/// Beacon's enter its Warp In menus and a Warp In's placement on it (`factions/colonists/economy.md > Beacon > Beacon
/// ObjectInterfaceState`: the Beacon Tabbed to), the Drones' W the placement of a Beacon, an Egress Node's F selects
/// its returning Drones instead (`factions/colonists/economy.md > Egress Node > Egress Node ObjectInterfaceState`), and
/// the X of whatever transforms cancels it. A Tunnel's E opens its EjectMenu, whose tiles each send the Tunnel an
/// Eject, the menu staying open (`factions/syndicate/tunnel_menus.md > EjectMenu`); its W opens its ExpandMenu, whose
/// entries enter their placement in the Tunnel Area, and its X cancels its operation
/// (`factions/syndicate/tunnel_menus.md > ExpandMenu`). A pool building's Q, W, E and R open their KindMenus, whose
/// entries train or release at once, the menu staying open, and its A ejects; an Altar's tiles open its AugmentMenus,
/// whose entries augment or release at once, the menu staying open. A Prayer-mobile's R and F cast at once, from where
/// it stands. Back (Z) returns to the previous state. While a target is awaited or a building placed the other commands
/// are unavailable, and so is a production or construction command the gate would refuse: [`press`] finds nothing to do
/// for them, and a greyed-out button says why it is ([`CommandRefused`]); with Shift held, a queueable command greyed
/// only by its cooldown or energy is queued all the same, judged at its turn ([`press_queued`]). Nothing while the selection isn't commandable
/// (a defeated player's, or anyone's once the game is over).
pub(in crate::command_ui) fn press_command_slots(
    actions: Res<ActionState>,
    mode: Res<ClientMode>,
    size: Res<SurfaceSize>,
    mut control: LocalControl,
    mut outbox: OrderOutbox,
    mut refused: MessageWriter<CommandRefused>,
) {
    let mut slots: Vec<CommandSlot> = actions
        .pressed_actions()
        .filter_map(|action| match action {
            InputAction::CommandSlot(slot) => Some(slot),
            _ => None,
        })
        .collect();
    if mode.is_game()
        && actions.just_pressed(InputAction::Select)
        && actions.pointer().over_ui
        && let Some(slot) = actions
            .cursor()
            .and_then(|cursor| CommandGrid::on(size.logical()).slot_at(cursor))
    {
        slots.push(slot);
    }
    let queue = actions.held(InputAction::Queue);
    for slot in slots {
        let state = control.state();
        let player = control.player();
        if !commandable(control.sim(), player, &state.selection) {
            return;
        }
        let conditions = Conditions::of(control.sim(), player, &state.selection);
        let shown = panel(&state.selection, state.interface, &conditions);
        let pressed = if queue {
            press_queued(&shown, slot)
        } else {
            press(&shown, slot)
        };
        match pressed {
            SlotPress::AwaitTarget(command) => {
                control.update(|state| state.interface = InterfaceState::awaiting(command));
            }
            SlotPress::Issue(command, kind) => {
                let units = recipients(&state.selection, command);
                outbox.give(player, units, kind, queue);
            }
            SlotPress::UseAbility(command, ability) => {
                let units = recipients(&state.selection, command);
                if let Some(kind) = command.queued_form(ability).filter(|_| queue) {
                    outbox.give(player, units, kind, true);
                } else if outbox.use_ability(player, units.clone(), ability) {
                    control.update(|state| state.toggle(&units, ability));
                }
            }
            SlotPress::Cast(command, ability) => {
                // From where the one Prayer-mobile of the ActiveGroup (Ungroupable) stands: the sim takes the
                // area from it, the point names nothing (`sc_sim::Sim::check_cast`).
                let casters = recipients(&state.selection, command);
                let at = casters.first().and_then(|&id| control.sim().object(id)).map(|o| o.pos);
                // Shift queues it as a step, cast where the Prayer-mobile stands at its turn
                // (`systems/mechanics/energy_and_effects.md > Queueing`).
                match at {
                    Some(at) if queue && command.queues() => {
                        outbox.give(player, casters, OrderKind::CastToward { ability, at }, true);
                    }
                    Some(at) => {
                        outbox.cast(player, casters, ability, at);
                    }
                    None => {}
                }
            }
            SlotPress::Produce(command, production) => {
                let producers = recipients(&state.selection, command);
                outbox.produce(player, producers, production);
            }
            SlotPress::Construct(command, construction) => {
                let constructors = recipients(&state.selection, command);
                if outbox.construct(player, constructors, construction) {
                    control.update(|state| state.interface = InterfaceState::DefaultState);
                }
            }
            SlotPress::OpenMenu(menu) => {
                control.update(|state| state.interface = InterfaceState::BuildMenu(menu));
            }
            SlotPress::AwaitPlacement(kind) => {
                // The constructor of the ActiveGroup, which holds the building ready: its one Deployment Center or
                // Extraction Facility (Ungroupable), or the first of its Defense Systems (Groupable), whose
                // construction the panel shows (`templates::gdo::defense_system`).
                if let Some(&constructor) = recipients(&state.selection, PanelCommand::PlaceReady(kind)).first() {
                    let placing = Placing::new(constructor, kind);
                    control.update(|state| state.interface = InterfaceState::AwaitingPlacement(placing));
                }
            }
            SlotPress::AwaitShortcutPlacement(kind) => {
                if let [constructor] = recipients(&state.selection, PanelCommand::Place(kind))[..] {
                    let placing = Placing::by_shortcut(constructor, kind);
                    control.update(|state| state.interface = InterfaceState::AwaitingPlacement(placing));
                }
            }
            SlotPress::AwaitWarpIn(kind) => {
                // The one Beacon of the ActiveGroup (Ungroupable), the one Tabbed to.
                if let [beacon] = recipients(&state.selection, PanelCommand::WarpIn(kind))[..] {
                    let placing = Placing::warp_in(beacon, kind);
                    control.update(|state| state.interface = InterfaceState::AwaitingPlacement(placing));
                }
            }
            SlotPress::AwaitDeploy => {
                control.update(|state| state.interface = InterfaceState::AwaitingPlacement(Placing::deploy()));
            }
            SlotPress::AwaitDeployAt(into) => {
                control.update(|state| state.interface = InterfaceState::AwaitingPlacement(Placing::deploy_at(into)));
            }
            SlotPress::AwaitBuild(kind) => {
                let builders = recipients(&state.selection, PanelCommand::Build(kind));
                let shared = (state.selection.active_group()).is_some_and(|group| shares_builds(group.kind()));
                let placing = match builders[..] {
                    // The Recruits of the ActiveGroup (Groupable: every selected Recruit), who build it
                    // together (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`).
                    [_, ..] if shared => Some(Placing::recruits(kind)),
                    // The one Agent of the ActiveGroup (Ungroupable), the one Tabbed to.
                    [agent] => Some(Placing::build(agent, kind)),
                    _ => None,
                };
                if let Some(placing) = placing {
                    control.update(|state| state.interface = InterfaceState::AwaitingPlacement(placing));
                }
            }
            SlotPress::OpenEjectMenu => {
                control.update(|state| state.interface = InterfaceState::EjectMenu);
            }
            SlotPress::OpenExpandMenu => {
                control.update(|state| state.interface = InterfaceState::ExpandMenu);
            }
            SlotPress::AwaitExpansion(kind) => {
                // The one Tunnel of the ActiveGroup (Ungroupable), the one Tabbed to.
                if let [tunnel] = recipients(&state.selection, PanelCommand::Expand(kind))[..] {
                    let placing = Placing::expansion(tunnel, kind);
                    control.update(|state| state.interface = InterfaceState::AwaitingPlacement(placing));
                }
            }
            SlotPress::Tunnel(command, tunnel) => {
                let tunnels = recipients(&state.selection, command);
                outbox.tunnel(player, tunnels, tunnel);
            }
            SlotPress::OpenKindMenu(kind) => {
                control.update(|state| state.interface = InterfaceState::KindMenu(kind));
            }
            SlotPress::OpenAugmentMenu(unit) => {
                control.update(|state| state.interface = InterfaceState::AugmentMenu(unit));
            }
            SlotPress::OpenAugmentStateMenu(unit, kind) => {
                control.update(|state| state.interface = InterfaceState::AugmentStateMenu(unit, kind));
            }
            SlotPress::Upgrade(command, upgrade) => {
                let buildings = recipients(&state.selection, command);
                outbox.upgrade(player, buildings, upgrade);
            }
            SlotPress::Hold(command, holding) => {
                let buildings = recipients(&state.selection, command);
                outbox.hold(player, buildings, holding);
            }
            SlotPress::SelectReturningDrones => {
                let objects = control.objects();
                let drones = conditions.returning().to_vec();
                control.update(|state| state.replace_selection(drones, &objects));
            }
            SlotPress::Back => {
                let back = state.interface.back(&state.selection);
                control.update(|state| state.interface = back);
            }
            SlotPress::Nothing => {
                if let Some(why) = shown.get(slot).and_then(|shown| shown.why) {
                    let tick = control.sim().tick();
                    refused.write(CommandRefused { why, tick });
                }
            }
        }
    }
}
