//! Where units go into and come out of a Tunnel (`crate::network`): Side A's two paths, the two air doors on its roof
//! ([`Paths::air_entry`], [`Paths::air_exit`], [`over_door`]), and the way into any structure that units Enter
//! ([`EntryPath`]). Split from `network.rs`.
//!
//! **The air doors**: two discs of `Tunnel::air_door_radius_su`, each `Tunnel::air_door_offset_su` from the Tunnel's
//! centre towards the side its path's half is nearer, D for the entry and B for the exit, halfway between Sides A and
//! C. They turn and flip with the Tunnel, as its paths do. Every Tunnel has their spots; only a Tier 3 one lets an
//! aircraft through them (`network::admits`).

use glam::Vec2;

use crate::defs::ObjectKind;
use crate::map::Map;
use crate::mover::Mover;
use crate::object::{Object, Placement};
use crate::ruleset::rules;
use crate::sides::{DIRECTIONS, SideLetter, sides};
use crate::units::SU_PER_GU;

/// How far from the Tunnel's wall a unit stands on a path's spot, space units, so that no rounding makes its box
/// overlap the footprint (a technical margin: a sixty-fourth of a space unit, as a doorway's).
pub(crate) const WALL_CLEARANCE: f32 = 1.0 / 64.0;

/// The ways in and out of a placed Tunnel (module docs): the points on Side A's line where units go in and come out,
/// the direction the side faces, and the centres of its two air doors.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Paths {
    /// The unit vector out of Side A.
    pub outward: Vec2,
    /// The entry path's spot: on Side A's line, the middle of its width ([`Paths::width`]), so half of it from the
    /// side's middle towards Side D.
    pub entry: Vec2,
    /// The exit path's spot: on Side A's line, half the width from the side's middle towards Side B.
    pub exit: Vec2,
    /// The width of each path, space units ([`path_width`]).
    pub width: f32,
    /// The air entry door's centre: `Tunnel::air_door_offset_su` from the Tunnel's centre towards Side D.
    pub air_entry: Vec2,
    /// The air exit door's centre: `Tunnel::air_door_offset_su` from the Tunnel's centre towards Side B.
    pub air_exit: Vec2,
}

impl Paths {
    /// The paths of a `kind` structure placed at `placement`, with the widths of tier `tier`: `None` unless its sides
    /// are lettered A, B and D (the Tunnel's ABCD), wherever they face (`crate::sides::sides`).
    pub fn of(kind: ObjectKind, placement: &Placement, tier: u8) -> Option<Paths> {
        let letters = sides(kind, placement.orientation())?;
        let facing = |letter: SideLetter| {
            let i = letters.iter().position(|&l| l == letter)?;
            let (x, y) = DIRECTIONS[i];
            Some(Vec2::new(x as f32, y as f32))
        };
        let (outward, towards_b, towards_d) = (facing(SideLetter::A)?, facing(SideLetter::B)?, facing(SideLetter::D)?);
        let half = Vec2::new(placement.w as f32, placement.h as f32) * (SU_PER_GU / 2.0);
        let centre = placement.center();
        let middle = centre + outward * outward.abs().dot(half);
        let tuning = &rules().tuning.tunnel;
        let (width, door) = (path_width(tier), tuning.air_door_offset_su);
        let offset = width / 2.0;
        Some(Paths {
            outward,
            entry: middle + towards_d * offset,
            exit: middle + towards_b * offset,
            width,
            air_entry: centre + towards_d * door,
            air_exit: centre + towards_b * door,
        })
    }

    /// The paths of `tunnel`, a placed Tunnel, at the tier it has (`network::admits` reads the same: an upgrade
    /// changes the widths when it completes).
    pub fn of_object(tunnel: &Object) -> Option<Paths> {
        let tier = tunnel.tunnel.as_ref()?.tier;
        Paths::of(tunnel.kind, tunnel.placement.as_ref()?, tier)
    }

