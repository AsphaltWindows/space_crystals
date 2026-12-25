//! AwaitingPlacement's building (`factions/gdo/structures/deployment_center.md >
//! ObjectInterfaceState[DeploymentCenter] > AwaitingPlacement`, `factions/gdo/economy.md > ExtractionFacility >
//! ObjectInterfaceState[ExtractionFacility] > AwaitingPlacement`, `factions/colonists/units/drone.md > Drone
//! ObjectInterfaceState > W: Deploy`, `factions/colonists/economy.md > Warp In > Warp In Command`,
//! `factions/syndicate/tunnel_menus.md > AwaitingPlacement (Expansion)`): which one is placed and who builds it
//! ([`Placing`], [`Builder`]), where its ghost stands ([`Placing::origin`]), and how the placement keys turn it
//! ([`Placing::turned`]). A group of Drones' Deploy has one recipient ([`deploy_recipient`]). An Agent's
//! Build Tunnel places the Tunnel its Agent walks to and builds (`factions/syndicate/units/agent.md > Agent
//! ObjectInterfaceState > W: Build Tunnel`), a Tunnel's ExpandMenu the expansion it builds in its Tunnel Area, and the
//! Recruits' Construct menus the building they all build together. The ghost and the overlays that show it are
//! `crate::placement`'s.
//!
//! The placement keys are the ones the map editor turns its structures with, one definition for both: the shared
//! placement actions of the input layer (`crate::input::InputAction::is_placement`, which take R, Shift+R, F and
//! Shift+F while the game reports a placement, `crate::input::Placing`), and their turns
//! (`crate::editor::orientation::Turn`: as seen on the map).

use std::collections::BTreeSet;

use bevy::math::Vec2;
use sc_sim::nav::TileRect;
use sc_sim::placement::footprint_size;
use sc_sim::{
    BuildingOrientation, Command, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, SU_PER_GU, Sim, TilePos,
    deploy, transform, tunnel, vehicle_deploy,
};

use super::PanelCommand;
use crate::editor::orientation::Turn;
use crate::selection::Selection;

/// Who builds the building placed, which decides where its ghost stands, what checks it and what a click sends.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Builder {
    /// A GDO constructor holding the building ready: the ActiveGroup's one Deployment Center or Extraction Facility
    /// (`core/entities.md > Placement Validation > Direct Placement`: the ghost under the cursor,
    /// `Sim::placement_check`, `ConstructionCommand::Place`). Placement never moves on to another one
    /// (`systems/controls/selection.md > SelectionGroup > No smart-casting`).
    Constructor(ObjectId),
    /// The Colonists' Drones of the ActiveGroup, one of which each click sends to deploy into a Beacon
    /// (`core/entities.md > Worker-Built Structures`: the ghost under the cursor, `Sim::deploy_check`,
    /// `OrderKind::Deploy`; [`deploy_recipient`]).
    Drones {
        /// A Shift-click has sent a Deploy and a Drone of the group has none yet (`systems/controls/interface.md >
        /// AwaitingTarget > Shift while placing > Exception, Drones`), while Shift is held; letting go of it ends
        /// placement (`systems/controls/interface.md > Shift while placing`).
        queued: bool,
    },
    /// The Prospectors of the ActiveGroup, one of which each click sends to deploy into an Outpost at the site
    /// (`factions/gdo/units/prospector.md`; `core/entities.md > Worker-Built Structures`: the ghost under the cursor,
    /// `Sim::vehicle_deploy_check`, `OrderKind::VehicleDeployAt`; [`deploy_at_recipient`]). A group follows the Drones'
    /// rule (`systems/controls/interface.md > AwaitingTarget[CommandType]`): a plain click to the first and a
    /// Shift-click to the first with no deploy queued.
    Prospectors {
        /// A Shift-click has sent a deploy and a Prospector of the group has none yet, while Shift is held, as for
        /// [`Builder::Drones`].
        queued: bool,
    },
    /// A Beacon warping the building in on itself (`factions/colonists/economy.md > Warp In`): the ghost is the
    /// footprint derived from the Beacon and the orientation (`sc_sim::transform::warp_in_footprint`), wherever the
    /// cursor is; `Sim::warp_in_check`, `ConstructionCommand::WarpIn`.
    Beacon(ObjectId),
    /// The Syndicate's Agent of the ActiveGroup (Ungroupable: the one Tabbed to), which walks to the site and builds
    /// the building there (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState > W: Build Tunnel`;
    /// `core/entities.md > Worker-Built Structures`): the ghost under the cursor, `Sim::build_check`,
    /// `OrderKind::Build`. Each Agent takes exactly one placement: a click, Shift held or not, sends the Build and ends
    /// placement, which never moves on to another Agent (`systems/controls/interface.md > AwaitingTarget > Shift while
    /// placing`).
    Agent(ObjectId),
    /// The ActiveGroup's Tunnel building an expansion in its Tunnel Area (`factions/syndicate/tunnel_menus.md >
    /// AwaitingPlacement (Expansion)`; [`Placing::origin`]): `Sim::expansion_check`, as far as the player knows, then
    /// `TunnelCommand::Expand`, which the sim checks by the truth.
    Tunnel(ObjectId),
    /// The Cults' Recruits of the ActiveGroup (Groupable: every selected Recruit), which all build the one building
    /// together (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`; `factions/cults/economy.md > Build
    /// Command`): the ghost under the cursor, `Sim::group_build_check` (`crate::placement::ghost::recruits_check`), and
    /// one `OrderKind::Build` to the whole group, paid once. A plain click sends it and ends placement; a Shift-click
    /// queues it and placement stays for the next building, the Recruits being builders that can carry out more queued
    /// buildings (`systems/controls/interface.md > AwaitingTarget > Shift while placing`).
    Recruits {
        /// A Shift-click has queued a Build: placement stays while Shift is held, and letting go of it ends placement
        /// (`systems/controls/interface.md > Shift while placing`), as for the Drones.
        queued: bool,
    },
}

