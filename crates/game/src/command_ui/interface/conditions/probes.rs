//! What the gate says of each command the ActiveGroup's panel may send (`super::Conditions::of`): the command each
//! button would send, to the objects it would go to ([`refusal`]), and the Build order that stands for a placement not
//! yet made ([`build_probe`]).

use sc_sim::defs::{OnUnitEffect, SpellKey};
use sc_sim::{
    Ability, BuildingOrientation, Command, ConstructionCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, Reject, Sim, Target, TilePos, Vec2,
};
use sc_sim::{ability_cooldown, acts, disabled, stasis, suppress};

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
    if command == PanelCommand::LastResort {
        return last_resort_refusal(sim, &objects);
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
    } else if command == PanelCommand::PhaseAnchor {
        // The gate's checks of the launch don't read the point.
        Command::Ability {
            units: objects,
            ability: Ability::PhaseAnchor { at: Vec2::ZERO },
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
    } else if command == PanelCommand::LaunchTalons {
        // The gate's checks of the carriers don't read a point (`sc_sim::Sim::check_launch_talons`).
        Command::Order {
            units: objects,
            kind: OrderKind::LaunchTalons(Target::Point(Vec2::ZERO)),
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

/// Whether a cast on a unit (`PanelCommand::CastOn`) can be started, as the gate judges a caster before its target:
/// greyed while none of the recipients with the spell can act (`sc_sim::acts::can_act`: `Reject::InStasis`,
/// `Reject::Disabled`, as the gate names them), or while every one that can is suppressed
/// (`sc_sim::suppress::may_cast`, `Reject::Suppressed`), or cooling down from it (`sc_sim::ability_cooldown::left`,
/// `Reject::CoolingDown`), or while none of those has the energy it needs
/// (`sc_sim::defs::SpellDef::affordable`, `Reject::NotEnoughEnergy`). The target is the click's, so the rest of the
/// gate's checks wait for it.
fn cast_on_refusal(sim: &Sim, objects: &[ObjectId], effect: OnUnitEffect) -> Option<Reject> {
    let casters: Vec<_> = (objects.iter().filter_map(|&id| sim.object(id)))
        .filter_map(|object| {
            let spells = object.kind.def().unit.as_ref().map_or(&[][..], |unit| unit.spells);
            Some((object, spells.iter().find(|spell| spell.on_unit(effect).is_some())?))
        })
        .collect();
    let able: Vec<_> = casters.iter().filter(|(object, _)| acts::can_act(object)).collect();
    if able.is_empty() {
        let any = |state: fn(&sc_sim::Object) -> bool| casters.iter().any(|(object, _)| state(object));
        return Some(if any(stasis::holds) {
            Reject::InStasis
        } else if any(disabled::holds) {
            Reject::Disabled
        } else {
            Reject::LacksAbility
        });
    }
    // The gate's tech (`OnUnitDef::gate`), as `Sim::may_cast_on` judges it: greyed `Reject::RequiresTech` while none
    // of them has its owner's research.
    let missing = |object: &sc_sim::Object, spell: &sc_sim::defs::SpellDef| {
        let tech = spell.on_unit(effect)?.gate?;
        let has = object.owner.and_then(|p| sim.player(p)).is_some_and(|p| p.has(tech));
        (!has).then_some(tech)
    };
    let gated: Vec<_> = (able.iter().filter(|(o, spell)| missing(o, spell).is_none())).collect();
    if gated.is_empty() {
        let (object, spell) = able[0];
        return missing(object, spell).map(Reject::RequiresTech);
    }
    // Suppress, as `Sim::may_cast_on` judges it before the cooldown.
    let unsuppressed: Vec<_> = (gated.into_iter())
        .filter(|(object, _)| suppress::may_cast(object).is_ok())
        .collect();
    if unsuppressed.is_empty() {
        return Some(Reject::Suppressed);
    }
    let ready: Vec<_> = (unsuppressed.into_iter())
        .filter(|(object, _)| ability_cooldown::left(object, SpellKey::OnUnit(effect)).is_none())
        .collect();
    if ready.is_empty() {
        return Some(Reject::CoolingDown);
    }
    let affordable = ready.iter().any(|(object, spell)| spell.affordable(object));
    (!affordable).then_some(Reject::NotEnoughEnergy)
}

/// Whether a suicide charge (`PanelCommand::LastResort`) can be given, as its gate judges the units before the target
/// (`sc_sim::suicide_charge`): greyed `Reject::LacksAbility` while none of them has a charge, `Reject::RequiresTech`
/// while none of those has its owner's research. The target is the click's, so the rest of the gate waits for it.
fn last_resort_refusal(sim: &Sim, objects: &[ObjectId]) -> Option<Reject> {
    let charges: Vec<_> = (objects.iter().filter_map(|&id| sim.object(id)))
        .filter_map(|object| Some((object, sc_sim::suicide_charge::def_of(object.kind)?)))
        .collect();
    let has = |object: &sc_sim::Object, tech| object.owner.and_then(|p| sim.player(p)).is_some_and(|p| p.has(tech));
    match charges.first() {
        None => Some(Reject::LacksAbility),
        Some(_) if charges.iter().any(|(object, def)| has(object, def.gate)) => None,
        Some((_, def)) => Some(Reject::RequiresTech(def.gate)),
    }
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
