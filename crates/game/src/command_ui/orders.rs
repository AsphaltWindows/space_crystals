//! The client's row of each order kind: the indicator its order draws and what the pointer shows for it, read
//! through [`row`]. What the sim's registry already gives (`sc_sim::orders::registry`: whether the order names an
//! object or holds a point, [`OrderKind::target`], [`OrderKind::point`]) is read from there. A new order kind is its
//! row in the sim's registry, its `impl Steps` and its row here (`docs/architecture/behaviours.md > Adding an order
//! kind`).

use bevy::prelude::*;
use sc_sim::OrderKind;
use sc_sim::defs::AbilityArea;

use crate::command_ui::PointerDisplay;
use crate::command_ui::indicators::{
    AGGRESSIVE_COLOR, ATTACK_COLOR, GATHER_COLOR, GatheringMarker, MOVE_COLOR, RETURN_COLOR,
};

#[cfg(test)]
mod tests;

/// The client's facts about one order kind.
#[derive(Copy, Clone, Debug)]
pub struct Row {
    /// The kind, by its name in the sim's registry (`sc_sim::orders::OrderSpec::name`).
    pub kind: &'static str,
    /// Its indicator (`systems/controls/hud.md > Indicator assignments`), whose colour is that of its leg of a route
    /// too; none for an order without a target.
    pub indicator: Option<Look>,
    /// What the pointer shows for the order a click gives (`PointerDisplay::of_order`).
    pub pointer: PointerDisplay,
}

/// An order's indicator: its colour and its mark.
#[derive(Copy, Clone, Debug)]
pub struct Look {
    pub color: Color,
    pub mark: Mark,
}

/// Where and how an order's indicator is drawn (`crate::command_ui::indicators::indicator`).
#[derive(Copy, Clone, Debug)]
pub enum Mark {
    /// A Location at the order's point, or at the object it names as the player knows it.
    At,
    /// An Object marker around the object it names, while the player knows of it.
    Around,
    /// A gathering marker around the object it names, while the player knows of it.
    Gathering(GatheringMarker),
    /// A Location at the centre of the site the order builds on, if any.
    Site(fn(OrderKind) -> Option<Vec2>),
}

const fn look(color: Color, mark: Mark) -> Option<Look> {
    Some(Look { color, mark })
}

/// The row of an order without a target: no indicator, the pointer Inactive (no click gives it).
const fn untargeted(kind: &'static str) -> Row {
    Row {
        kind,
        indicator: None,
        pointer: PointerDisplay::Inactive,
    }
}

/// A Deploy's site, its structure's footprint (`sc_sim::deploy::site`).
fn deploy_site(kind: OrderKind) -> Option<Vec2> {
    match kind {
        OrderKind::Deploy { origin } => Some(sc_sim::deploy::site(origin).center()),
        _ => None,
    }
}

/// A Build's site (`sc_sim::orders::build::build_site`).
fn build_site(kind: OrderKind) -> Option<Vec2> {
    Some(sc_sim::orders::build::build_site(kind)?.1.center())
}