/// `systems/controls/hud.md > AwaitingPlacement`: the building that the local player is placing, and who builds it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Placing {
    pub builder: Builder,
    /// The building placed: the ready one, the Beacon a Drone deploys into, the one a Beacon warps in.
    pub kind: ObjectKind,
    /// How the ghost is turned (`core/entities.md > Structure Type`: flipped first, then rotated clockwise), which a
    /// click places it with. Unturned as placement starts (placeholder: the design doesn't say whether the last
    /// orientation is kept).
    pub orientation: BuildingOrientation,
    /// Whether it was entered with the Deployment Center's E: Place, from DefaultState
    /// (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter] > DefaultState
    /// commands`), rather than with the building's slot in its build menu: the panel shows DefaultState meanwhile, E
    /// lit ([`Placing::command`]), and Escape returns there (`super::InterfaceState::back`). False for every other
    /// placement.
    pub shortcut: bool,
}

impl Placing {
    /// The placement of `constructor`'s ready `kind`, unturned: from its slot, in a build menu or in the Extraction
    /// Facility's DefaultState.
    pub fn new(constructor: ObjectId, kind: ObjectKind) -> Self {
        Self {
            builder: Builder::Constructor(constructor),
            kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The same, entered with the Deployment Center's E: Place ([`Placing::shortcut`]).
    pub fn by_shortcut(constructor: ObjectId, kind: ObjectKind) -> Self {
        Self {
            shortcut: true,
            ..Self::new(constructor, kind)
        }
    }

    /// The placement of the Beacon a Drone of the ActiveGroup deploys into (`factions/colonists/units/drone.md > Drone
    /// ObjectInterfaceState > W: Deploy`), no Deploy sent yet.
    pub fn deploy() -> Self {
        Self {
            builder: Builder::Drones { queued: false },
            kind: deploy::BEACON_DEPLOYMENT.kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The placement of the Outpost (`into`) that a Prospector of the ActiveGroup deploys into
    /// (`factions/gdo/units/prospector.md`), no deploy sent yet.
    pub fn deploy_at(into: ObjectKind) -> Self {
        Self {
            builder: Builder::Prospectors { queued: false },
            kind: into,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The placement of the `kind` that Beacon `beacon` warps in, unturned: centred on the Beacon, an odd size's extras
    /// at the bottom-right (`factions/colonists/economy.md > Warp In Command`).
    pub fn warp_in(beacon: ObjectId, kind: ObjectKind) -> Self {
        Self {
            builder: Builder::Beacon(beacon),
            kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The placement of the `kind` that Agent `agent` builds (`factions/syndicate/units/agent.md > Agent
    /// ObjectInterfaceState > W: Build Tunnel`), unturned.
    pub fn build(agent: ObjectId, kind: ObjectKind) -> Self {
        Self {
            builder: Builder::Agent(agent),
            kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The placement of the `kind` that the Recruits of the ActiveGroup build together
    /// (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`: a Construct menu's entry), unturned, no Build
    /// sent yet.
    pub fn recruits(kind: ObjectKind) -> Self {
        Self {
            builder: Builder::Recruits { queued: false },
            kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The placement of the expansion `kind` that Tunnel `tunnel` builds (`factions/syndicate/tunnel_menus.md >
    /// ExpandMenu`), unturned.
    pub fn expansion(tunnel: ObjectId, kind: ObjectKind) -> Self {
        Self {
            builder: Builder::Tunnel(tunnel),
            kind,
            orientation: BuildingOrientation::default(),
            shortcut: false,
        }
    }

    /// The panel command whose slot the placement belongs to, which the panel marks while it lasts: the ready
    /// building's (the Deployment Center's E: Place for a placement entered with it), the Deploy, the menu entry of
    /// the building warped in or of the expansion built, the Agent's Build, the Recruits' Construct menu entry.
    pub fn command(self) -> PanelCommand {
        match self.builder {
            Builder::Constructor(_) if self.shortcut => PanelCommand::Place(self.kind),
            Builder::Constructor(_) => PanelCommand::PlaceReady(self.kind),
            Builder::Drones { .. } => PanelCommand::Deploy,
            Builder::Prospectors { .. } => PanelCommand::DeployAt(self.kind),
            Builder::Beacon(_) => PanelCommand::WarpIn(self.kind),
            Builder::Agent(_) | Builder::Recruits { .. } => PanelCommand::Build(self.kind),
            Builder::Tunnel(_) => PanelCommand::Expand(self.kind),
        }
    }

    /// Whether the ghost follows the cursor: all but a Warp In's, which stays on its Beacon.
    pub fn follows_cursor(self) -> bool {
        !matches!(self.builder, Builder::Beacon(_))
    }

    /// The footprint's size `(w, h)` in tiles, as turned.
    pub fn size(self) -> Option<(u32, u32)> {
        footprint_size(self.kind, self.orientation)
    }

    /// The top-left tile of the ghost's footprint with the cursor on the ground point `ground`. The footprint whose
    /// centre is nearest the point, so the cursor stays in the middle of the ghost (on the tile under it, for an odd
    /// size). `None` for a point that isn't finite, or a kind without a footprint.
    pub fn origin_under(self, ground: Vec2) -> Option<TilePos> {
        let (w, h) = self.size()?;
        if !ground.is_finite() {
            return None;
        }
        // Float to int casts saturate: a point far off the map gives a tile far off it, never a panic.
        let snap = |at: f32, size: u32| (at / SU_PER_GU - size as f32 / 2.0).round() as i32;
        Some(TilePos::new(snap(ground.x, w), snap(ground.y, h)))
    }

    /// The top-left tile of the ghost's footprint in `sim`, the cursor on the ground point `ground` if it is over the
    /// map: under the cursor ([`Placing::origin_under`]), an expansion's held within its Tunnel's area as it is now
    /// ([`within`]: the ghost stays within the Tunnel Area, read as never leaving it: the cursor outside the area
    /// leaves the ghost at the nearest spot inside), or for a Warp In the footprint derived from the Beacon as it
    /// stands (`sc_sim::transform::warp_in_footprint`), wherever the cursor is. `None` without a footprint: no cursor
    /// over the map, a Beacon or a Tunnel gone.
    pub fn origin(self, sim: &Sim, ground: Option<Vec2>) -> Option<TilePos> {
        match self.builder {
            Builder::Beacon(beacon) => {
                let placement = sim.object(beacon)?.placement?;
                transform::warp_in_footprint(&placement, self.kind, self.orientation).map(|p| p.origin)
            }
            Builder::Tunnel(id) => {
                let area = tunnel::area::of(sim.object(id)?)?;
                Some(within(self.origin_under(ground?)?, self.size()?, area))
            }
            Builder::Constructor(_)
            | Builder::Drones { .. }
            | Builder::Prospectors { .. }
            | Builder::Agent(_)
            | Builder::Recruits { .. } => self.origin_under(ground?),
        }
    }

    /// The same, with the ghost turned by `turn`, as seen on the map, whichever way it is turned already; a Warp In's
    /// about the Beacon's centre. A Deploy's Beacon isn't turned: the order has no orientation
    /// (`sc_sim::deploy::site`), and its sides are all alike (AAAA). The Recruits' building turns as any other, and so
    /// does a Prospector's Outpost, whose order carries its orientation (`sc_sim::OrderKind::VehicleDeployAt`).
    pub fn turned(self, turn: Turn) -> Self {
        if matches!(self.builder, Builder::Drones { .. }) {
            return self;
        }
        Self {
            orientation: turn.apply(self.orientation),
            ..self
        }
    }
}

/// The top-left tile nearest `origin` of a footprint `size` tiles across that lies within `area`: the ghost of an
/// expansion held in its Tunnel Area ([`Placing::origin`]). A footprint larger than the area, which no expansion is,
/// stays at the area's north-west corner, where its check finds it outside.
pub fn within(origin: TilePos, (w, h): (u32, u32), area: TileRect) -> TilePos {
    let clamp = |at: i32, start: i32, len: u32, size: u32| {
        let last = start.saturating_add_unsigned(len.saturating_sub(size));
        at.clamp(start, last)
    };
    TilePos::new(
        clamp(origin.x, area.origin.x, area.w, w),
        clamp(origin.y, area.origin.y, area.h, h),
    )
}

/// The Drone of the ActiveGroup that a Deploy goes to (`systems/controls/selection.md > SelectionGroup > Groupable
/// workers used up by a build`): the first in selection order able to take it: for a plain click the first one,
/// whose orders the Deploy replaces; for a Shift-click (`queue`) the first Drone without a Deploy in its queue yet,
/// one not among `deploying` ([`deploying`]). None when the ActiveGroup is no Drones, or no Drone of it can take a
/// Shift-click's.
pub fn deploy_recipient(selection: &Selection, queue: bool, deploying: &BTreeSet<ObjectId>) -> Option<ObjectId> {
    let group = selection.active_group().filter(|g| deploy::deploys(g.kind()))?;
    group.instances.into_iter().find(|id| !queue || !deploying.contains(id))
}

/// The Prospector of the ActiveGroup that a deploy into `into` goes to: the Drones' rule ([`deploy_recipient`]), for
/// the Prospectors (`systems/controls/selection.md > No smart-casting`). None when the ActiveGroup deploys into no
/// `into` at a site, or no Prospector of it can take a Shift-click's.
pub fn deploy_at_recipient(
    selection: &Selection,
    into: ObjectKind,
    queue: bool,
    deploying: &BTreeSet<ObjectId>,
) -> Option<ObjectId> {
    let group = selection
        .active_group()
        .filter(|g| vehicle_deploy::deploys_at(g.kind(), into))?;
    group.instances.into_iter().find(|id| !queue || !deploying.contains(id))
}

/// The Drones and Prospectors of `player`'s that have a deploy, current or queued: those the sim has
/// (`Sim::pending_builds`), and those named by a Deploy among the commands `unsent` that the sim hasn't applied yet (the client's
/// `PendingCommands`), so that two Shift-clicks before the next tick go to two Drones.
pub fn deploying(sim: &Sim, player: PlayerId, unsent: &[PlayerCommand]) -> BTreeSet<ObjectId> {
    let sent = unsent
        .iter()
        .filter(|c| c.player == player)
        .flat_map(|c| match &c.command {
            Command::Order {
                units,
                kind: OrderKind::Deploy { .. } | OrderKind::VehicleDeployAt { .. },
                ..
            } => units.clone(),
            _ => Vec::new(),
        });
    sim.pending_builds(player)
        .into_iter()
        .filter(|pending| {
            pending.kind == deploy::BEACON_DEPLOYMENT.kind
                || sim
                    .object(pending.worker)
                    .is_some_and(|o| vehicle_deploy::deploys_at(o.kind, pending.kind))
        })
        .map(|pending| pending.worker)
        .chain(sent)
        .collect()
}
