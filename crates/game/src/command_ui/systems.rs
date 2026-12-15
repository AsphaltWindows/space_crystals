//! The command flow's systems: the frame's input (`docs/architecture/client-architecture-input-and-selection.md >
//! Client architecture > Input`) changes the local player's ObjectInterfaceState and gives orders, by the rules of
//! [`super::interface`] and [`super::resolution`].
//!
//! Orders go to the sim as `Command::Order` in `PendingCommands`, named for the local player's own units only, and only
//! when the sim would take them now (`Sim::validate`); each one given is also an [`OrderIssued`] message, for the
//! indicators. A click whose units get different orders gives one order per distinct order
//! ([`super::resolution::group_orders`]). A command issued with the Queue modifier held (Shift) is queued
//! (`systems/controls/commands.md > Unit Command`), else it replaces the units' orders. Abilities (the Riot Shield,
//! Convert) go as `Command::Ability`, at once and never queued. A producer's commands
//! (`factions/gdo/structures/barracks.md > ObjectInterfaceState[Barracks]`) go as one `Command::Production` to all the
//! producers they are issued to, also never queued: Train and Cancel Production at once, the rally point on a
//! right-click or a click while Set Rally Point awaits its target. The sim decides which producers a Train reaches; the
//! client sends it to all of them (no smart-casting). A constructor's commands
//! (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`, `factions/gdo/economy.md >
//! ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`) go as `Command::Construction` to the one constructor
//! of the ActiveGroup, never queued: Construct and the Cancels at once, Place on a left-click in AwaitingPlacement,
//! only where the placement check allows it now. A Beacon's Warp In goes the same way to the Beacon, a transforming
//! object's Cancel to the ActiveGroup, and a Deploy as an order to one Drone of the ActiveGroup.
//!
//! The systems are split by what they handle: the panel's ([`panel`](mod@panel): the state validated, Esc, the command
//! slots), AwaitingPlacement's ([`placing`]), and here the targeting clicks and the right-click. All of them give their
//! orders through the [`outbox`].

mod outbox;
mod panel;
mod placing;

use bevy::prelude::*;
use sc_sim::defs::AbilityArea;
use sc_sim::{Ability, ObjectId, OrderKind, ProductionCommand, Reject, Target};

use super::interface::{InterfaceState, Modes, PanelCommand, WhyUnavailable, commandable, recipients};
use super::resolution::{
    MapTarget, Resolved, capabilities, cast_on_target, object_right_click, relay_reach, target_orders,
    target_resolution, thrust_aim,
};
use super::{CommandRefused, InvalidTarget};
use crate::camera::map_extent_su;
use crate::hud::minimap::raster::dot_at;
use crate::hud::minimap::{MinimapFrame, MinimapPointer, pick_unit};
use crate::input::{ActionState, Bindings, InputAction, MapClick, Modifiers};
use crate::platform::SurfaceSize;
use crate::selection::LocalControl;
use crate::tuning::ClientTuning;

use outbox::OrderOutbox;
pub(super) use panel::{cancel_on_escape, press_command_slots, validate_interface};
pub(super) use placing::{end_queued_placement, place_on_click, report_placing, turn_ghost};

/// `systems/controls/interface.md > AwaitingTarget > Dragging while targeting`. The target found under a press of the
/// Select action that went down on the map while a target was awaited, as the frame of the press drew the objects; its
/// click, at the release, uses it. Cleared when the press ends or targeting does.
#[derive(Resource, Default, Debug)]
pub(super) struct TargetPress(Option<PressedTarget>);

/// Where a press of the Select action went down: on the map (`Pointer::press`), or on the minimap
/// (`crate::hud::minimap::MinimapPointer::press`), whose clicks are on the ground alone.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum PressedOn {
    Map,
    Minimap,
}

/// A press of the Select action that ended this frame, on the map or on the minimap: where it went down and how far
/// it moved.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Released {
    on: PressedOn,
    screen: Vec2,
    moved: f32,
}