    /// The entry path, as every way in is ([`EntryPath`]), with the air entry door.
    pub fn entry_path(&self) -> EntryPath {
        EntryPath {
            outward: self.outward,
            spot: self.entry,
            standoff: 0.0,
            air_door: Some(self.air_entry),
        }
    }

    /// Where an entering unit with half extents `half` walks to: on the entry path's spot, against the wall.
    pub fn entry_stand(&self, half: Vec2) -> Vec2 {
        self.entry_path().stand(half)
    }

    /// Where an ejected unit with half extents `half` appears: on the exit path's spot, against the wall.
    pub fn exit_stand(&self, half: Vec2) -> Vec2 {
        let exit = EntryPath {
            spot: self.exit,
            ..self.entry_path()
        };
        exit.stand(half)
    }

    /// Whether a unit with half extents `half` at `pos` has walked into the entry path ([`EntryPath::reached`]).
    pub fn reached_entry(&self, pos: Vec2, half: Vec2) -> bool {
        self.entry_path().reached(pos, half)
    }

    /// Where a unit that appeared at `stand` with no order walks to: `Tunnel::walk_out_su`.
    pub fn walk_out(&self, stand: Vec2) -> Vec2 {
        stand + self.outward * rules().tuning.tunnel.walk_out_su
    }

    /// Where a wheeled or tracked vehicle that appeared at `stand` with no order drives to: `Tunnel::vehicle_clear_gu`
    /// on from the end of its walk out ([`Paths::walk_out`]).
    pub fn vehicle_stop(&self, stand: Vec2) -> Vec2 {
        self.walk_out(stand) + self.outward * (rules().tuning.tunnel.vehicle_clear_gu * SU_PER_GU)
    }
}

/// The width of each of a Tunnel's two paths at tier `tier`, space units: `Tunnel::path_width_su` at Tier 1,
/// `Tunnel::wide_path_width_su` from Tier 2.
pub fn path_width(tier: u8) -> f32 {
    let tuning = &rules().tuning.tunnel;
    if tier >= 2 {
        tuning.wide_path_width_su
    } else {
        tuning.path_width_su
    }
}

/// Whether an aircraft centred on `pos` is over the air door centred on `door` (module docs): within
/// `Tunnel::air_door_radius_su` of its centre.
pub fn over_door(door: Vec2, pos: Vec2) -> bool {
    let radius = rules().tuning.tunnel.air_door_radius_su;
    pos.distance_squared(door) <= radius * radius
}

/// Whether an aircraft of `kind` centred on `pos`, its mover `mover`, is at the air entry door centred on `door` for
/// its descent to begin (`Sim::step_entries`): [`over_door`], and a Glider stopped over it at its landing approach's end
/// (`Mover::is_over`; `systems/mechanics/aircraft_landing.md > Vertical`).
pub fn at_air_door(kind: ObjectKind, pos: Vec2, mover: Option<&Mover>, door: Vec2) -> bool {
    over_door(door, pos) && (!glides(kind) || mover.is_some_and(Mover::is_over))
}

/// Whether a unit of `kind` is a Glider, which flies a landing approach to an air entry door (`orders::enter`).
pub fn glides(kind: ObjectKind) -> bool {
    kind.def().unit.as_ref().is_some_and(|unit| unit.glides())
}

/// Where at the air door centred on `door` an aircraft whose box has the half extents `half` comes out or goes in: the
/// door's centre, or, where a tuned `Tunnel::air_door_offset_su` puts the box past the map's edge, the point nearest it
/// at which the box lies on the map, where its flight there ends too (`paths::serve`). With the built-in offset a
/// door's centre lies at least 76 su inside its Tunnel's footprint, so on the map for any box up to 152 su across.
pub fn door_spot(map: &Map, door: Vec2, half: Vec2) -> Vec2 {
    map.clamp_box(door, half)
}

