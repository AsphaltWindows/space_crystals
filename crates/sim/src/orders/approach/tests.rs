//! The approach planner's tests: one per rule of its module docs, and its cost, measured (ignored: run it with
//! `--ignored --nocapture`).

use super::*;
use crate::nav::{self, NavRules};
use crate::units::gu;

/// A map `w` by `h` tiles, open but for the tiles `wall` holds (column, row), cliffs.
fn map(w: i32, h: i32, wall: impl Fn(i32, i32) -> bool) -> Map {
    let rows: Vec<String> = (0..h)
        .map(|y| (0..w).map(|x| if wall(x, y) { 'c' } else { '.' }).collect())
        .collect();
    Map::from_ascii(&rows.join("\n")).unwrap()
}

/// The centre of tile (`x`, `y`).
fn at(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

/// A unit of `kind` at `pos`, facing `facing`, with its type's movement numbers.
fn base(kind: ObjectKind, pos: Vec2, facing: f32) -> Base {
    let movement = kind.def().unit.as_ref().unwrap().movement;
    Base {
        kind,
        pos,
        facing,
        moves_by: movement,
    }
}

/// Its attack and its turret's attributes.
fn weapon(kind: ObjectKind) -> (AttackAttrs, TurretAttrs) {
    let unit = kind.def().unit.as_ref().unwrap();
    (unit.attack.unwrap(), unit.turret.unwrap())
}

/// The grid a unit of `kind` plans on over `map`.
fn grid(kind: ObjectKind, map: &Map) -> NavGrid {
    let def = kind.def();
    let class = def.unit.as_ref().unwrap().nav_class().unwrap();
    NavGrid::build(
        map,
        class,
        nav::size_class(def.silhouette().unwrap()),
        &[],
        NavRules::default(),
    )
}

/// The plan of `base` on `shape` over `map` and `grid`, attacking with `weapon`, no leash, driving at most `within`
/// ticks, and the tiles its search expanded.
fn search_on(
    base: &Base,
    (attack, turret): (AttackAttrs, TurretAttrs),
    shape: Shape,
    map: &Map,
    grid: &NavGrid,
    within: f32,
) -> (Option<Plan>, u32) {
    let target = Target {
        shape,
        elevation: Elevation::ground(map, shape.centre()),
    };
    search(base, &attack, &turret, &target, map, grid, Leash::Free, within)
}

/// [`search_on`] the grid `base` plans on, with no bound.
fn planned_with(base: &Base, weapon: (AttackAttrs, TurretAttrs), shape: Shape, map: &Map) -> (Option<Plan>, u32) {
    search_on(base, weapon, shape, map, &grid(base.kind, map), f32::INFINITY)
}

/// The ticks `base` takes to drive across `tiles` tiles straight on at its top speed.
fn drive(base: &Base, tiles: f32) -> f32 {
    tiles * SU_PER_GU / base.moves_by.max_speed()
}

/// The tiles within `tiles` tiles' drive of a tile on an open map, at the path step costs.
fn tiles_within(tiles: i32) -> usize {
    let paths = &rules().tuning.paths;
    let cost = |dx: i32, dy: i32| {
        let (lo, hi) = (dx.abs().min(dy.abs()) as u32, dx.abs().max(dy.abs()) as u32);
        lo * paths.diagonal_cost + (hi - lo) * paths.step_cost
    };
    let span = -tiles..=tiles;
    span.clone()
        .flat_map(|dx| span.clone().map(move |dy| (dx, dy)))
        .filter(|&(dx, dy)| cost(dx, dy) <= tiles as u32 * paths.step_cost)
        .count()
}

/// [`planned_with`] its own weapon.
fn planned(base: &Base, shape: Shape, map: &Map) -> (Option<Plan>, u32) {
    planned_with(base, weapon(base.kind), shape, map)
}

/// A Lancer standing at `pos`, as a target.
fn lancer_at(pos: Vec2) -> Shape {
    Shape::silhouette(ObjectKind::Lancer, pos, 0.0)
}

/// The heading `plan` arrives with, before its turn there.
fn arrival(plan: &Plan) -> f32 {
    math::wrap_angle(plan.heading - plan.turn)
}

/// How far `heading` must turn to face `shape`'s centre squarely from `from`, radians.
fn to_face(heading: f32, from: Vec2, shape: &Shape) -> f32 {
    math::wrap_angle(math::vector_angle(shape.centre() - from) - heading).abs()
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place: a Lancer with a target
/// in Range beside it, out of its 30° arc, turns where it stands until part of the target is in its arc, less than
/// facing it squarely; the turn is all the time it takes, and the search expands its own tile only.
#[test]
fn a_lancer_beside_its_target_turns_in_place_the_turn_its_cost() {
    let map = map(24, 24, |_, _| false);
    let lancer = base(ObjectKind::Lancer, at(10, 10), 0.0);
    let target = lancer_at(at(10, 12));
    let (plan, expanded) = planned(&lancer, target, &map);
    let plan = plan.expect("a plan");
    assert_eq!(plan.to, None, "it turns where it stands: {plan:?}");
    let (_, turret) = weapon(ObjectKind::Lancer);
    assert!(turret::in_arc(&turret, plan.heading, lancer.pos, &target), "{plan:?}");
    assert!(
        !turret::in_arc(&turret, lancer.facing, lancer.pos, &target),
        "out of its arc before"
    );
    assert!(
        plan.turn > 0.0 && plan.turn < to_face(lancer.facing, lancer.pos, &target),
        "{plan:?}"
    );
    assert_eq!(plan.ticks, plan.turn / movement::turn_rate(&lancer.moves_by));
    assert_eq!(expanded, 1);
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, it needn't face the target squarely: a
/// Laser Battery driving past a Factory out of its Range stops on the band with part of the Factory in its 30° arc,
/// having turned less than facing the Factory's centre would take.
#[test]
fn a_laser_battery_passing_a_factory_puts_part_of_it_in_its_arc_turning_less_than_to_face_it() {
    let map = map(40, 32, |_, _| false);
    let battery = base(ObjectKind::LaserBattery, at(4, 10), 0.0);
    let factory = Shape::rect(at(20, 16), Vec2::splat(1.5 * SU_PER_GU));
    let (plan, _) = planned(&battery, factory, &map);
    let plan = plan.expect("a plan");
    let spot = plan.to.expect("it drives to the band");
    let (attack, turret) = weapon(ObjectKind::LaserBattery);
    let silhouette = Shape::silhouette(ObjectKind::LaserBattery, spot, plan.heading);
    let ground = Elevation::ground(&map, spot);
    assert!(reaches(&attack, &silhouette, ground, &factory, ground), "{plan:?}");
    assert!(turret::in_arc(&turret, plan.heading, spot, &factory), "{plan:?}");
    assert!(plan.turn.abs() < to_face(arrival(&plan), spot, &factory), "{plan:?}");
}

/// The search drives round a wall: with a wall between the unit and the near side of the band, it goes round the
/// wall's end to the side of the band it can reach, a longer drive than in the open.
#[test]
fn a_wall_before_the_near_side_of_the_band_sends_it_round_to_the_reachable_side() {
    let target = lancer_at(at(30, 30));
    let lancer = base(ObjectKind::Lancer, at(10, 30), 0.0);
    let (open, _) = planned(&lancer, target, &map(64, 64, |_, _| false));
    let open = open.expect("a plan in the open");
    let near = open.to.expect("it drives in the open");
    assert!(
        near.x < target.centre().x && (near.y - target.centre().y).abs() < SU_PER_GU,
        "{open:?}"
    );
    let walled = map(64, 64, |x, y| x == 20 && y <= 44);
    let (plan, _) = planned(&lancer, target, &walled);
    let plan = plan.expect("a plan round the wall");
    let spot = plan.to.expect("it drives round");
    assert!(
        spot.y > target.centre().y + SU_PER_GU,
        "the side the wall's end opens on: {plan:?}"
    );
    assert!(plan.ticks > open.ticks, "{plan:?} after {open:?}");
    let (_, turret) = weapon(ObjectKind::Lancer);
    assert!(turret::in_arc(&turret, plan.heading, spot, &target), "{plan:?}");
}

/// `UnitBaseDef::can_turn_in_place`: a base that can't turn in place, beside a target out of its arc, doesn't turn
/// where it stands; it drives to a tile it arrives at with part of the target in its arc, and turns none there.
#[test]
fn a_base_that_can_t_turn_in_place_counts_only_the_headings_it_arrives_with() {
    let map = map(24, 24, |_, _| false);
    let wheeled = base(ObjectKind::Seeker, at(10, 10), 0.0);
    assert!(
        !ObjectKind::Seeker
            .def()
            .unit
            .as_ref()
            .unwrap()
            .base_def()
            .can_turn_in_place
    );
    let target = lancer_at(at(10, 12));
    let (plan, _) = planned_with(&wheeled, weapon(ObjectKind::Lancer), target, &map);
    let plan = plan.expect("a plan");
    let spot = plan.to.expect("it drives");
    assert_eq!(plan.turn, 0.0, "{plan:?}");
    let (_, turret) = weapon(ObjectKind::Lancer);
    assert!(turret::in_arc(&turret, plan.heading, spot, &target), "{plan:?}");
}

/// No candidate: shut in where no tile has the target in Range, a unit has no plan.
#[test]
fn no_band_tile_within_reach_no_plan() {
    let walled_in =
        |x: i32, y: i32| (7..=13).contains(&x) && (7..=13).contains(&y) && (x == 7 || x == 13 || y == 7 || y == 13);
    let map = map(48, 24, walled_in);
    let lancer = base(ObjectKind::Lancer, at(10, 10), 0.0);
    let (plan, expanded) = planned(&lancer, lancer_at(at(40, 10)), &map);
    assert_eq!(plan, None);
    assert!(expanded <= 25, "only the tiles inside: {expanded}");
}

/// MinRange (`systems/combat.md > Range Measurement`): a Hand of Heaven too close to its target drives out to a tile
/// beyond its MinRange, never one inside it.
#[test]
fn a_tile_inside_min_range_is_never_picked() {
    let map = map(40, 40, |_, _| false);
    let (attack, _) = weapon(ObjectKind::HandOfHeaven);
    assert!(attack.min_range > 0.0);
    let target = lancer_at(at(20, 20));
    for (x, y, facing) in [(20, 22, 0.0), (21, 20, math::TAU / 4.0), (18, 18, 2.0)] {
        let hand = base(ObjectKind::HandOfHeaven, at(x, y), facing);
        let (plan, _) = planned(&hand, target, &map);
        let plan = plan.expect("a plan");
        let spot = plan.to.expect("it drives out");
        assert!(
            target.distance_to(spot) >= gu(attack.min_range),
            "{plan:?} from {x}, {y}"
        );
    }
}

/// The search's stop: it expands no tile farther to drive to than its best candidate's time, so a unit near the
/// band expands a small part of what one far from it does.
#[test]
fn a_plan_near_the_band_expands_far_fewer_tiles_than_one_far_from_it() {
    let map = map(64, 24, |_, _| false);
    let target = lancer_at(at(56, 12));
    let near = base(ObjectKind::Lancer, at(50, 12), math::TAU / 4.0);
    let far = base(ObjectKind::Lancer, at(20, 12), math::TAU / 4.0);
    let ((near_plan, near_tiles), (far_plan, far_tiles)) = (planned(&near, target, &map), planned(&far, target, &map));
    assert!(near_plan.is_some() && far_plan.is_some());
    assert!(near_tiles * 10 < far_tiles, "{near_tiles} near, {far_tiles} far");
}

/// The bound: a band farther to drive to than the most the caller will pay gives no plan, the search expanding no
/// more than the tiles within that drive (here ten tiles', the band some forty tiles off); with no bound, the same band
/// gives one.
#[test]
fn a_band_beyond_the_bound_gives_no_plan_expanding_only_the_tiles_within_it() {
    let map = map(64, 24, |_, _| false);
    let target = lancer_at(at(56, 12));
    let lancer = base(ObjectKind::Lancer, at(10, 12), 0.0);
    let (unbounded, _) = planned(&lancer, target, &map);
    let within = drive(&lancer, 10.0);
    assert!(unbounded.is_some_and(|plan| plan.ticks > within), "{unbounded:?}");
    let grid = grid(ObjectKind::Lancer, &map);
    let (plan, expanded) = search_on(&lancer, weapon(ObjectKind::Lancer), target, &map, &grid, within);
    assert_eq!(plan, None);
    let inside = tiles_within(10);
    assert!(
        expanded as usize <= inside,
        "{expanded} expanded, {inside} within the bound"
    );
}

/// The start turn, counted in the drive: with a wall straight across between a Lancer and its target, the band round
/// the wall's east end and round its west end are the same path away, the map the same either side; facing east, it
/// goes round the east end, its first step straight on, and facing west round the west end.
#[test]
fn of_two_band_tiles_the_same_path_away_it_takes_the_one_ahead() {
    let map = map(33, 32, |x, y| y == 16 && (10..=22).contains(&x));
    let target = lancer_at(at(16, 8));
    for (facing, east) in [(0.0, true), (math::TAU / 2.0, false)] {
        let lancer = base(ObjectKind::Lancer, at(16, 18), facing);
        let (plan, _) = planned(&lancer, target, &map);
        let spot = plan.expect("a plan").to.expect("it drives round");
        assert_eq!(spot.x > lancer.pos.x, east, "facing {facing}: {plan:?}");
        assert!(spot.y < at(16, 16).y, "past the wall: {plan:?}");
    }
}

/// The cost, measured: the tiles a plan expands and its time in this build, for a Lancer, a Laser Battery and a Hand
/// of Heaven 5, 10, 20 and 40 tiles from a target, in the open and behind a wall across the way 2 tiles before it,
/// with no bound; and 40 tiles from it in the open, bound to 20 tiles' drive, no band within that.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
#[expect(
    clippy::disallowed_methods,
    reason = "a measurement has to read the clock; the sim itself never does"
)]
fn the_planner_s_cost() {
    const RUNS: u32 = 20;
    let target = lancer_at(at(80, 50));
    for kind in [ObjectKind::Lancer, ObjectKind::LaserBattery, ObjectKind::HandOfHeaven] {
        let bound = drive(&base(kind, at(0, 0), 0.0), 20.0);
        let mut cases = Vec::new();
        for distance in [5, 10, 20, 40] {
            for (setting, wall) in [("open", None), ("behind a wall", Some(80 - distance + 2))] {
                cases.push((distance, setting, wall, f32::INFINITY));
            }
        }
        cases.push((40, "bound to 20 tiles' drive", None, bound));
        for (distance, setting, wall, within) in cases {
            let map = map(100, 100, |wx, wy| Some(wx) == wall && (wy - 50).abs() <= 10);
            let (unit, grid) = (base(kind, at(80 - distance, 50), math::TAU / 4.0), grid(kind, &map));
            let started = std::time::Instant::now();
            let mut result = (None, 0);
            for _ in 0..RUNS {
                result = search_on(&unit, weapon(kind), target, &map, &grid, within);
            }
            let micros = started.elapsed().as_secs_f64() * 1e6 / f64::from(RUNS);
            let (plan, expanded) = result;
            let way = plan.map_or(
                "none",
                |plan| if plan.to.is_some() { "drives" } else { "turns in place" },
            );
            println!("{kind:?} {distance} tiles, {setting}: {expanded} tiles, {micros:.0} us a plan, {way}");
        }
    }
}