impl Released {
    /// The press that ended this frame, on the map or on the minimap: a Select press either way.
    fn of(actions: &ActionState, minimap: &MinimapPointer) -> Option<Self> {
        let map = actions.pointer().released.filter(|r| r.action == InputAction::Select);
        let map = map.map(|r| (PressedOn::Map, r.screen, r.moved));
        let minimap = minimap.released.map(|r| (PressedOn::Minimap, r.screen, r.moved));
        map.or(minimap).map(|(on, screen, moved)| Self { on, screen, moved })
    }
}

/// What was under a press while a target was awaited ([`TargetPress`]).
#[derive(Copy, Clone, Debug, PartialEq)]
struct PressedTarget {
    /// The command awaiting its target as the button went down.
    pending: PanelCommand,
    /// Where it went down: on the map or on the minimap, at this point (logical pixels), the press's own.
    on: PressedOn,
    screen: Vec2,
    target: MapTarget,
    /// The Queue modifier (Shift) was held as the button went down: a Shift-click, which queues its order and keeps
    /// the target awaited. Taken at the press, where the click counts, like a
    /// right-click's: a Shift let go just before the button still queues (placeholder: the design doesn't say when
    /// Shift counts).
    queue: bool,
}

impl PressedTarget {
    /// Whether `released`, the press that ended this frame, is this one, and a click: it moved no further than
    /// `allowance` (`InputTuning::targeting_click_allowance_px`). A drag beyond it does nothing.
    fn clicked(&self, released: Released, allowance: f32) -> bool {
        released.on == self.on && released.screen == self.screen && released.moved <= allowance
    }
}

/// `systems/controls/interface.md > AwaitingTarget > Shift while targeting`: once a
/// Shift-click has queued the command (`InterfaceState::AwaitingTarget::queued`), letting go of Shift, the Queue
/// modifier, ends targeting: back to DefaultState. A targeting press still held goes first: its click counts at its
/// release, a Shift-click if Shift was held as the button went down ([`TargetPress`]), and targeting ends after it.
/// Before the first queued click, letting go of Shift changes nothing (the design's TBD, its proposed default:
/// targeting simply continues). It runs before the other input systems, so that a command key pressed as Shift is let
/// go starts a new targeting.
pub(super) fn end_queued_targeting(actions: Res<ActionState>, pressed: Res<TargetPress>, mut control: LocalControl) {
    let queued = matches!(
        control.state().interface,
        InterfaceState::AwaitingTarget { queued: true, .. }
    );
    if queued && !actions.held(InputAction::Queue) && pressed.0.is_none() {
        control.update(|state| state.interface = InterfaceState::DefaultState);
    }
}