/// The way into a structure that units Enter (`systems/controls/commands.md > Enter`): a spot on the line of the side
/// units go in by, and the direction out of that side. A Tunnel's is its entry path on Side A ([`Paths::entry_path`]);
/// a building that holds units has one in the middle of its entrance side (`holding::entry_path`). The Enter order
/// walks to it (`orders::enter`) and the step right after 5a takes in the units that reached it (`Sim::step_entries`),
/// one rule for both. A Tunnel's has its air entry door too, the way its aircraft go in.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EntryPath {
    /// The unit vector out of the side.
    pub outward: Vec2,
    /// The spot, on the side's line.
    pub spot: Vec2,
    /// How far clear of the wall an entering unit's walk ends ([`EntryPath::stand`]), space units: none for a
    /// Tunnel's, whose units walk up against it; `Holding::entry_standoff_su` for a building that holds units.
    pub standoff: f32,
    /// The centre of the air entry door an air unit goes in by ([`Paths::air_entry`]): a Tunnel's; `None` for
    /// a building that holds units, which takes no air unit in.
    pub air_door: Option<Vec2>,
}

impl EntryPath {
    /// The entry path of `target`: a placed Tunnel's ([`Paths::of_object`]), or a placed building's that holds units
    /// (`holding::entry_path`); `None` for anything else.
    pub fn of_object(target: &Object) -> Option<EntryPath> {
        match Paths::of_object(target) {
            Some(paths) => Some(paths.entry_path()),
            None => crate::holding::entry_path(target),
        }
    }

    /// Where an entering unit with half extents `half` walks to: on the spot, "just outside" the side, its box
    /// [`EntryPath::standoff`] clear of the wall (against it, for a Tunnel).
    pub fn stand(&self, half: Vec2) -> Vec2 {
        self.spot + self.outward * (self.outward.abs().dot(half) + WALL_CLEARANCE + self.standoff)
    }

