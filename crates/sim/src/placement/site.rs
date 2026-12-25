//! What a placement is checked against ([`Site`]): the ground, the build area, the [`Mode`] and the [`Method`], and
//! the [`Occupant`]s, everything on the map.

use glam::Vec2;

use super::build_area::BuildArea;
use crate::defs::ObjectKind;
use crate::ids::PlayerId;
use crate::map::Map;
use crate::nav::TileRect;
use crate::object::{Object, Placement};
use crate::tunnel::TunnelState;
use crate::vision::Vision;

/// Something on the map that a footprint must keep clear of, or is placed onto: an object of a game, or one of a map
/// or a Starting Layout that hasn't started.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Occupant {
    pub kind: ObjectKind,
    /// Its centre, space units; a unit's box is around it.
    pub pos: Vec2,
    /// A tile-based object's footprint.
    pub placement: Option<Placement>,
    /// A Tunnel's tier as the check knows it, which sets how far its Tunnel Area reaches for the non-overlap rule
    /// ([`WholeProblem::TunnelAreaOverlap`](super::WholeProblem::TunnelAreaOverlap)): the tier whose area it holds in
    /// truth, during an upgrade the target tier's (`TunnelState::reserved_tier`, `factions/syndicate/tunnels.md > Cost
    /// Scaling > Upgrade Costs`); its tier as another player sees it ([`Occupant::as_seen`]); or a record's tier as
    /// last seen. `None` for every other object, and for a Tunnel of a map or of a Starting Layout, which counts at the
    /// base tier as it starts there.
    ///
    /// [`TunnelState::reserved_tier`]: crate::tunnel::TunnelState::reserved_tier
    pub tier: Option<u8>,
}

impl Occupant {
    /// What object `o` is to a placement, in truth: its kind, centre, footprint and tier, a Tunnel's the one whose area
    /// it holds (during an upgrade the target tier), as its owner knows it too. Only an object with a footprint has a
    /// Tunnel Area, so a unit's tier is never read: the check of a crowded map walks the units as it did before tiers
    /// (`tests/placement_perf.rs`).
    pub fn of(o: &Object) -> Self {
        Self::at_tier(o, |tunnel| tunnel.reserved_tier())
    }

    /// What object `o`, seen now, is to a placement by another player than its owner ([`Mode::Known`]): as
    /// [`Occupant::of`], but a Tunnel at its tier, whatever it upgrades to. The design shows no one else a Tunnel's
    /// upgrade (`factions/syndicate/tunnel_area_and_space.md > Tunnel Area Non-Overlap Rule`; the InfoPanel shows
    /// another player's structure without production or queue information, `core/entities.md > Object Type >
    /// InfoPanel`): so the other player's ghost ignores the reserved area, and the build fails on arrival, judged by
    /// the truth.
    pub fn as_seen(o: &Object) -> Self {
        Self::at_tier(o, |tunnel| tunnel.tier)
    }

    /// [`Occupant::of`] with a Tunnel at the tier `tier` gives of its state.
    /// A unit deploying at its site occupies that site as the structure it becomes, as it blocks movement there
    /// (`crate::vehicle_deploy::site_under_way`, `crate::paths::blocking`).
    ///
    /// An underground unit surfacing with its spot reserved (`crate::underground::reserved_as`) occupies its spot as
    /// the ground unit it surfaces into, whatever its facing (`systems/units.md > UnitCollision >
    /// Underground Collision`): a building's footprint over it is refused as one over a ground unit
    /// ([`TileProblem::Unit`](super::TileProblem::Unit)). An underground expansion ([`Method::Expansion`]) is blocked
    /// by no ground unit, so not by the reserved spot either: Placeholder (not in the design: whether a surfacing
    /// unit's reserved spot keeps an expansion from being built under it).
    fn at_tier(o: &Object, tier: impl Fn(&TunnelState) -> u8) -> Self {
        if o.placement.is_none()
            && let Some(up) = crate::underground::reserved_as(o)
        {
            return Self {
                kind: up,
                pos: crate::underground::surface_pos(o),
                placement: None,
                tier: None,
            };
        }
        if o.placement.is_none()
            && let Some((into, site)) = crate::vehicle_deploy::site_under_way(o)
        {
            return Self {
                kind: into,
                pos: site.center(),
                placement: Some(site),
                tier: None,
            };
        }
        let tier = match o.placement {
            Some(_) => o.tunnel.as_ref().map(tier),
            None => None,
        };
        // A unit burrowing occupies where it burrows from (`crate::underground::surface_pos`).
        Self {
            kind: o.kind,
            pos: crate::underground::surface_pos(o),
            placement: o.placement,
            tier,
        }
    }
}