/// `systems/controls/interface.md > AwaitingTarget`: a left-click on the map (a press and release of the Select action)
/// on a valid target gives the PendingCommand's order for what is under it ([`target_order`]) to the command's
/// recipients ([`recipients`]: the Selection, the ActiveGroup, or every
/// selected unit for an Attack), each as [`target_orders`] has it: a unit that can't attack moves to the object of an
/// explicit Attack, and so does one whose weapon can't hit it. A plain click then returns to DefaultState. A
/// Shift-click queues the order and keeps the target awaited, marked queued, until Shift is let go
/// ([`end_queued_targeting`]); each one appends one order to each unit's queue.
///
/// - **The press point**: the target is what was under the cursor when the button went down, as that frame drew it
///   ([`TargetPress`]), even if the cursor drifted or the target moved before the release.
/// - **The click allowance**: the press is a click if it moved no further than
///   `InputTuning::targeting_click_allowance_px` before its release (`Pointer::released`), more than the normal drag
///   threshold. A press that moved further is a drag and does nothing, and so does a press that went down before the
///   target was awaited.
/// - **An invalid target**: a click that gives nothing, on a target the command can't use (the Inactive pointer), is
///   ignored and the target is still awaited, with Shift too; an [`InvalidTarget`] message tells the player
///   (`super::feedback`).
/// - **A refused click**: a click on a target the command can use that the sim refuses for a reason that is not the
///   target's is ignored too, and the target is still awaited; a [`CommandRefused`] message names the reason
///   (`systems/controls/interface.md > Pressing an unavailable command`). A targeted unit cast's click gives one, and
///   so does an area cast's or a Phase Anchor's refused for its caster's cooldown or energy (`judged`), and an order's,
///   or a queued cast's, refused for its recipients all in stasis (`systems/mechanics/stasis.md > Rules`;
///   `in_stasis`).
/// - **Set Rally Point** (`factions/gdo/structures/barracks.md`): the rally point goes to the command's recipients,
///   every selected producer of the ActiveGroup, as one `Command::Production`; a click on the producer itself clears
///   its rally point. A rally point isn't queued, so a Shift-click sets it and ends the targeting like a plain click
///   ([`PanelCommand::queues`], a placeholder reading).
/// - **Set Drop-off** (`factions/colonists/units/drone.md > Drone ObjectInterfaceState > S: Set Drop-off Location`): a
///   click on an own Egress Node makes it the AssignedDropOff of every selected Drone, as one `Command::Ability`, and
///   returns to DefaultState; a Shift-click too, like a rally point's. Their orders go on
///   (`sc_sim::Ability::SetDropOff`). Anything else is an invalid target.
/// - **A Shrine's cast**: a click on a point the player sees now casts the ability there from the one Shrine of the
///   ActiveGroup, as one `Command::Cast`, and returns to DefaultState; a Shift-click too, like a rally point's
///   (`PanelCommand::queues`). A point out of vision is an invalid target.
/// - **A targeted unit cast** (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`): a click
///   on an object casts on it at once, as one `Command::Ability` (`sc_sim::Ability::CastOn`), from one of the
///   recipients, which the gate picks; a Shift-click queues it, as one `Command::Order` (`OrderKind::CastOn`), judged
///   without the energy (`systems/mechanics/energy_and_effects.md > Queueing`), if its def lets it be queued
///   (`PanelCommand::queues`), and casts at once like a plain click otherwise (a Psion's Disable). A target the gate refuses
///   (`Reject::InvalidCastTarget`: the caster itself, an enemy, a unit in a delay or the effect doesn't take) and the
///   ground are invalid targets; too little energy for the target is a refused click.
/// - **On the minimap**: a press that goes down on the minimap is a targeting click on the ground point it shows there
///   (`MapTarget::on_ground`: the designer's placeholder, ground only), by the same rules; for a targeted unit cast, on
///   the unit it picks there ([`minimap_pick`]). The command flow takes it, so that it moves no camera
///   (`crate::hud::minimap::MinimapPress::targets`).
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
pub(super) fn click_targets(
    actions: Res<ActionState>,
    tuning: Res<ClientTuning>,
    size: Res<SurfaceSize>,
    mut minimap: ResMut<MinimapPointer>,
    mut pressed: ResMut<TargetPress>,
    mut control: LocalControl,
    mut outbox: OrderOutbox,
    mut invalid: MessageWriter<InvalidTarget>,
    mut refused: MessageWriter<CommandRefused>,
) {
    let awaited = control.state().interface.pending();
    if let Some(pending) = awaited
        && actions.just_pressed(InputAction::Select)
    {
        let (sim, player) = (control.sim(), control.player());
        let on_map = actions.pointer().press.filter(|p| p.action == InputAction::Select);
        let press = if let Some(press) = on_map {
            let target = MapTarget::at(sim, player, &control.objects(), press.view, press.ground);
            Some((PressedOn::Map, press.screen, target))
        } else if let Some(press) = minimap.press.as_mut() {
            press.targets = true;
            let target = match pending {
                PanelCommand::CastOn(_) => minimap_pick(&control, *size, press.ground),
                _ => MapTarget::on_ground(sim, player, press.ground),
            };
            Some((PressedOn::Minimap, press.screen, target))
        } else {
            None
        };
        if let Some((on, screen, target)) = press {
            pressed.0 = Some(PressedTarget {
                pending,
                on,
                screen,
                target,
                queue: actions.held(InputAction::Queue),
            });
        }
    }
    if let Some(released) = Released::of(&actions, &minimap)
        && let Some(click) = pressed
            .0
            .take()
            .filter(|p| awaited == Some(p.pending) && p.clicked(released, tuning.input.targeting_click_allowance_px))
    {
        let (pending, tick) = (click.pending, control.sim().tick());
        match give_targeted(&control, &mut outbox, click) {
            Clicked::Invalid => {
                invalid.write(InvalidTarget { command: pending, tick });
            }
            Clicked::Refused(reject) => {
                let why = WhyUnavailable::Refused(reject);
                refused.write(CommandRefused { why, tick });
            }
            Clicked::Given if click.queue && pending.queues() => {
                control.update(|state| state.interface = InterfaceState::AwaitingTarget { pending, queued: true });
            }
            Clicked::Given => control.update(|state| state.interface = InterfaceState::DefaultState),
        }
    }
    if awaited.is_none() || (actions.pointer().press.is_none() && minimap.press.is_none()) {
        pressed.0 = None;
    }
}

