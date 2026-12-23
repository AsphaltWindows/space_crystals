//! The edge rule's own cases (`core/vision.md > Visible > Objects seen by their edge`). The eyes are Field
//! Engineers, whose SightRange of 5 (`factions/gdo/units/field_engineer.md`) the distances are counted on, and the
//! objects they look at are Field Engineers too, whose edge lies their Silhouette's half width from their centre.

use glam::Vec2;

use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::shape::Shape;
use crate::tech_effects::TechEffects;
use crate::units::{Tick, gu};
use crate::vision::{VisibilityState, Vision};

const FOG_DELAY_TICKS: Tick = crate::tuning::vision::BUILTIN.fog_delay_ticks;
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The eyes' SightRange, grid units.
const SIGHT: f32 = 5.0;

fn object(id: u32, kind: ObjectKind, owner: Option<PlayerId>, pos: Vec2) -> Object {
    Object {
        tunnel: crate::tunnel::fresh(kind),
        ..Object::new(ObjectId(id), kind, owner, pos)
    }
}

/// Half the width of a Field Engineer's Silhouette, space units: how far its edge lies from its centre.
fn half_width() -> f32 {
    Shape::of(&object(0, ObjectKind::FieldEngineer, None, Vec2::ZERO))
        .bound_half()
        .x
}

/// Player 2's Field Engineer whose near edge lies `edge` space units east of `eye` (west where it is below 0).
fn target(eye: Vec2, edge: f32) -> Object {
    let centre = eye + Vec2::new(edge + edge.signum() * half_width(), 0.0);
    object(2, ObjectKind::FieldEngineer, Some(P2), centre)
}

/// Player 1's eye at `eye` and [`target`]`(eye, edge)` on `map`, after an update: whether player 1 sees the target,
/// and the best state of its tiles.
fn look(map: &Map, eye: Vec2, edge: f32) -> (bool, VisibilityState) {
    let mut vision = Vision::new(map, [P1, P2]);
    let target = target(eye, edge);
    let scout = object(1, ObjectKind::FieldEngineer, Some(P1), eye);
    vision.update(map, [&scout, &target], 0, &TechEffects::NONE);
    let p1 = vision.player(P1).unwrap();
    (p1.sees(&target), p1.tiles_object_state(&target))
}

/// 30 × 5 tiles: corners 0 to 10 at height 0 and 11 on at height 1, so tiles 0 to 9 at level 0, tile 10 a ramp and
/// tiles 11 on at level 1 (`core/map.md > Elevation > Elevation level`).
fn cliff() -> Map {
    let tiles = vec![".".repeat(30); 5].join("\n");
    let corners = vec![format!("{}{}", "0".repeat(11), "1".repeat(20)); 6].join("\n");
    Map::from_ascii(&format!("{tiles}\n\n{corners}")).unwrap()
}

/// The eye stands on a tile's west edge (x 15 gu), so an edge 5 gu east or west lies on a tile's edge too, on a tile
/// whose centre is 5.5 gu away: only the edge sees it. At the SightRange, the boundary included, it is seen; one space
/// unit beyond, not.
#[test]
fn an_edge_at_the_sight_range_is_seen_and_one_beyond_is_not() {
    let map = Map::new(30, 12);
    let eye = Vec2::new(gu(15.0), gu(5.5));
    let (seen, tiles) = look(&map, eye, gu(SIGHT));
    assert!(seen, "its edge at 5 gu");
    assert_eq!(tiles, VisibilityState::Unexplored, "its tile's centre at 5.5 gu");
    assert_eq!(look(&map, eye, gu(SIGHT) + 1.0), (false, VisibilityState::Unexplored));
    assert_eq!(
        look(&map, eye, -gu(SIGHT)),
        (true, VisibilityState::Unexplored),
        "west, 5 gu"
    );
}

/// The ElevationModifier (`core/vision.md > ElevationModifier`) by the same rule as the tiles'. Up the cliff, from
/// level 0 (x 8 gu) to level 1, the eye sees 5 − 1 = 4 gu: an edge at x 12 gu is seen, one space unit beyond not.
/// Down it, from level 1 (x 14 gu) to level 0, it sees 5 + 1 = 6 gu: an edge at x 8 gu is seen, one beyond not. Each
/// target's tile centre is half a tile farther, so its tiles stay unseen.
#[test]
fn up_a_cliff_the_eye_sees_one_grid_unit_less_and_down_one_more() {
    let map = cliff();
    let up = Vec2::new(gu(8.0), gu(2.5));
    assert_eq!(look(&map, up, gu(SIGHT - 1.0)), (true, VisibilityState::Unexplored));
    assert!(!look(&map, up, gu(SIGHT - 1.0) + 1.0).0);
    let down = Vec2::new(gu(14.0), gu(2.5));
    assert_eq!(look(&map, down, -gu(SIGHT + 1.0)), (true, VisibilityState::Unexplored));
    assert!(!look(&map, down, -gu(SIGHT + 1.0) - 1.0).0);
}

/// A hidden object needs detection still: player 2's Mine (`ObjectDef::mine`), its centre 4 gu from the eye, isn't
/// reached, and isn't seen, while a Field Engineer of theirs in the same place is.
#[test]
fn a_hidden_object_undetected_is_not_seen_by_its_edge() {
    let map = Map::new(30, 12);
    let eye = Vec2::new(gu(5.0), gu(5.5));
    let place = eye + Vec2::new(gu(4.0), 0.0);
    let mine = object(2, ObjectKind::Mine, Some(P2), place);
    let unit = object(3, ObjectKind::FieldEngineer, Some(P2), place);
    let scout = object(1, ObjectKind::FieldEngineer, Some(P1), eye);
    let mut vision = Vision::new(&map, [P1, P2]);
    vision.update(&map, [&scout, &mine, &unit], 0, &TechEffects::NONE);
    let p1 = vision.player(P1).unwrap();
    assert!(!p1.sees_edge(mine.id) && !p1.sees(&mine), "the mine");
    assert!(p1.sees_edge(unit.id) && p1.sees(&unit), "the unit");
}

/// The fog delay (`core/vision.md > Visible > Objects seen by their edge`, as `core/vision.md > Visible > Fog delay`):
/// the target's edge at the SightRange is reached in tick 0, the last; from tick 1 on it lies one space unit beyond.
/// It is seen at the end of ticks 1 to `FOG_DELAY_TICKS`, the delay's last, and not at the end of the tick after. The
/// vision's invariant holds at each.
#[test]
fn an_edge_that_leaves_stays_seen_for_the_fog_delay() {
    let map = Map::new(30, 12);
    let eye = Vec2::new(gu(5.0), gu(5.5));
    let scout = object(1, ObjectKind::FieldEngineer, Some(P1), eye);
    let mut target = target(eye, gu(SIGHT));
    let mut vision = Vision::new(&map, [P1, P2]);
    let step = |vision: &mut Vision, target: &Object, tick: Tick| {
        vision.update(&map, [&scout, target], tick, &TechEffects::NONE);
        vision.check(&map, [&scout, target], tick, &TechEffects::NONE).unwrap();
        vision.player(P1).unwrap().sees(target)
    };
    assert!(step(&mut vision, &target, 0));
    target.pos.x += 1.0;
    for tick in 1..=FOG_DELAY_TICKS {
        assert!(step(&mut vision, &target, tick), "the end of tick {tick}");
    }
    assert!(vision.player(P1).unwrap().tiles_object_state(&target) != VisibilityState::Visible);
    assert!(
        !step(&mut vision, &target, FOG_DELAY_TICKS + 1),
        "the tick after the delay"
    );
}
