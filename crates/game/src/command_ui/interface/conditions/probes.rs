//! What the gate says of each command the ActiveGroup's panel may send (`super::Conditions::of`): the command each
//! button would send, to the objects it would go to ([`refusal`]), and the Build order that stands for a placement not
//! yet made ([`build_probe`]).

use sc_sim::defs::OnUnitEffect;
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    Reject, Sim, TilePos, Vec2,
};

use super::super::{PanelCommand, recipients};
use crate::selection::Selection;

/// Why the gate would refuse `player`'s `command` to its recipients in `selection` now ([`recipients`]), if it would:
/// `Sim::validate`'s answer to the `Command::Production`, `Command::Construction`, `Command::Tunnel`,
/// `Command::Holding`, `Command::Order` or `Command::Ability` it would send (module docs of `super`). An ExpandMenu
/// entry asks `Sim::can_expand`, the gate's Expand short of its placement; a Warp In menu entry asks for its Warp In
/// unturned, and an Agent's or a Recruits' Build for its Build order ([`build_probe`]), each leaving out the
/// placement's refusal (`Reject::Unplaceable`, the gate's last check): the ghost judges each spot as it is placed.
/// A Shrine's cast asks `Sim::can_cast`, the gate's checks of a cast but its point's: where it is cast is the
/// click's to judge (`crate::command_ui::resolution::target_resolution`). A Disciple's Shroud, a
/// Drone Operator's Launch Drone, an aircraft's Return to Base, a vehicle's Deploy or Undeploy and
/// a carrier's Unload All ask for their order, unqueued: R is greyed while every one of its units deploys
/// already (`Reject::Deploying`), F while no one is aboard (`Reject::NothingInside`). A tank's toggle asks for
/// its `Command::Ability`, the way it switches (`sc_sim::Ability::switching`). A Prism's Thrust asks for its
/// order, unqueued: R is greyed while every charge is spent (`Reject::NoCharges`) or claimed by a Thrust given
/// (`Reject::ChargesClaimed`), leaving out the refusal of its point (`Reject::ThrustAtSelf`, the gate's last check of
/// a Thrust), which is the click's to judge. `None` for a command the panel sends no
/// sim command for here (a menu, a target command).
pub(super) fn refusal(sim: &Sim, player: PlayerId, selection: &Selection, command: PanelCommand) -> Option<Reject> {
    let objects = recipients(selection, command);
    if let PanelCommand::Expand(kind) = command {
        return sim.can_expand(player, *objects.first()?, kind).err();
    }
    if let PanelCommand::Cast(ability) = command {
        return sim.can_cast(player, &objects, ability).err();
    }
    if let PanelCommand::CastOn(effect) = command {
        return cast_on_refusal(sim, &objects, effect);
    }
    let sent = if let Some(production) = command.production() {
        Command::Production {
            objects,
            command: production,
        }
    } else if let Some(construction) = command.construction() {
        Command::Construction {
            objects,
            command: construction,
        }
    } else if let PanelCommand::WarpIn(kind) = command {
        let orientation = BuildingOrientation::default();
        Command::Construction {
            objects,
            command: ConstructionCommand::WarpIn { kind, orientation },
        }
    } else if let Some(upgrade) = command.upgrade() {
        Command::Upgrade {
            objects,
            command: upgrade,
        }
    } else if let Some(tunnel) = command.tunnel() {
        Command::Tunnel {
            tunnel: *objects.first()?,
            command: tunnel,
        }
    } else if let Some(holding) = command.holding() {
        Command::Holding {
            objects,
            command: holding,
        }
    } else if let PanelCommand::Build(kind) = command {
        build_probe(objects, kind)
    } else if command == PanelCommand::Thrust {
        // A Thrust's point is the click's; the gate's checks of the unit (its charges) don't read it, and its check of
        // the point, the last, is left out below.
        Command::Order {
            units: objects,
            kind: OrderKind::Thrust(Vec2::ZERO),
            queue: false,
        }
    } else if command == PanelCommand::Drop {
        // The gate's checks of the carrier don't read the point.
        Command::Order {
            units: objects,
            kind: OrderKind::Drop(Vec2::ZERO),
            queue: false,
        }
    } else if command == PanelCommand::LayMine {
        // The gate's checks of the layer (its stock) don't read the point.
        Command::Order {
            units: objects,
            kind: OrderKind::LayMine(Vec2::ZERO),
            queue: false,
        }
    } else if command == PanelCommand::UnloadAllAt {
        // The gate's checks of the carrier don't read the point.
        Command::Order {
            units: objects,
            kind: OrderKind::UnloadAllAt(Vec2::ZERO),
            queue: false,
        }
    } else if matches!(
        command,
        PanelCommand::Shroud
            | PanelCommand::Launch
            | PanelCommand::ReturnToBase
            | PanelCommand::VehicleDeploy(_)
            | PanelCommand::UnloadAll
    ) {
        Command::Order {
            units: objects,
            kind: command.immediate_order()?,
            queue: false,
        }
    } else {
        Command::Ability {
            units: objects,
            ability: command.ability()?,
        }
    };
    let sent = PlayerCommand { player, command: sent };
    let reject = sim.validate(&sent).err()?;
    let placed =
        matches!(command, PanelCommand::WarpIn(_) | PanelCommand::Build(_)) && matches!(reject, Reject::Unplaceable(_));
    let aimed = command == PanelCommand::Thrust && reject == Reject::ThrustAtSelf;
    (!placed && !aimed).then_some(reject)
}

/// Whether a cast on a unit (`PanelCommand::CastOn`) can be started: its button is greyed while no recipient has the
/// energy the spell needs (`sc_sim::defs::SpellDef::needs`), the gate's `Reject::NotEnoughEnergy`. The target is the
/// click's, so the rest of the gate's checks wait for it.
fn cast_on_refusal(sim: &Sim, objects: &[ObjectId], effect: OnUnitEffect) -> Option<Reject> {
    let able = objects.iter().filter_map(|&id| sim.object(id)).any(|object| {
        let spells = object.kind.def().unit.as_ref().map_or(&[][..], |unit| unit.spells);
        spells
            .iter()
            .find(|spell| spell.on_unit(effect).is_some())
            .is_some_and(|spell| sc_sim::energy::has(object, spell.needs()))
    });
    (!able).then_some(Reject::NotEnoughEnergy)
}

/// The Build order an Agent's W or a Recruits' Construct menu entry would send (`PanelCommand::Build`, to the command's
/// recipients), to ask the gate whether the button is available: unqueued, unturned, at the map's north-west corner.
/// Where it stands matters only to the placement's check, the gate's last (`Reject::Unplaceable`), which the panel
/// leaves out: the ghost judges each spot as it is placed.
fn build_probe(units: Vec<ObjectId>, kind: ObjectKind) -> Command {
    let kind = OrderKind::Build {
        kind,
        origin: TilePos::new(0, 0),
        orientation: BuildingOrientation::default(),
    };
    Command::Order {
        units,
        kind,
        queue: false,
    }
}