/// What a press at the ground point `ground` on the minimap is on while a targeted unit cast awaits its target
/// (`systems/controls/hud.md > Minimap > Using it`, Picking a unit on the minimap): the player's own unit
/// [`pick_unit`] picks among those the minimap draws, of those the gate would take the cast on
/// ([`cast_on_target`]), else the ground there, an invalid target.
fn minimap_pick(control: &LocalControl, size: SurfaceSize, ground: Vec2) -> MapTarget {
    let (sim, player, state) = (control.sim(), control.player(), control.state());
    let frame = MinimapFrame::on(size, map_extent_su(sim.map()));
    let units = (sim.objects())
        .filter(|object| object.owner == Some(player))
        .filter_map(|object| Some((object.id, dot_at(sim.map(), object)?)));
    let on = |id| MapTarget::on_object(sim, player, id, ground);
    let valid = |id| cast_on_target(sim, player, &state.selection, state.interface, &on(id)).is_some();
    pick_unit(&frame, ground, units, valid).map_or_else(|| MapTarget::on_ground(sim, player, ground), on)
}

/// Gives what the targeting click `click` resolves to ([`target_resolution`]) to its command's recipients: an order to
/// each unit as [`target_orders`] has it, queued if it was a Shift-click, the rally point to all the producers, the
/// ability to all the units, the cast to the Shrine, or the schedule to the Supply Towers. Whether anything was given:
/// nothing for a target the command can't use, nor for an Attack none of the recipients can carry out on its target,
/// nor when the sim would take none of it: an invalid target, or for a targeted unit cast, a refused click when the
/// gate refuses it for another reason than its target.
fn give_targeted(control: &LocalControl, outbox: &mut OrderOutbox, click: PressedTarget) -> Clicked {
    let state = control.state();
    let recipients = recipients(&state.selection, click.pending);
    let target = thrust_aim(click.pending, click.target, &recipients);
    if click.pending == PanelCommand::Relay {
        let reachable = control.sim().relay_targets(control.player(), &recipients);
        if !relay_reach(click.pending, &target, &reachable) {
            return Clicked::Invalid;
        }
    }
    let given = match target_resolution(click.pending, &target) {
        None => false,
        // A suicide charge goes to every recipient as it is, the gate judging its target: a refusal says why.
        Some(Resolved::Order(kind @ OrderKind::SuicideCharge(_))) => {
            return match outbox.try_give(control.player(), recipients, kind, click.queue) {
                Ok(()) => Clicked::Given,
                Err(reject) => Clicked::Refused(reject),
            };
        }
        Some(Resolved::Order(kind)) => {
            let modes = Modes::of(control.sim(), &state.selection);
            let units = (recipients.into_iter()).filter_map(|id| Some((id, state.selection.kind_of(id)?)));
            return match target_orders(units, &modes, kind, target.domain()) {
                Some(orders) => in_stasis(outbox.give_each(control.player(), orders, click.queue)),
                None => Clicked::Invalid,
            };
        }
        Some(Resolved::Rally(target)) => {
            outbox.produce(control.player(), recipients, ProductionCommand::SetRally(target))
        }
        Some(Resolved::Ability(ability)) => match click.pending.queued_form(ability).filter(|_| click.queue) {
            Some(kind) => return in_stasis(outbox.try_give(control.player(), recipients, kind, true)),
            None => return judged(outbox.try_use_ability(control.player(), recipients, ability)),
        },
        Some(Resolved::Cast(ability, at)) => match click.queue && click.pending.queues() {
            true => {
                // A thrown ability's queued form is the throw the gate makes of its cast (`OrderKind::ThrowGrenade`;
                // `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`).
                let queued = match ability.def().area {
                    AbilityArea::Thrown => OrderKind::ThrowGrenade { at },
                    _ => OrderKind::CastToward { ability, at },
                };
                return in_stasis(outbox.try_give(control.player(), recipients, queued, true));
            }
            false => return judged(outbox.try_cast(control.player(), recipients, ability, at)),
        },
        Some(Resolved::Schedule(station)) => outbox.schedule(control.player(), recipients, station),
        Some(Resolved::CastOn(spell, on)) => {
            let player = control.player();
            let cast = match click.queue && click.pending.queues() {
                true => outbox.try_give(player, recipients, OrderKind::CastOn { spell, target: on }, true),
                false => outbox.try_use_ability(player, recipients, Ability::CastOn { spell, target: on }),
            };
            return match cast {
                Ok(()) => Clicked::Given,
                Err(Reject::InvalidCastTarget) => Clicked::Invalid,
                Err(reject) => Clicked::Refused(reject),
            };
        }
    };
    if given { Clicked::Given } else { Clicked::Invalid }
}