    /// Whether a unit with half extents `half` at `pos` has walked into the path: its box is within
    /// `Tunnel::entry_reach_su` of the spot.
    pub fn reached(&self, pos: Vec2, half: Vec2) -> bool {
        let apart = (pos - self.spot).abs() - half;
        apart.max(Vec2::ZERO).length() <= rules().tuning.tunnel.entry_reach_su
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Rotation;
    use crate::scenario::BuildingOrientation;
    use crate::units::TilePos;
    const WIDTH_TIER_1_SU: f32 = crate::tuning::tunnel::BUILTIN.path_width_su;
    const WIDTH_TIER_2_SU: f32 = crate::tuning::tunnel::BUILTIN.wide_path_width_su;
    const DOOR_OFFSET_SU: f32 = crate::tuning::tunnel::BUILTIN.air_door_offset_su;

    fn tunnel_at(rotation: Rotation, flip_h: bool) -> Placement {
        let turned = BuildingOrientation {
            rotation,
            flip_h,
            flip_v: false,
        };
        Placement {
            rotation: turned.rotation,
            flip_h: turned.flip_h,
            ..Placement::new(TilePos::new(4, 4), ObjectKind::Tunnel.def().footprint)
        }
    }

    /// Unturned, Side A is the top; the exit path is its half nearer Side B (east), the entry path the half nearer Side
    /// D (west). The footprint covers tiles 4..8, so the side's line is y = 256 and its middle x = 384. Each path's
    /// spot is the middle of its width, from the side's middle towards its corner: at Tier 1 a square wide, at Tier 2
    /// and Tier 3 wider. The air doors lie on the line across the middle of the roof, y = 384, the exit's 52 su east of
    /// the centre and the entry's 52 su west, each its 24 su about it.
    #[test]
    fn the_exit_is_nearer_b_and_the_entry_nearer_d() {
        for (tier, width) in [(1, 64.0), (2, 96.0), (3, 96.0)] {
            let paths = Paths::of(ObjectKind::Tunnel, &tunnel_at(Rotation::R0, false), tier).unwrap();
            assert_eq!(paths.width, width, "Tier {tier}");
            assert_eq!(paths.exit, Vec2::new(384.0 + width / 2.0, 256.0), "Tier {tier}");
            assert_eq!(paths.entry, Vec2::new(384.0 - width / 2.0, 256.0), "Tier {tier}");
            assert!(width <= 128.0, "within its half, at most two squares");
        }
        assert_eq!(
            (path_width(1), path_width(2), path_width(3)),
            (WIDTH_TIER_1_SU, WIDTH_TIER_2_SU, WIDTH_TIER_2_SU)
        );
        let paths = Paths::of(ObjectKind::Tunnel, &tunnel_at(Rotation::R0, false), 1).unwrap();
        assert_eq!(paths.outward, Vec2::new(0.0, -1.0));
        assert_eq!(
            (paths.air_exit, paths.air_entry),
            (Vec2::new(436.0, 384.0), Vec2::new(332.0, 384.0))
        );
        assert!(over_door(paths.air_entry, Vec2::new(332.0 + 24.0, 384.0)));
        assert!(!over_door(paths.air_entry, Vec2::new(332.0 + 24.1, 384.0)));
        assert!(over_door(paths.air_exit, Vec2::new(436.0 - 16.0, 384.0 + 16.0)));
        assert!(
            !over_door(paths.air_entry, paths.air_exit),
            "the exit door is no way in"
        );
        // A unit of a 36 su box stands with its box against the wall.
        let half = Vec2::splat(18.0);
        assert_eq!(paths.exit_stand(half), Vec2::new(416.0, 256.0 - 18.0 - WALL_CLEARANCE));
        assert_eq!(paths.entry_stand(half), Vec2::new(352.0, 256.0 - 18.0 - WALL_CLEARANCE));
        assert!(paths.reached_entry(paths.entry_stand(half), half));
        assert!(
            !paths.reached_entry(paths.exit_stand(half), half),
            "the exit is no way in"
        );
        assert_eq!(
            paths.walk_out(paths.exit_stand(half)).y,
            256.0 - 18.0 - WALL_CLEARANCE - 64.0
        );
        assert_eq!(paths.entry_path().air_door, Some(paths.air_entry));
    }

    /// In each of the 8 orientations, at each tier, the two spots lie on the side A faces, the exit towards B and the
    /// entry towards D;
    /// and the two air doors on the roof's middle line across from D to B, the exit's towards B and the entry's towards
    /// D.
    #[test]
    fn the_paths_turn_and_flip_with_the_tunnel() {
        let centre = Vec2::new(384.0, 384.0);
        for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
            for flip_h in [false, true] {
                let placement = tunnel_at(rotation, flip_h);
                let letters = sides(ObjectKind::Tunnel, placement.orientation()).unwrap();
                let facing = |letter| {
                    let (x, y) = DIRECTIONS[letters.iter().position(|&l| l == letter).unwrap()];
                    Vec2::new(x as f32, y as f32)
                };
                let paths = Paths::of(ObjectKind::Tunnel, &placement, 1).unwrap();
                assert_eq!(paths.outward, facing(SideLetter::A), "{rotation:?} {flip_h}");
                for (tier, width) in [(1, WIDTH_TIER_1_SU), (2, WIDTH_TIER_2_SU)] {
                    let paths = Paths::of(ObjectKind::Tunnel, &placement, tier).unwrap();
                    for (spot, towards) in [(paths.exit, SideLetter::B), (paths.entry, SideLetter::D)] {
                        let from_centre = spot - centre;
                        assert_eq!(from_centre.dot(paths.outward), 128.0, "on Side A's line");
                        assert_eq!(
                            from_centre.dot(facing(towards)),
                            width / 2.0,
                            "{rotation:?} {flip_h} Tier {tier}"
                        );
                    }
                }
                for (door, towards) in [(paths.air_exit, SideLetter::B), (paths.air_entry, SideLetter::D)] {
                    assert_eq!(door - centre, facing(towards) * DOOR_OFFSET_SU, "{rotation:?} {flip_h}");
                }
            }
        }
        // Nothing but a Tunnel has the two paths.
        let hideout = Placement::new(TilePos::new(0, 0), ObjectKind::Hideout.def().footprint);
        assert_eq!(Paths::of(ObjectKind::Hideout, &hideout, 1), None);
    }
}