/// Every order kind's row, in the sim's registry's order.
pub const ROWS: &[Row] = &[
    Row {
        kind: "Move",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    Row {
        kind: "Attack",
        indicator: look(ATTACK_COLOR, Mark::Around),
        pointer: PointerDisplay::Attack,
    },
    // `systems/controls/hud.md > Resolution Rules > AwaitingTarget[CommandType]`: Attack.
    Row {
        kind: "AttackMove",
        indicator: look(AGGRESSIVE_COLOR, Mark::At),
        pointer: PointerDisplay::Attack,
    },
    Row {
        kind: "Patrol",
        indicator: look(AGGRESSIVE_COLOR, Mark::At),
        pointer: PointerDisplay::Patrol,
    },
    untargeted("Hold"),
    untargeted("Stop"),
    // The gathering markers' own colours.
    Row {
        kind: "Gather",
        indicator: look(GATHER_COLOR, Mark::Gathering(GatheringMarker::Gather)),
        pointer: PointerDisplay::GatherResources,
    },
    Row {
        kind: "DropOff",
        indicator: look(RETURN_COLOR, Mark::Gathering(GatheringMarker::ReturnResources)),
        pointer: PointerDisplay::ReturnResources,
    },
    // `systems/controls/hud.md > Indicator assignments` has no row for a Deploy: placeholder, it shows as a Move to its
    // site's centre beside its ghost; a Build too. No click gives a Deploy, nor a Build.
    Row {
        kind: "Deploy",
        indicator: look(MOVE_COLOR, Mark::Site(deploy_site)),
        pointer: PointerDisplay::Move,
    },
    // `systems/controls/hud.md > Indicator assignments`, the Move's green.
    Row {
        kind: "Enter",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Enter,
    },
    Row {
        kind: "AttackGround",
        indicator: look(ATTACK_COLOR, Mark::At),
        pointer: PointerDisplay::AttackGround,
    },
    Row {
        kind: "Build",
        indicator: look(MOVE_COLOR, Mark::Site(build_site)),
        pointer: PointerDisplay::Move,
    },
    // No indicator row for an Assist: placeholder, the Enter's (its look is's). Nor for a Repair: the same
    // placeholder.
    Row {
        kind: "Assist",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Assist,
    },
    Row {
        kind: "Repair",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Repair,
    },
    // A Shroud is channelled where the Disciple stands: no target.
    untargeted("Shroud"),
    // A Mirage is cast where the Disciple stands once its step comes: no target.
    untargeted("Mirage"),
    // A targeted unit cast, on its unit (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit
    // cast`). Placeholder (not in the design: its indicator and pointer), a Move's to an object.
    Row {
        kind: "CastOn",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Move,
    },
    // A targeted direction cast turning its caster toward a point, which sets a direction only
    // (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted direction cast`): no mark at the point.
    // Its point is marked as a Move's. Placeholder (not in the design: its indicator). A cast round its caster queued
    // as one (Inspire) has none ([`indicator_of`]).
    Row {
        kind: "CastToward",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // A cast on itself, cast where its caster stands once its step comes: no target.
    untargeted("CastSelf"),
    // An anchor's launch toward a point (`systems/mechanics/anchored_teleport.md`). Placeholder (not in the design: its
    // indicator and pointer), a Move's at a point.
    Row {
        kind: "PhaseAnchor",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // The teleport to the caster's anchor, wherever that flies once its step comes: no target.
    untargeted("PhaseShift"),
    // `systems/controls/hud.md > Indicator assignments`; `systems/controls/hud.md`.
    Row {
        kind: "Reverse",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // No row for a Target Lock: placeholder, the Attack's indicator; its click, R's (`systems/controls/hud.md` has no
    // row for it): placeholder, Attack.
    Row {
        kind: "TargetLock",
        indicator: look(ATTACK_COLOR, Mark::Around),
        pointer: PointerDisplay::Attack,
    },
    // A Launch puts the drone over its operator.
    untargeted("Launch"),
    // No row for a Rebase either, an aircraft's flight to the Airfield it is assigned to: the Enter's placeholder.
    Row {
        kind: "Rebase",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Enter,
    },
    // A Return to Base names no target, its Airfield being the aircraft's base.
    Row {
        kind: "ReturnToBase",
        indicator: None,
        pointer: PointerDisplay::Enter,
    },
    // A vehicle deploys where it stands; a carrier unloads round itself.
    untargeted("VehicleDeploy"),
    untargeted("UnloadAll"),
    // No row for a Landing carrier's Load or targeted Unload All either: an Enter's and a Move's, indicator and
    // pointer (**Placeholder (not in the design: `systems/controls/hud.md > Types` has no row for them)**).
    Row {
        kind: "UnloadAllAt",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // No row for a Hangar carrier's Launch Talons: an Attack's indicator and pointer at its target (**Placeholder (not in
    // the design: `systems/controls/hud.md > Types` has no row for it)**).
    Row {
        kind: "LaunchTalons",
        indicator: look(ATTACK_COLOR, Mark::At),
        pointer: PointerDisplay::Attack,
    },
    Row {
        kind: "Load",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Enter,
    },
    Row {
        kind: "Drop",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // No row for a Supply Chopper's Pick Up Supplies and Drop Off Supplies: placeholders, a Gather's and a Drop Off's,
    // an Agent's on a station and at its Tunnel; nor for its Attach to Tower: an Enter's.
    Row {
        kind: "PickUpSupplies",
        indicator: look(GATHER_COLOR, Mark::Gathering(GatheringMarker::Gather)),
        pointer: PointerDisplay::GatherResources,
    },
    Row {
        kind: "DropOffSupplies",
        indicator: look(RETURN_COLOR, Mark::Gathering(GatheringMarker::ReturnResources)),
        pointer: PointerDisplay::ReturnResources,
    },
    Row {
        kind: "AttachToTower",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Enter,
    },
    // A Prism's thrust toward a point (`sc_sim::thrust`): **Placeholder (not in the design:
    // `systems/controls/hud.md > Indicator assignments` and `systems/controls/hud.md > Types` have no row for it)**, a
    // Location, the Move's, and Move.
    Row {
        kind: "Thrust",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // A relay to a Prism (`sc_sim::relay`): marked on the Prism as an Enter's is, and Relay.
    Row {
        kind: "Relay",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Relay,
    },
    // No row for a Land either: the Enter's placeholder.
    Row {
        kind: "Land",
        indicator: look(MOVE_COLOR, Mark::Around),
        pointer: PointerDisplay::Enter,
    },
    // A Twister's Lay Mine (`sc_sim::orders::lay_mine`): its point marked in the Move's green
    // (`systems/controls/hud.md > Indicator assignments`).
    Row {
        kind: "LayMine",
        indicator: look(MOVE_COLOR, Mark::At),
        pointer: PointerDisplay::Move,
    },
    // A targeted vehicle deploy (`sc_sim::vehicle_deploy`, `VehicleDeploy::targeted`): no point marker, the ghost of
    // the structure at its site instead, the lingering build ghost (`crate::placement::lingering`;
    // `systems/controls/hud.md > Indicator assignments`).
    Row {
        kind: "VehicleDeployAt",
        indicator: None,
        pointer: PointerDisplay::Move,
    },
    // A thrown grenade (`sc_sim::orders::throw_grenade`, a Guard's Sonic Grenade or a Grenadier's EMP Grenade): red as
    // Attack Ground's, its indicator and its pointer (`systems/controls/hud.md > Indicator assignments`).
    Row {
        kind: "ThrowGrenade",
        indicator: look(ATTACK_COLOR, Mark::At),
        pointer: PointerDisplay::AttackGround,
    },
    // A Seeker's or a Sparrow's Last Resort (`sc_sim::suicide_charge`), an order on an object as an Attack: the
    // Attack's indicator and pointer (**Placeholder (not in the design: `systems/controls/hud.md > Indicator
    // assignments` has no row for it)**).
    Row {
        kind: "SuicideCharge",
        indicator: look(ATTACK_COLOR, Mark::Around),
        pointer: PointerDisplay::Attack,
    },
];

/// The indicator of order `kind`, its row's (`Row::indicator`), but for a cast round its caster queued as a direction
/// cast (Inspire's `OrderKind::CastToward`), cast wherever its caster stands once its step comes, not at the point it
/// carries: no target, so no mark and no leg of a route, as an untargeted row's
/// (`systems/mechanics/energy_and_effects.md > Queueing`).
pub fn indicator_of(kind: OrderKind) -> Option<Look> {
    match kind {
        OrderKind::CastToward { ability, .. } if ability.def().area == AbilityArea::AroundCaster => None,
        _ => row(kind).indicator,
    }
}

/// The row of `kind`'s order kind.
pub fn row(kind: OrderKind) -> &'static Row {
    let name = kind.spec().name;
    ROWS.iter()
        .find(|row| row.kind == name)
        .expect("every order kind has a client row (`tests::every_kind_has_one_row`)")
}