/// A click's order sent, else a refusal for its recipients all in stasis said, else an invalid target.
fn in_stasis(sent: Result<(), Reject>) -> Clicked {
    match sent {
        Ok(()) => Clicked::Given,
        Err(Reject::InStasis) => Clicked::Refused(Reject::InStasis),
        Err(_) => Clicked::Invalid,
    }
}

/// What became of a click the gate judged at once: refused for its caster's cooldown or energy, the refusal names it
/// (a targeting stays while its button greys for those, `crate::command_ui::interface::still_valid`); refused for
/// anything else, the target was invalid.
fn judged(sent: Result<(), Reject>) -> Clicked {
    match sent {
        Ok(()) => Clicked::Given,
        Err(reject) if WhyUnavailable::Refused(reject).judged_at_turn() => Clicked::Refused(reject),
        Err(_) => Clicked::Invalid,
    }
}

/// What became of a targeting click ([`give_targeted`]).
enum Clicked {
    /// The command went to the sim.
    Given,
    /// An invalid target: nothing went.
    Invalid,
    /// Refused by the sim for a reason that is not the target's: nothing went.
    Refused(Reject),
}

/// `systems/controls/interface.md > RightClickResolution`: a right-click on the map (the ContextCommand action's click)
/// in DefaultState, or in a menu. Each selected object resolves it for itself ([`object_right_click`]), whichever group
/// is active: each unit gets its default command on what was clicked, as the player knows it: an object it sees or one
/// it remembers. The units that can carry out the resolved command do, the others move to the location or follow the
/// unit under the cursor, and so do the Peacekeepers (Shielded), instead of attacking an enemy: they follow a unit and
/// move to a structure (`super::resolution::unit_right_click`). A unit right-clicked among the selected ones stops, and
/// the others follow it. The orders go out grouped ([`OrderOutbox::give_each`]). The selected producers set their rally
/// point on what was clicked, as one `Command::Production` (`systems/controls/interface.md > Production Building
/// Default Right-Click`; on a producer itself, which clears its rally point), whatever the Queue modifier. Objects
/// without commands do nothing. Nothing unless the selection is all the player's (`systems/controls/interface.md >
/// CommandPanel`).
///
/// In a menu (`systems/controls/interface.md > CommandPanel > Standard Slot Assignments > Right-click in multi-stage
/// menus`), a menu open for choosing an option (a build menu, the Tunnel's EjectMenu and ExpandMenu, a KindMenu,
/// the Altar's AugmentMenus) the right-click is the same as in DefaultState, and the menu stays open; only in
/// AwaitingTarget and AwaitingPlacement does a right-click cancel: a right-click anywhere, over the HUD too, then
/// orders nothing and returns to DefaultState ([`InterfaceState::takes_map_clicks`]). A building ready to place stays
/// ready. Escape and Back (Z) still go back one step ([`InterfaceState::back`]).
///
/// A right-click on the minimap (`systems/controls/hud.md > Minimap > Using it`) is resolved by the same function
/// ([`right_click`]) on the ground point the minimap shows there (`MapTarget::on_ground`, the designer's placeholder:
/// ground only); in AwaitingTarget and AwaitingPlacement it cancels, as anywhere.
///
/// A right-click none of whose orders the gate takes, one of them refused for a drone out (`Reject::DroneOut`: a Drone
/// Operator alone, its drone launched), says so ([`CommandRefused`]), as a greyed Move does. So does one that reassigns
/// no aircraft for its Airfield's room (`Reject::AirfieldFull`). So does one that moves none of the units for their
/// types (`Reject::CannotMove`: a deployed Rig), as a greyed Move says it. So does one to units all in stasis
/// (`Reject::InStasis`: `systems/mechanics/stasis.md > Rules`). The gate's other refusals of a right-click stay unsaid.
pub(super) fn right_click_orders(
    actions: Res<ActionState>,
    mut clicks: MessageReader<MapClick>,
    minimap: Res<MinimapPointer>,
    bindings: Res<Bindings>,
    mut control: LocalControl,
    mut outbox: OrderOutbox,
    mut refused: MessageWriter<CommandRefused>,
) {
    let clicks: Vec<MapClick> = clicks
        .read()
        .filter(|click| click.action == InputAction::ContextCommand)
        .copied()
        .collect();
    if control.state().interface.takes_map_clicks() {
        if actions.just_pressed(InputAction::ContextCommand) {
            control.update(|state| state.interface = InterfaceState::DefaultState);
        }
        return;
    }
    let (sim, player) = (control.sim(), control.player());
    let on_map = clicks.iter().map(|click| {
        let target = MapTarget::at(sim, player, &control.objects(), click.view, click.ground);
        (target, click.modifiers)
    });
    let on_minimap =
        (minimap.right_click).map(|click| (MapTarget::on_ground(sim, player, click.ground), click.modifiers));
    let targets: Vec<(MapTarget, Modifiers)> = on_map.chain(on_minimap).collect();
    for (target, modifiers) in targets {
        let queue = bindings.holds(InputAction::Queue, modifiers);
        match right_click(&control, &mut outbox, &target, queue) {
            None => return,
            Some(Err(reject @ (Reject::DroneOut | Reject::AirfieldFull | Reject::CannotMove | Reject::InStasis))) => {
                let why = WhyUnavailable::Refused(reject);
                refused.write(CommandRefused {
                    why,
                    tick: control.sim().tick(),
                });
            }
            Some(_) => {}
        }
    }
}