/// How a placement is checked: in a game, or for a Starting Layout.
#[derive(Copy, Clone, Debug)]
pub enum Mode<'a> {
    /// A player's placement in a game (`core/entities.md > Placement Validation > Direct Placement`,
    /// `core/entities.md > Warp In`): every footprint tile must be Visible to `player` in `vision`, as the latest tick
    /// left it; an Extraction Plate's too, and a Warp In's.
    Command { vision: &'a Vision, player: PlayerId },
    /// A worker-built structure's order, its gate and its ghost. The caller gives the occupants `player` knows of: its
    /// own objects, the others it sees now, and its records of the structures and resources out of its sight, as they
    /// were when last seen. On a tile `player` has never explored in `vision`, what stands there and the ground are
    /// unknown, and the tile "passes": only the player's own reservations
    /// ([`TileProblem::Reserved`](super::TileProblem::Reserved)) count there. The map's edge is known: a tile off the
    /// map never passes.
    Known { vision: &'a Vision, player: PlayerId },
    /// A worker's check of its site on arrival (`core/entities.md > Worker-Built Structures`; `core/entities.md >
    /// Lingering build ghosts`): the truth, with no sight rule.
    Arrival,
    /// An object of a Starting Layout (`core/map_editor.md > Starting Layouts > Layout validation`): the ordinary
    /// placement rules without visibility, which the editor lacks. The build area to reach is the layout's own
    /// ([`BuildArea::of_layout`]).
    Layout,
}

/// How the structure comes to stand.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Method {
    /// `core/entities.md > Direct Placement`, the GDO's: placed at once from a menu, onto tiles the player sees (in a
    /// game), within the build area for a GDO building.
    Direct,
    /// `core/entities.md > Warp In` (`factions/colonists/economy.md > Warp In`): the Beacon standing at `beacon`
    /// transforms in place into the structure, on the footprint `crate::transform::warp_in_footprint` derives from it,
    /// which the caller checks. Every footprint tile must be Buildable, flat and unoccupied: the tiles under `beacon`
    /// break no rule but sight. A ground unit of any player occupies its tiles, air and underground units never do, as
    /// for a Direct Placement. Every tile must be Visible, as for a Direct Placement, the Beacon's own included (its
    /// owner's Beacon always sees them). There is no build area.
    WarpIn { beacon: Placement },
    /// `core/entities.md > Worker-Built Structures` (a Drone deploying a Beacon, `crate::deploy`): built by a worker on
    /// a site it walks to. The tile rules of a Direct Placement, sight aside (the [`Mode`] decides what is seen), and
    /// no build area (`factions/colonists/economy.md > Beacon Deployment > Placement`). The building worker itself (the
    /// deploying Drone) doesn't count: the caller leaves it out of the occupants, as a Warp In's caller leaves out its
    /// Beacon.
    WorkerBuilt,
    /// `factions/syndicate/tunnel_menus.md > AwaitingPlacement (Expansion)` (`core/entities.md > Direct
    /// Placement`): an underground expansion a Tunnel builds in its Tunnel Area, `area` (the Tunnel's at its current
    /// tier, `crate::tunnel::area::of`; a Starting Layout's Tunnel's at Tier 1). It must fit entirely within that area
    /// ([`WholeProblem::OutsideTunnelArea`](super::WholeProblem::OutsideTunnelArea)), and every tile under it must be
    /// Drillable ([`TileProblem::NotDrillable`](super::TileProblem::NotDrillable)), in place of Buildable; no flatness
    /// (`core/map.md > Elevation`) and no sight, whatever the [`Mode`]. Every structure blocks it, whoever owns it and
    /// whichever its layer, the Tunnel's own footprint included; so do the resources. Ground units don't, since it is
    /// underground. No lingering ghost is in its way, so a game reserves none against it.
    Expansion { area: TileRect },
}

/// What a placement is checked against besides the objects on the map: the ground, the build area the footprint
/// must reach, the mode and the method.
#[derive(Copy, Clone, Debug)]
pub struct Site<'a> {
    pub map: &'a Map,
    /// In a game the placing player's build area ([`crate::Sim::build_area`]), for a Starting Layout the layout's.
    pub area: &'a BuildArea,
    pub mode: Mode<'a>,
    pub method: Method,
}