/// One right-click on `target`, queued or not, as [`right_click_orders`] has it: each selected object's own
/// resolution, the units' orders grouped and the producers' rally point. `None` if the selection may not be commanded
/// at all, nothing being given; else what became of the units' orders ([`OrderOutbox::give_each`]: `Ok` if any went,
/// else the first one's refusal).
fn right_click(
    control: &LocalControl,
    outbox: &mut OrderOutbox,
    target: &MapTarget,
    queue: bool,
) -> Option<Result<(), Reject>> {
    let state = control.state();
    let player = control.player();
    if !commandable(control.sim(), player, &state.selection) {
        return None;
    }
    let modes = Modes::of(control.sim(), &state.selection);
    let mut orders: Vec<(ObjectId, OrderKind)> = Vec::new();
    let mut rally: Option<(Target, Vec<ObjectId>)> = None;
    for (id, object) in capabilities(&state.selection, &modes) {
        match object_right_click(object, target) {
            Some(Resolved::Order(kind)) => orders.push((id, kind)),
            // Every producer rallies on the same target: what was clicked.
            Some(Resolved::Rally(on)) => rally.get_or_insert_with(|| (on, Vec::new())).1.push(id),
            // No right-click uses an ability, nor casts, nor schedules deliveries.
            Some(Resolved::Ability(_) | Resolved::Cast(..) | Resolved::Schedule(_) | Resolved::CastOn(..)) | None => {}
        }
    }
    let given = outbox.give_each(player, orders, queue);
    if let Some((on, producers)) = rally {
        outbox.produce(player, producers, ProductionCommand::SetRally(on));
    }
    Some(given)
}
