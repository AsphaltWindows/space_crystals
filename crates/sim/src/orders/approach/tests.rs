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

/// A unit of `kind` at `pos`, facing `facing`, with its type's movement numbers and Pursuit braking's margin at them.
fn base(kind: ObjectKind, pos: Vec2, facing: f32) -> Base {
    let movement = kind.def().unit.as_ref().unwrap().movement;
    Base {
        kind,
        pos,
        facing,
        moves_by: movement,
        momentum: Vec2::ZERO,
        speed_factor: 1.0,
        on: On::Other,
        rest: None,
        stopping: movement::Stop::default(),
        margin: movement.max_speed() * rules().tuning.orders.pursuit_margin_ticks as f32,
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

/// The way of `base` to `shape` over `map` and `grid` by its tiles alone (no chase weighed), attacking with `weapon`,
/// no leash, driving at most `within` ticks, and the tiles (or nodes) its search expanded.
fn searched(
    base: &Base,
    (attack, turret): (AttackAttrs, TurretAttrs),
    shape: Shape,
    map: &Map,
    grid: &NavGrid,
    within: f32,
) -> (Option<Way>, u32) {
    let target = Target {
        id: None,
        shape,
        elevation: Elevation::ground(map, shape.centre()),
        motion: Vec2::ZERO,
    };
    search(base, &attack, &turret, &target, map, grid, Leash::Free, within, false)
}

/// [`searched`]'s plan.
fn search_on(
    base: &Base,
    weapon: (AttackAttrs, TurretAttrs),
    shape: Shape,
    map: &Map,
    grid: &NavGrid,
    within: f32,
) -> (Option<Plan>, u32) {
    let (way, expanded) = searched(base, weapon, shape, map, grid, within);
    (way.map(|way| way.plan), expanded)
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
    assert_eq!(plan.ticks, (plan.turn / movement::turn_rate(&lancer.moves_by)).ceil());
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

/// The radius `base` turns on as it drives at its MaxSpeed, su.
fn radius(base: &Base) -> f32 {
    base.moves_by.max_speed() / turn_rate_driving(&base.moves_by)
}

/// The way of an Assault Bike facing east from tile (`x`, `y`) to a Drone at tile (`tx`, `ty`), on an open map, and
/// the points it drives through: where it stands, then its tiles' centres on its grid (`NavGrid::center`; its 72 su
/// length plans on two tiles' clearance, whose centres are the tiles' corners).
fn bike_way(x: i32, y: i32, tx: i32, ty: i32) -> (Base, Shape, Way, Vec<Vec2>) {
    let map = map(24, 24, |_, _| false);
    let bike = base(ObjectKind::AssaultBike, at(x, y), 0.0);
    let target = Shape::silhouette(ObjectKind::Drone, at(tx, ty), 0.0);
    let grid = grid(bike.kind, &map);
    let (way, _) = searched(&bike, weapon(bike.kind), target, &map, &grid, f32::INFINITY);
    let way = way.expect("a way");
    let tiles = way.tiles.iter().skip(1).map(|&tile| grid.center(tile));
    let points = std::iter::once(bike.pos).chain(tiles).collect();
    (bike, target, way, points)
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, for a base that can't turn in place
/// (`systems/units.md > FixedTurnRadiusMovement`): an Assault Bike facing east, a Drone three tiles south of it, in
/// Range and out of its arc, drives to a tile it arrives at with the Drone in its arc, turning none there; the turn it
/// made on the way takes at least its radius times that turn to drive.
#[test]
fn a_bike_drives_its_turn_on_its_radius_and_arrives_with_its_target_in_its_arc() {
    let (bike, target, way, _) = bike_way(6, 6, 6, 9);
    let plan = way.plan;
    let spot = plan.to.expect("it drives");
    assert_eq!(plan.turn, 0.0, "{plan:?}");
    let (_, turret) = weapon(bike.kind);
    assert!(turret::in_arc(&turret, plan.heading, spot, &target), "{plan:?}");
    let turned = math::wrap_angle(plan.heading - bike.facing).abs();
    assert!(turned > 0.0, "{plan:?}");
    assert!(
        plan.ticks >= radius(&bike) * turned / bike.moves_by.max_speed(),
        "{plan:?}, its radius {}",
        radius(&bike)
    );
}

/// `systems/units.md > FixedTurnRadiusMovement`: an Assault Bike facing east, a Drone three tiles behind it, drives a
/// way that turns round. No stretch of it turns more than the Bike turns over the stretch's length on its radius, but
/// for the half an eighth it may carry into the stretch from before it, none from its facing (module docs), so that
/// no step turns more than its radius allows; its U-turn is at least about twice its radius across, as a half circle
/// on it is: never tighter than its turning circle allows. It may swing wider: its way's end counts only where the
/// coast it ends its move with keeps the Drone in its arc (module docs). Its last step's direction is the heading it
/// fires from.
#[test]
fn a_bike_s_way_never_turns_more_in_a_step_than_its_radius_allows() {
    let (bike, _, way, points) = bike_way(12, 12, 9, 12);
    assert!(way.tiles.len() > 2, "{way:?}");
    // Each step's length and its turn from the heading before it.
    let mut heading = bike.facing;
    let steps: Vec<(f32, f32)> = points
        .windows(2)
        .map(|pair| {
            let step = pair[1] - pair[0];
            let direction = math::vector_angle(step);
            let turn = math::wrap_angle(direction - heading).abs();
            heading = direction;
            (step.length(), turn)
        })
        .collect();
    for from in 0..steps.len() {
        let carried = if from == 0 { 0.0 } else { std::f32::consts::FRAC_PI_8 };
        let (mut length, mut turned) = (0.0, 0.0);
        for &(step, turn) in &steps[from..] {
            (length, turned) = (length + step, turned + turn);
            assert!(
                turned <= length / radius(&bike) + carried + 1e-3,
                "from step {from}, a turn of {turned} in {length} su: {way:?}"
            );
        }
    }
    let turned: f32 = steps.iter().map(|&(_, turn)| turn).sum();
    assert!(turned >= std::f32::consts::FRAC_PI_2, "{way:?}");
    let across = points
        .iter()
        .map(|point| (point.y - bike.pos.y).abs())
        .fold(0.0, f32::max);
    assert!(
        across >= 2.0 * radius(&bike) - SU_PER_GU / 2.0,
        "{across} su across: {way:?}"
    );
    assert_eq!(heading, way.plan.heading, "{way:?}");
}

/// Steady plans (module docs), for a base that can't turn in place: an Assault Bike mid-curve on its way round to a
/// Drone behind it, at the tile its way turns at and facing halfway through that turn, keeps the way while its end is
/// still a firing position, priced as the rest of the path the mover drives ([`Base::rest`]) as it drives it: at rest
/// here, it pays for getting up to its MaxSpeed ([`Drive`]), and for no stop at the end: arriving with the Drone in its
/// arc, it is driven through its end. It isn't handed its tiles again. With the Drone moved ahead of it, out of Range
/// of that end and of where it stands but in its sight, it plans a new way (moved behind it out of Range of that end,
/// it would have none: its way round would take it out of its sight of the Drone, [`search`]).
#[test]
fn a_bike_mid_curve_on_its_way_keeps_it() {
    let (bike, target, _, centres) = bike_way(12, 12, 9, 12);
    let direction = |k: usize| math::vector_angle(centres[k + 1] - centres[k]);
    let k = (1..centres.len() - 2)
        .find(|&k| direction(k) != direction(k - 1))
        .expect("a turn");
    let facing = direction(k - 1) + math::wrap_angle(direction(k) - direction(k - 1)) / 2.0;
    let to = centres[centres.len() - 1];
    let length: f32 = centres[k..].windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let on_way = Base {
        on: On::To(to),
        rest: Some((length, direction(centres.len() - 2))),
        ..base(bike.kind, centres[k], facing)
    };
    let map = map(24, 24, |_, _| false);
    let grid = grid(bike.kind, &map);
    let (kept, _) = searched(&on_way, weapon(bike.kind), target, &map, &grid, f32::INFINITY);
    let kept = kept.expect("a way");
    assert_eq!(kept.plan.to, Some(to), "{kept:?}");
    assert!(kept.tiles.is_empty(), "{kept:?}");
    let drive = Drive::of(&on_way, bike.kind.def().unit.as_ref().unwrap(), &map);
    let ticks = length / bike.moves_by.max_speed() + drive.going_on;
    assert!((kept.plan.ticks - ticks).abs() < 1e-3, "{kept:?}, the rest {ticks}");
    let ahead = Shape::silhouette(ObjectKind::Drone, at(21, 9), 0.0);
    let (planned, _) = searched(&on_way, weapon(bike.kind), ahead, &map, &grid, f32::INFINITY);
    let planned = planned.expect("a way");
    assert!(planned.plan.to != Some(to) && !planned.tiles.is_empty(), "{planned:?}");
}

/// Steady plans (module docs), for a base that can't turn in place: an Assault Bike on the last stretch of its way
/// round to a Drone behind it, off that stretch's line as it comes out of its turn (facing halfway round from the
/// stretch before, the Drone not yet in its arc), arrives with the stretch's own heading wherever it stands
/// ([`Base::rest`]), so it keeps its way as it drives the stretch, priced as the rest of the path at its MaxSpeed, plus
/// getting up to that speed (at rest here, [`Drive`]), with no stop at the end: arriving with the Drone in its arc, it
/// is driven through its end.
#[test]
fn a_bike_on_its_last_stretch_keeps_its_way_s_price_as_it_drives() {
    let (bike, target, way, centres) = bike_way(12, 12, 9, 12);
    let [.., before, from, to] = centres[..] else {
        panic!("two stretches: {way:?}")
    };
    let (heading, turned_from) = (math::vector_angle(to - from), math::vector_angle(from - before));
    let facing = turned_from + math::wrap_angle(heading - turned_from) / 2.0;
    let side = Vec2::from_angle(heading).perp() * SU_PER_GU;
    let map = map(24, 24, |_, _| false);
    let grid = grid(bike.kind, &map);
    let mut mover = crate::mover::Mover::default();
    mover.go_to(MoveGoal::Point(to), None, 0);
    mover.follow_way(
        std::iter::once(bike.pos).chain(centres[1..].iter().copied()).collect(),
        to,
        0,
    );
    // Heading for the way's end.
    mover.next = u16::try_from(centres.len() - 1).unwrap();
    // Along the stretch and across it, a tile's fractions.
    for (along, across) in [(0.1, 0.4), (0.25, -0.3), (0.4, 0.2)] {
        let pos = from.lerp(to, along) + side * across;
        let unit = Unit {
            kind: bike.kind,
            pos,
            facing,
            moves_by: Some(bike.moves_by),
            ..crate::orders::tests::unit(&mut mover, None)
        };
        let on_way = Base::of(&unit, &map).expect("its movement numbers");
        assert_eq!(on_way.rest, Some((pos.distance(to), heading)), "at {pos}");
        let (kept, _) = searched(&on_way, weapon(bike.kind), target, &map, &grid, f32::INFINITY);
        let kept = kept.expect("a way");
        assert_eq!(
            (kept.plan.to, kept.plan.heading),
            (Some(to), heading),
            "at {pos}: {kept:?} {centres:?}"
        );
        assert!(kept.tiles.is_empty(), "at {pos}: {kept:?}");
        let drive = Drive::of(&on_way, bike.kind.def().unit.as_ref().unwrap(), &map);
        let ticks = pos.distance(to) / bike.moves_by.max_speed() + drive.going_on;
        assert!(
            (kept.plan.ticks - ticks).abs() < 1e-3,
            "at {pos}: {kept:?}, the rest {ticks}"
        );
    }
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
/// beyond its MinRange, never one inside it, measured as the approach measures Range, along the line to the target's
/// centre.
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
            Shape::point(spot).line_range_to(&target) >= gu(attack.min_range),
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
/// goes round the east end, and facing west round the west end. The wall is short enough that the way round either
/// end stays no farther from the target than the Lancer stands, as the planner keeps the target in its sight
/// ([`search`]).
#[test]
fn of_two_band_tiles_the_same_path_away_it_takes_the_one_ahead() {
    let map = map(33, 32, |x, y| y == 16 && (13..=19).contains(&x));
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

/// [`plan`]'s way of `base` to `shape`, going on by `motion` a tick, over `map`, attacking with its own weapon, no
/// leash, unbounded.
fn planned_moving(base: &Base, shape: Shape, motion: Vec2, map: &Map) -> Option<Way> {
    let (attack, turret) = weapon(base.kind);
    let grid = grid(base.kind, map);
    plan(
        base,
        &attack,
        &turret,
        &object(shape, motion, map),
        map,
        &grid,
        Leash::Free,
        f32::INFINITY,
    )
}

/// An object of `shape`, going on by `motion` a tick, on `map`.
fn object(shape: Shape, motion: Vec2, map: &Map) -> Target {
    Target {
        id: Some(crate::ids::ObjectId(2)),
        shape,
        elevation: Elevation::ground(map, shape.centre()),
        motion,
    }
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Moving targets: a Hand of Heaven after a
/// target driving away from it plans for where the target will be once it can fire: a tile farther on than the one
/// for the target where it is now, from which the target, gone on over the time the way takes, is in Range and arc;
/// from the tile for where it is now, it is out of Range by then.
#[test]
fn a_target_moving_away_puts_the_plan_s_tile_ahead_of_where_it_is_now() {
    let map = map(64, 64, |_, _| false);
    let hoh = base(ObjectKind::HandOfHeaven, at(10, 30), 0.0);
    let shape = lancer_at(at(30, 30));
    let motion = Vec2::new(1.0, 0.0);
    let now = planned_moving(&hoh, shape, Vec2::ZERO, &map).expect("a plan").plan;
    let ahead = planned_moving(&hoh, shape, motion, &map).expect("a plan").plan;
    let (here, there) = (now.to.expect("it drives"), ahead.to.expect("it drives"));
    assert!(there.x > here.x, "{ahead:?} after {now:?}");
    let (attack, turret) = weapon(hoh.kind);
    let fires = |plan: &Plan| {
        let (spot, target) = (plan.to.unwrap(), shape.at(shape.centre() + motion * plan.ticks));
        let silhouette = Shape::silhouette(hoh.kind, spot, plan.heading);
        let ground = |at: Vec2| Elevation::ground(&map, at);
        reaches(&attack, &silhouette, ground(spot), &target, ground(target.centre()))
            && turret::in_arc(&turret, plan.heading, spot, &target)
    };
    assert!(fires(&ahead), "{ahead:?}");
    assert!(!fires(&now), "{now:?}");
}

/// A target standing still is planned as it is without its step a tick, once, where it stands (module docs): a
/// Lancer in the open and round a wall, and an Assault Bike, which can't turn in place, beside its target. By their
/// tiles alone: a chase at it is weighed too, and the Lancer in the open drives at it, sooner than its tile's way,
/// which pays for getting up to speed, and for its stop where it ends in a turn
/// (`a_lancer_at_rest_drives_at_a_target_standing_still_its_tiles_paying_for_getting_up_to_speed`).
#[test]
fn a_target_standing_still_gets_the_same_plan_as_without_its_velocity() {
    let open = map(64, 64, |_, _| false);
    let walled = map(64, 64, |x, y| x == 20 && y <= 44);
    let cases = [
        (ObjectKind::Lancer, at(10, 30), at(30, 30), &open),
        (ObjectKind::Lancer, at(10, 30), at(30, 30), &walled),
        (ObjectKind::AssaultBike, at(30, 30), at(30, 33), &open),
    ];
    for (kind, from, to, map) in cases {
        let unit = base(kind, from, 0.0);
        let shape = lancer_at(to);
        let (without, _) = searched(&unit, weapon(kind), shape, map, &grid(kind, map), f32::INFINITY);
        assert!(without.is_some(), "{kind:?} has a plan");
        let (attack, turret) = weapon(kind);
        let target = object(shape, Vec2::ZERO, map);
        let grid = grid(kind, map);
        let (moving, _) = search(
            &unit,
            &attack,
            &turret,
            &target,
            map,
            &grid,
            Leash::Free,
            f32::INFINITY,
            false,
        );
        assert_eq!(moving, without, "{kind:?}");
    }
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place part of the same
/// reckoning: a Hand of Heaven driving at its top speed after a target going on ahead of it and away, faster than its
/// stop carries it on, inside its Range less Pursuit braking's margin by what the target goes on in 4 ticks and 4° out
/// of its arc (a point, for exact numbers), would lose Range while it stopped to turn there, so it drives nearer
/// first: from where its plan ends, the target is in Range and arc when the turn there ends. At rest it turns where it
/// stands, the turn alone its price, in whole ticks. A wall halfway across its line to the target walls off a chase
/// (`a_unit_doesn_t_chase_a_target_across_a_wall`), sooner still: it drives on at its target, turning, and has it in
/// Range and arc in a few ticks.
#[test]
fn a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first() {
    let map = map(64, 64, |x, y| x == 17 && (31..=33).contains(&y));
    let kind = ObjectKind::HandOfHeaven;
    let (attack, turret) = weapon(kind);
    let (pos, facing) = (at(10, 30), 0.0);
    let ground = |at: Vec2| Elevation::ground(&map, at);
    let off = turret.turn_angle / 2.0 + 4f32.to_radians();
    let motion = Vec2::new(crate::units::per_sec(128.0), 0.0);
    let at_rest = base(kind, pos, facing);
    let distance = max_range(&attack, ground(pos), ground(pos)) - at_rest.margin - 4.0 * motion.x;
    let shape = Shape::point(pos + Vec2::from_angle(off) * distance);
    let standing = planned_moving(&at_rest, shape, motion, &map).expect("a plan").plan;
    let rate = movement::turn_rate(&at_rest.moves_by);
    assert_eq!(standing.to, None, "{standing:?}");
    assert_eq!(standing.ticks, (standing.turn.abs() / rate).ceil(), "{standing:?}");
    let def = kind.def().unit.as_ref().unwrap();
    let mover = crate::mover::Mover {
        momentum: Vec2::new(at_rest.moves_by.max_speed(), 0.0),
        ..Default::default()
    };
    let stopping = movement::stopping(def, &def.movement, &mover, pos, facing, &map);
    let (ticks, drift) = (stopping.ticks, stopping.drift);
    assert!(ticks > 0 && drift.x > 0.0, "it stops in {ticks} ticks, {drift} on");
    let moving = Base {
        stopping,
        momentum: mover.momentum,
        ..at_rest
    };
    let plan = planned_moving(&moving, shape, motion, &map).expect("a plan").plan;
    assert!(!plan.chase, "{plan:?}");
    let to = plan.to.expect("it drives nearer first");
    let then = shape.at(shape.centre() + motion * plan.ticks);
    let silhouette = Shape::silhouette(kind, to, plan.heading);
    assert!(
        reaches(&attack, &silhouette, ground(to), &then, ground(then.centre())),
        "{plan:?}"
    );
    assert!(turret::in_arc(&turret, plan.heading, to, &then), "{plan:?}");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Moving targets together with Pursuit
/// braking: a Hand of Heaven driving at its top speed, its target 4° out of its arc and going straight away from where
/// its stop takes it (a point, for exact numbers: its bearing from there, and so the turn, stay as they are), fast
/// enough to be in Range from where the unit is, as turning where it stands requires, within Range when the turn
/// there would end but not within Range less Pursuit braking's margin, doesn't stop for it: it
/// drives on to a tile from which the target is within Range less the margin and in its arc when the turn there ends.
/// With no margin it would stop and turn where its stop takes it. A wall halfway across its line to the target walls
/// off a chase (`a_unit_doesn_t_chase_a_target_across_a_wall`), sooner than either: it drives on at its target,
/// turning, and has it in Range and arc in a few ticks.
#[test]
fn a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end() {
    let map = map(64, 64, |x, y| x == 17 && (31..=33).contains(&y));
    let kind = ObjectKind::HandOfHeaven;
    let (attack, turret) = weapon(kind);
    let (pos, facing) = (at(10, 30), 0.0);
    let ground = |at: Vec2| Elevation::ground(&map, at);
    let def = kind.def().unit.as_ref().unwrap();
    let at_rest = base(kind, pos, facing);
    let mover = crate::mover::Mover {
        momentum: Vec2::new(at_rest.moves_by.max_speed(), 0.0),
        ..Default::default()
    };
    let stopping = movement::stopping(def, &def.movement, &mover, pos, facing, &map);
    assert!(stopping.ticks > 0 && !stopping.turns_sliding, "{stopping:?}");
    let moving = Base {
        stopping,
        momentum: mover.momentum,
        ..at_rest
    };
    assert!(moving.margin > 0.0, "{moving:?}");
    let rest = pos + stopping.drift;
    let off = turret.turn_angle / 2.0 + 4f32.to_radians();
    let motion = Vec2::from_angle(off) * crate::units::per_sec(128.0);
    // Its stop, then its turn, in whole ticks.
    let turned = stopping.ticks as f32 + (4f32.to_radians() / movement::turn_rate(&moving.moves_by)).ceil();
    let range = max_range(&attack, ground(rest), ground(rest));
    let distance = range - moving.margin / 2.0 - motion.length() * turned;
    let shape = Shape::point(rest + Vec2::from_angle(off) * distance);
    let without = Base { margin: 0.0, ..moving };
    let stands = planned_moving(&without, shape, motion, &map).expect("a plan").plan;
    assert_eq!((stands.to, stands.ticks), (None, turned), "{stands:?}");
    let plan = planned_moving(&moving, shape, motion, &map).expect("a plan").plan;
    assert!(!plan.chase, "{plan:?}");
    let to = plan.to.expect("it drives on");
    let then = shape.at(shape.centre() + motion * plan.ticks);
    let silhouette = Shape::silhouette(kind, to, plan.heading);
    let reach = max_range(&attack, ground(to), ground(then.centre())) - moving.margin;
    assert!(range_distance(&attack, &silhouette, &then) <= reach, "{plan:?}");
    assert!(turret::in_arc(&turret, plan.heading, to, &then), "{plan:?}");
}

/// A scene of a unit of `kind`, object 1, at its top speed, driving east along row 16 of an open map, and a `second`
/// unit of its owner's, object 2, standing out of its way, if any.
fn at_top_speed(kind: ObjectKind, second: Option<ObjectKind>) -> crate::testing::TestSim {
    use crate::ids::{ObjectId, PlayerId};
    use crate::orders::{OrderKind, Target as Goal};
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;

    let mut scene = ScenarioBuilder::new(&format!("{}\n", ".".repeat(64)).repeat(32)).spawn(
        kind,
        Some(PlayerId(1)),
        SpawnAt::Point(at(4, 16)),
    );
    if let Some(second) = second {
        scene = scene.spawn(second, Some(PlayerId(1)), SpawnAt::Point(at(60, 2)));
    }
    let mut t = scene.start();
    t.order_at(
        1,
        PlayerId(1),
        &[ObjectId(1)],
        OrderKind::Move(Goal::Point(at(60, 16))),
        false,
    );
    let def = kind.def().unit.as_ref().unwrap();
    for _ in 0..64 {
        if t.mover(1).momentum.length() >= def.movement.max_speed() - 1e-3 {
            break;
        }
        t.step();
    }
    t
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place part of the same
/// reckoning: a unit driving at its top speed, a target on its left out of its arc, `behind` degrees round from its
/// facing, stops and turns where it stands, priced at the tick a scene first has its target in its Range and arc, to
/// its rest, its stop and turn made as its way makes them (`engage::follow`: it halts, and asks for the turn each tick,
/// `Unit::turn_hull`). A Hand of Heaven's, its target 70° round (from 80° its plan drives to a tile instead), stop ends
/// with the tick it brakes to rest in, the 24th, then it turns, in whole ticks: 31 ticks, priced and in the scene. A
/// Lancer's, its target behind it, 120° round, is the two tests after it, one of them ignored.
fn stop_and_turn(kind: ObjectKind, behind: f32, scene: bool) {
    use crate::ids::{ObjectId, PlayerId};
    use crate::orders::OrderKind;

    // The ticks till the unit stands at rest facing `heading`, halting and asking for the turn each tick, its target
    // `shape` in its Range and arc then, and the first tick of its unbroken run in Range and arc to then.
    let ready = |t: &mut crate::testing::TestSim, heading: f32, shape: &Shape| {
        let now = t.sim().tick();
        t.order_at(now + 1, PlayerId(1), &[ObjectId(1)], OrderKind::Stop, false);
        let mut run = None;
        for ticks in 1..128 {
            let unit = t.sim_mut().object_mut(ObjectId(1)).unwrap();
            let turn_to = unit.pos + math::facing_vector(heading) * SU_PER_GU;
            unit.mover.as_mut().unwrap().turn_to = Some(turn_to);
            t.step();
            let unit = t.sim().object(ObjectId(1)).unwrap();
            let ((attack, turret), map) = (weapon(unit.kind), t.sim().map());
            let (pos, silhouette) = (unit.pos, Shape::silhouette(unit.kind, unit.pos, unit.facing));
            let (here, there) = (Elevation::ground(map, pos), Elevation::ground(map, shape.centre()));
            let fires =
                reaches(&attack, &silhouette, here, shape, there) && turret::in_arc(&turret, unit.facing, pos, shape);
            run = fires.then(|| run.unwrap_or(ticks));
            if math::wrap_angle(unit.facing - heading).abs() < 1e-4 && t.mover(1).momentum == Vec2::ZERO {
                let first = run.unwrap_or_else(|| panic!("out of its Range or arc at {pos}"));
                return (ticks, first);
            }
        }
        panic!("never stood facing {heading}");
    };
    {
        let mut t = at_top_speed(kind, None);
        let def = kind.def().unit.as_ref().unwrap();
        let (pos, facing) = (t.pos(1), t.sim().object(ObjectId(1)).unwrap().facing);
        let map = t.sim().map();
        let stopping = movement::stopping(def, &def.movement, t.mover(1), pos, facing, map);
        assert!(stopping.ticks > 1, "{kind:?} at its top speed: {stopping:?}");
        let moving = Base {
            stopping,
            momentum: t.mover(1).momentum,
            ..base(kind, pos, facing)
        };
        // Behind it on its left where it comes to rest, halfway out to its Range, `behind` degrees off its facing.
        let (attack, _) = weapon(kind);
        let (rest, ground) = (pos + stopping.drift, Elevation::ground(map, pos));
        let reach = (gu(attack.min_range) + max_range(&attack, ground, ground)) / 2.0;
        let shape = Shape::point(rest + Vec2::from_angle(facing + behind.to_radians()) * reach);
        let plan = planned(&moving, shape, map).0.expect("a plan");
        assert_eq!(plan.to, None, "{kind:?} turns where it stands: {plan:?}");
        if !scene {
            // Its stand is priced at its slide's end (`Stop::ticks`), the turn in place inside it.
            assert_eq!(plan.ticks, stopping.ticks as f32, "{plan:?}");
            return;
        }
        let (stands, fires) = ready(&mut t, plan.heading, &shape);
        // One that turns as it slides on fires before it stands (doc above).
        assert_eq!(
            fires < stands,
            stopping.turns_sliding,
            "{kind:?}: in Range and arc from tick {fires}, at rest facing its heading in {stands}"
        );
        assert_eq!(
            plan.ticks, fires as f32,
            "{kind:?}: {plan:?} against {fires}, {stopping:?}"
        );
    }
}

#[test]
fn a_hand_of_heaven_s_stop_and_turn_are_priced_at_the_tick_a_scene_first_has_its_target_in_range_and_arc() {
    stop_and_turn(ObjectKind::HandOfHeaven, 70.0, true);
}

/// A Lancer at its top speed, its target 120° round: its hull turns as it slides, and it fires before it stands, priced
/// as a Hand of Heaven's is. Its hull thrusts it off its slide as it turns, which the plan doesn't price, and its slow
/// turn makes the plan drive to a tile instead.
#[test]
#[ignore = "the planner doesn't price a hover vehicle's hull thrust while it turns; the design's DragMovement planner \
            (`systems/units.md > DragMovement`) replaces it"]
fn a_lancer_s_stop_and_turn_are_priced_at_the_tick_a_scene_first_has_its_target_in_range_and_arc() {
    stop_and_turn(ObjectKind::Lancer, 120.0, true);
}

/// A Lancer at its top speed, its target 150° round (a nearer one makes it drive to a tile, its hull turning slowly):
/// it stops and turns where it stands, priced at the end of its 57-tick slide.
#[test]
fn a_lancer_with_its_target_far_round_is_priced_at_the_end_of_its_slide() {
    stop_and_turn(ObjectKind::Lancer, 150.0, false);
}

/// The unit of `t` ([`at_top_speed`]), a Hand of Heaven, as the planner reads it, and its target, object 2, a
/// Demolisher set down for a chase: its centre 4° out of the unit's arc and its near edge 4 su beyond its Range,
/// driving straight away from it at 56 su a second, faster than the unit sets off again from a stop. It keeps the
/// facing it stood with: the sim allows no turn to its way in a tick.
fn fleeing(t: &mut crate::testing::TestSim) -> (Base, Target) {
    use crate::ids::ObjectId;

    let kind = ObjectKind::HandOfHeaven;
    let def = kind.def().unit.as_ref().unwrap();
    let (pos, facing) = (t.pos(1), t.sim().object(ObjectId(1)).unwrap().facing);
    let stands = t.sim().object(ObjectId(2)).unwrap().facing;
    let map = t.sim().map();
    let ground = Elevation::ground(map, pos);
    let moving = Base {
        stopping: movement::stopping(def, &def.movement, t.mover(1), pos, facing, map),
        momentum: t.mover(1).momentum,
        speed_factor: t.mover(1).speed_factor,
        ..base(kind, pos, facing)
    };
    let (attack, turret) = weapon(kind);
    let off = facing + turret.turn_angle / 2.0 + 4f32.to_radians();
    let (range, attacker) = (max_range(&attack, ground, ground), Shape::silhouette(kind, pos, facing));
    // Its centre's distance from the unit less its near edge's, measured at Range.
    let probe = Shape::silhouette(ObjectKind::Demolisher, pos + Vec2::from_angle(off) * range, stands);
    let depth = range - range_distance(&attack, &attacker, &probe);
    let centre = pos + Vec2::from_angle(off) * (range + depth + 4.0);
    // Set down outside the movement step: the checks start again from there.
    t.sim_mut().object_mut(ObjectId(2)).unwrap().pos = centre;
    t.check_invariants(true);
    let target = Target {
        id: Some(ObjectId(2)),
        shape: Shape::silhouette(ObjectKind::Demolisher, centre, stands),
        elevation: ground,
        motion: Vec2::from_angle(off) * crate::units::per_sec(56.0),
    };
    assert!(
        !reaches(&attack, &attacker, ground, &target.shape, ground),
        "{target:?}"
    );
    (moving, target)
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, the fastest way to a firing position, a
/// target that moves: a Hand of Heaven at its top speed after a Demolisher driving away from it faster than it sets
/// off again from a stop, just out of its Range and its arc ([`fleeing`]), chases it: no stop holds the Demolisher,
/// and driving at it, turning toward it as it goes, brings it into Range and arc. In the scene, moving at the
/// Demolisher (`Move` to the object) as it drives on as foreseen, it has it in Range and part of it in its arc within a
/// tick of the chase's price.
#[test]
fn a_unit_at_its_top_speed_chases_a_target_driving_away_and_has_it_in_range_and_arc_at_the_chase_s_price() {
    use crate::ids::{ObjectId, PlayerId};
    use crate::orders::{OrderKind, Target as Goal};

    let kind = ObjectKind::HandOfHeaven;
    let mut t = at_top_speed(kind, Some(ObjectKind::Demolisher));
    let (moving, target) = fleeing(&mut t);
    let plan = planned_moving(&moving, target.shape, target.motion, t.sim().map())
        .expect("a plan")
        .plan;
    assert!(plan.chase, "{plan:?}");
    let (attack, turret) = weapon(kind);
    let now = t.sim().tick();
    let order = OrderKind::Move(Goal::Object(ObjectId(2)));
    t.order_at(now + 1, PlayerId(1), &[ObjectId(1)], order, false);
    for ticks in 1..=128 {
        t.step();
        let then = target.ahead(ticks as f32);
        // It goes on as foreseen, set down outside the movement step: the checks start again from there.
        t.sim_mut().object_mut(ObjectId(2)).unwrap().pos = then.shape.centre();
        t.check_invariants(true);
        let unit = t.sim().object(ObjectId(1)).unwrap();
        let silhouette = Shape::silhouette(kind, unit.pos, unit.facing);
        if reaches(&attack, &silhouette, target.elevation, &then.shape, then.elevation)
            && turret::in_arc(&turret, unit.facing, unit.pos, &then.shape)
        {
            assert!((plan.ticks - ticks as f32).abs() <= 1.0, "{plan:?} against {ticks}");
            return;
        }
    }
    panic!("never had its target in Range and arc: {plan:?}");
}

/// The chase above ([`fleeing`]) with a wall across its line to its target, 3 tiles ahead of it, from 2 rows on its
/// right to 6 on its left: no chase. A chase drives straight at its target, as the move at an object drives with
/// nothing in its way, so that each of its points has a clear line to the target, or it is not weighed (module docs).
#[test]
fn a_unit_doesn_t_chase_a_target_across_a_wall() {
    let kind = ObjectKind::HandOfHeaven;
    let mut t = at_top_speed(kind, Some(ObjectKind::Demolisher));
    let (moving, target) = fleeing(&mut t);
    let open = planned_moving(&moving, target.shape, target.motion, t.sim().map());
    assert!(open.as_ref().is_some_and(|way| way.plan.chase), "{open:?}");
    let tile = TilePos::containing(moving.pos);
    let walled = map(64, 32, |x, y| x == tile.x + 3 && (tile.y - 2..=tile.y + 6).contains(&y));
    let way = planned_moving(&moving, target.shape, target.motion, &walled);
    assert!(way.as_ref().is_none_or(|way| !way.plan.chase), "{way:?}");
}

/// A striding walker's pace (`View::pace`), the velocity the planner moves its target on by, holds steady over its
/// stride while its step changes (`systems/units.md > StrideMovement`): a Recruit walking east along a row of an open
/// map, read from the snapshot the behaviours see each tick.
#[test]
fn a_striding_walker_s_pace_holds_steady_over_a_stride_while_its_step_changes() {
    use std::collections::BTreeMap;

    use crate::augmentation::Research;
    use crate::ids::{ObjectId, PlayerId};
    use crate::object::Object;
    use crate::orders::{OrderKind, Target as Goal};
    use crate::paths::NavState;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;

    let kind = ObjectKind::Recruit;
    let mut t = ScenarioBuilder::new(&"................................\n".repeat(32))
        .spawn(kind, Some(PlayerId(1)), SpawnAt::Point(at(2, 16)))
        .start();
    t.order_at(
        1,
        PlayerId(1),
        &[ObjectId(1)],
        OrderKind::Move(Goal::Point(at(29, 16))),
        false,
    );
    let speed = kind.def().unit.as_ref().unwrap().movement.max_speed();
    let (mut steps, mut paces) = (Vec::new(), Vec::new());
    for tick in 1..=32 {
        t.step();
        let sim = t.sim();
        let objects: BTreeMap<ObjectId, Object> = sim.objects().map(|o| (o.id, o.clone())).collect();
        let nav = NavState::unbuilt(sim.map());
        let world = World::new(sim.map(), sim.vision(), &nav, &objects, sim.tick(), true)
            .with_research(Research::new(sim.players()))
            .with_paces(&objects);
        let view = world.get(ObjectId(1)).unwrap();
        // Past its first ticks, walking straight along the row.
        if tick > 8 {
            steps.push(view.motion.x);
            paces.push(view.pace);
        }
    }
    let (shortest, longest) = steps
        .iter()
        .fold((f32::MAX, 0.0f32), |(lo, hi), &s| (lo.min(s), hi.max(s)));
    assert!(shortest > 0.0 && longest > shortest + 1.0, "its steps {steps:?}");
    for pace in &paces {
        assert!(
            pace.distance(Vec2::X * speed) < 1e-3,
            "its pace {pace} at {speed} su a tick; steps {steps:?}"
        );
    }
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 3 and 4, and
/// `factions/colonists/units/lancer.md > How close it fights`: a Lancer driving at 3 su a tick (at its top speed of 10
/// its slide, about 175 su, carries it past its Range of 128 su and out of its arc), its target straight ahead and
/// standing still, short of its Range from where it stands but within it from where its stop would slide it, doesn't
/// stop: it drives on, and step 3 stops it once the target is in Range, sooner than its slide would bring it there.
/// With the target in Range from where it stands already, it stops where it stands, sliding on past its Range.
#[test]
fn a_moving_unit_short_of_its_range_drives_on_rather_than_slide_into_it() {
    let map = map(64, 64, |_, _| false);
    let kind = ObjectKind::Lancer;
    let (attack, _) = weapon(kind);
    let (pos, facing) = (at(10, 30), 0.0);
    let at_rest = base(kind, pos, facing);
    let def = kind.def().unit.as_ref().unwrap();
    let mover = crate::mover::Mover {
        momentum: Vec2::new(3.0, 0.0),
        ..Default::default()
    };
    let stopping = movement::stopping(def, &def.movement, &mover, pos, facing, &map);
    let moving = Base {
        stopping,
        momentum: mover.momentum,
        ..at_rest
    };
    let ground = Elevation::ground(&map, pos);
    let range = max_range(&attack, ground, ground);
    let ahead = |distance: f32| Shape::point(pos + Vec2::new(distance, 0.0));
    assert!(stopping.drift.x > 16.0, "it slides {} su", stopping.drift.x);
    let short = planned(&moving, ahead(range + stopping.drift.x / 2.0), &map)
        .0
        .expect("a plan");
    assert!(short.to.is_some(), "it drives on: {short:?}");
    let within = planned(&moving, ahead(range - 1.0), &map).0.expect("a plan");
    assert_eq!(within.to, None, "{within:?}");
}

/// An Assault Bike at rest at `from`, facing east, on an open 30 × 24 map, and a Guard 480 su off on a bearing
/// `degrees` north of east, beyond the Bike's own sight less a tile: the Guard's centre, the way its tiles find (no
/// chase weighed: driving at a target standing still on open ground is the chase's), and its first waypoint, the
/// centre of the way's first tile past its own.
fn bike_beyond_sight(from: Vec2, degrees: f32) -> (Vec2, Way, Vec2) {
    let map = map(30, 24, |_, _| false);
    let bike = base(ObjectKind::AssaultBike, from, 0.0);
    let centre = from + math::facing_vector(-degrees.to_radians()) * 480.0;
    assert!(480.0 > gu(ObjectKind::AssaultBike.def().sight_range) - SU_PER_GU);
    let shape = Shape::silhouette(ObjectKind::Guard, centre, 0.0);
    let (attack, turret) = weapon(bike.kind);
    let (grid, target) = (grid(bike.kind, &map), object(shape, Vec2::ZERO, &map));
    let (way, _) = search(
        &bike,
        &attack,
        &turret,
        &target,
        &map,
        &grid,
        Leash::Free,
        f32::INFINITY,
        false,
    );
    let way = way.expect("a way");
    let first = grid.center(*way.tiles.get(1).expect("it drives"));
    (centre, way, first)
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4 and 6: sight is checked where the unit
/// would fire, not along its way there (module docs). An Assault Bike at rest at its tile's centre, facing east, its
/// target 480 su off 150° north of east, beyond its own sight less a tile: it can't turn in place, so every first step
/// it can drive takes it farther off than it stands. Its tiles still find a way round, to a tile within its sight.
#[test]
fn a_wheeled_unit_whose_first_step_takes_it_farther_from_a_target_beyond_its_sight_still_plans() {
    let (centre, way, first) = bike_beyond_sight(at(10, 17), 150.0);
    assert!(first.distance(centre) > 480.0, "{way:?}");
    let spot = way.plan.to.expect("it drives");
    let sight = gu(ObjectKind::AssaultBike.def().sight_range) - SU_PER_GU;
    assert!(spot.distance(centre) <= sight, "{way:?}");
}

/// The search starts where the unit stands (module docs): an Assault Bike at rest at (640, 1100), the west edge of
/// its tile and 20 su north of its centre, facing east, its target 480 su due north. Its tiles' first step goes from
/// where it stands, turning toward the target as its radius lets it: its way's first waypoint is in no row south of its
/// own tile's, where one planned from its tile's centre would first swing south toward that centre's row.
#[test]
fn a_unit_off_its_tile_s_centre_plans_its_first_step_from_where_it_stands_without_swinging_back() {
    let from = Vec2::new(640.0, 1100.0);
    assert_eq!(TilePos::containing(from).center(), Vec2::new(672.0, 1120.0));
    let (_, way, first) = bike_beyond_sight(from, 90.0);
    assert!(first.y <= TilePos::containing(from).center().y, "{way:?}");
}

/// The way handed is the way priced (module docs, [`Way::path`]): the Assault Bike of
/// `a_unit_off_its_tile_s_centre_plans_its_first_step_from_where_it_stands_without_swinging_back`, steering from where
/// it stands at the first waypoint it is handed, as the mover steers at a waypoint (`movement::drive_open`), comes out
/// of its turn at full lock onto the heading its first step was priced with ([`first_step`]), and drives on along it;
/// handed that tile's centre, it would turn further, to drive at the centre.
#[test]
fn a_bike_handed_its_way_drives_its_first_step_on_the_heading_it_was_priced_with() {
    let from = Vec2::new(640.0, 1100.0);
    let (_, way, centre) = bike_beyond_sight(from, 90.0);
    let map = map(30, 24, |_, _| false);
    let kind = ObjectKind::AssaultBike;
    let bike = base(kind, from, 0.0);
    let path = way.path(&grid(kind, &map), from);
    assert!(path.len() > 2 && path[0] == from, "{path:?}: {way:?}");
    assert!(path[1].distance(centre) <= SU_PER_GU / 2.0 + 1e-3, "{path:?}: {way:?}");
    let (_, turn, _) = first_step(from, 0.0, centre, radius(&bike), SU_PER_GU / 2.0).expect("a first step");
    let unit = kind.def().unit.as_ref().unwrap();
    let (mut pos, mut facing, mut momentum) = (from, 0.0, Vec2::ZERO);
    let mut ticks = 0;
    while pos.distance(path[1]) > SU_PER_GU / 2.0 {
        assert!(
            ticks < 60,
            "it came within half a tile of {} by tick 60, at {pos}",
            path[1]
        );
        momentum = movement::drive_open(unit, &bike.moves_by, 1.0, pos, &mut facing, momentum, path[1], &map);
        pos += momentum;
        ticks += 1;
    }
    let off = math::wrap_angle(facing - turn).to_degrees();
    assert!(
        off.abs() < 1.0,
        "{off:.1}° off its priced heading, {:.1}°: {path:?}",
        turn.to_degrees()
    );
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, a base that can't turn in place against a
/// target standing still: a chase is done only where the unit can fire once it stops there, Pursuit braking's stop
/// carrying it on along its facing (module docs). An Assault Bike at (426, 416), facing east at 4 su a tick, a Drone 3
/// tiles south of where it set off: driving at the Drone, it has it in Range and arc 45 ticks on, at full speed, but
/// braking there carries the Drone out of its arc, and driving on at it takes it inside its MinRange. Its plan is its
/// tiles' way, arriving with the Drone in its arc.
#[test]
fn a_bike_chasing_a_target_standing_still_counts_it_only_where_its_stop_keeps_it_in_arc() {
    let map = map(30, 21, |_, _| false);
    let kind = ObjectKind::AssaultBike;
    let (pos, facing) = (Vec2::new(426.0, 416.0), 0.0);
    let def = kind.def().unit.as_ref().unwrap();
    let mover = crate::mover::Mover {
        momentum: Vec2::new(4.0, 0.0),
        ..Default::default()
    };
    let bike = Base {
        stopping: movement::stopping(def, &def.movement, &mover, pos, facing, &map),
        momentum: mover.momentum,
        ..base(kind, pos, facing)
    };
    let drone = Shape::silhouette(ObjectKind::Drone, at(6, 9), 0.0);
    let way = planned_moving(&bike, drone, Vec2::ZERO, &map).expect("a way");
    assert!(!way.plan.chase, "{way:?}");
    let (_, turret) = weapon(kind);
    let to = way.plan.to.expect("it drives");
    assert!(turret::in_arc(&turret, way.plan.heading, to, &drone), "{way:?}");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, the fastest way to a firing position: a
/// tile counts only where its stop keeps the target (module docs). An Assault Bike at rest at (640, 1100), facing
/// east, a Guard 184 su off, 85° from its facing, on an open 30 × 24 map: the way to (736, 864), arriving heading west,
/// has the Guard's nearest corner 19.5° off its heading at the tile's centre, half a degree inside its arc, but driven
/// through, its coast from the speed it has there carries the corner out of it. Its plan is a tile from whose rest,
/// coasting on from its MaxSpeed along the heading it arrives with, the Guard is still in its arc and Range.
#[test]
fn a_bike_counts_a_tile_only_where_its_coast_keeps_its_target_in_arc() {
    let map = map(30, 24, |_, _| false);
    let kind = ObjectKind::AssaultBike;
    let from = Vec2::new(640.0, 1100.0);
    let bike = base(kind, from, 0.0);
    let guard = Shape::silhouette(
        ObjectKind::Guard,
        from + math::facing_vector(-85.0_f32.to_radians()) * 184.0,
        0.0,
    );
    let way = planned_moving(&bike, guard, Vec2::ZERO, &map).expect("a way");
    assert!(!way.plan.chase, "{way:?}");
    let def = kind.def().unit.as_ref().unwrap();
    let (decel, turret) = super::super::engage::brakes_into_arc(def).expect("it brakes into its arc");
    let (to, heading) = (way.plan.to.expect("it drives"), way.plan.heading);
    let momentum = math::facing_vector(heading) * def.movement.max_speed();
    let rest = to + super::super::engage::coast(momentum, heading, decel);
    let (attack, _) = weapon(kind);
    let (map_at, rested) = (
        Elevation::ground(&map, guard.centre()),
        Shape::silhouette(kind, rest, heading),
    );
    assert!(
        turret::in_arc(&turret, heading, rest, &guard),
        "{way:?}, at rest at {rest}"
    );
    assert!(
        reaches(&attack, &rested, Elevation::of(&map, kind, rest), &guard, map_at),
        "{way:?}, at rest at {rest}"
    );
}

/// A base that can't turn in place prices its first step as the mover drives it (module docs, `first_step`): an
/// Assault Bike at (564.4, 636.3), facing 147.7°, a Drone at (350, 400), on an open 30 × 21 map. Its way's first tile
/// past its own has its centre no more than half a tile inside the turning circle on the side it turns to, so that at
/// full lock it passes within half a tile of it; a centre deeper inside it would circle.
#[test]
fn a_bike_s_first_step_goes_to_a_tile_it_passes_within_half_a_tile_of_at_full_lock() {
    let map = map(30, 21, |_, _| false);
    let kind = ObjectKind::AssaultBike;
    let (from, facing) = (Vec2::new(564.4, 636.3), 147.7_f32.to_radians());
    let bike = base(kind, from, facing);
    let drone = Shape::silhouette(ObjectKind::Drone, Vec2::new(350.0, 400.0), 0.0);
    let grid = grid(kind, &map);
    let (way, _) = searched(&bike, weapon(kind), drone, &map, &grid, f32::INFINITY);
    let way = way.expect("a way");
    let first = grid.center(*way.tiles.get(1).expect("it drives"));
    let ahead = math::facing_vector(facing);
    let side = if ahead.perp_dot(first - from) < 0.0 { -1.0 } else { 1.0 };
    let circle = from + ahead.perp() * (side * radius(&bike));
    assert!(first.distance(circle) >= radius(&bike) - SU_PER_GU / 2.0, "{way:?}");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, the fastest way to a firing position: a
/// way's drive is priced as the mover drives it (module docs, [`Drive`]). A Lancer at rest at (8, 10), facing east, a
/// Recruit standing at (16, 6): driving at the Recruit, as the fallback does, has it in Range and arc sooner than any
/// tile's way, which pays for getting up to speed as the chase's roll-out pays for its own start (and, where it ends in
/// a turn, for its stop there). Priced at its MaxSpeed from the start, a tile's way looked the sooner.
#[test]
fn a_lancer_at_rest_drives_at_a_target_standing_still_its_tiles_paying_for_getting_up_to_speed() {
    let map = map(32, 24, |_, _| false);
    let lancer = base(ObjectKind::Lancer, at(8, 10), 0.0);
    let recruit = Shape::silhouette(ObjectKind::Recruit, at(16, 6), 0.0);
    let way = planned_moving(&lancer, recruit, Vec2::ZERO, &map).expect("a way");
    assert!(way.plan.chase, "{way:?}");
}

/// A way's drive priced as the mover drives it (module docs, [`Drive`]): a Lancer at rest at the centre its grid gives
/// tile (10, 12) (`NavGrid::center`: its 84 su length plans on two tiles' clearance), facing east, its target a Lancer
/// standing straight ahead beyond its Range, by its tiles alone. A tick on, driving at its plan's
/// tile, its way there is priced a tick less: the tick it drove is one the way no longer takes, getting up to speed
/// going on from the speed it has rather than a stop from it (within half a tick: a path costs whole units).
#[test]
fn a_tick_into_its_way_a_lancer_s_way_is_priced_a_tick_less() {
    let map = map(40, 24, |_, _| false);
    let kind = ObjectKind::Lancer;
    let grid = grid(kind, &map);
    let at_rest = base(kind, grid.center(TilePos::new(10, 12)), 0.0);
    let target = lancer_at(grid.center(TilePos::new(30, 12)));
    let first = planned(&at_rest, target, &map).0.expect("a plan");
    let to = first.to.expect("it drives");
    let def = kind.def().unit.as_ref().unwrap();
    let mut facing = at_rest.facing;
    let momentum = movement::drive_open(
        def,
        &at_rest.moves_by,
        1.0,
        at_rest.pos,
        &mut facing,
        Vec2::ZERO,
        to,
        &map,
    );
    assert!(momentum.x > 0.0 && momentum.y == 0.0, "{momentum}");
    let pos = at_rest.pos + momentum;
    let mover = crate::mover::Mover {
        momentum,
        ..Default::default()
    };
    let moving = Base {
        pos,
        facing,
        momentum,
        on: On::To(to),
        stopping: movement::stopping(def, &at_rest.moves_by, &mover, pos, facing, &map),
        ..at_rest
    };
    let next = planned(&moving, target, &map).0.expect("a plan");
    assert_eq!(next.to, Some(to), "{next:?}");
    assert!(
        (next.ticks - (first.ticks - 1.0)).abs() <= 0.5,
        "{first:?}, then {next:?}"
    );
}

/// Steady plans (module docs, [`KEEP_TICKS`]): the way a unit that turns in place is on is priced as the mover drives
/// it, the rest of its path ([`Base::rest`]), as a fresh way is priced ([`Drive`]). A Hand of Heaven at its MaxSpeed,
/// its grid's blocks of 2 × 2 tiles (`nav::size_class`), attacking the ground at tile (18, 10), on its way to the block
/// on tile (7, 8) north of a block of cliffs on tiles (5, 10) to (7, 12), has just crossed into the block on tile
/// (4, 8), its path running on through that block's centre and then east: it keeps that way, priced at the rest of
/// its path, with no stop at its end: arriving with the location in its arc, it is driven through its end.
#[test]
fn a_unit_that_turns_in_place_keeps_the_way_it_is_on_priced_as_the_mover_drives_it() {
    let map = map(30, 21, |x, y| (5..=7).contains(&x) && (10..=12).contains(&y));
    let kind = ObjectKind::HandOfHeaven;
    let def = kind.def().unit.as_ref().unwrap();
    let grid = grid(kind, &map);
    let block = |x: i32, y: i32| grid.center(TilePos::new(x, y));
    let (pos, facing) = (Vec2::new(304.0, 607.0), math::vector_angle(block(4, 8) - block(3, 10)));
    assert_eq!(grid.tile_of(pos), TilePos::new(4, 8));
    let momentum = math::facing_vector(facing) * def.movement.max_speed();
    let mover = crate::mover::Mover {
        momentum,
        ..Default::default()
    };
    let to = block(7, 8);
    let length = pos.distance(block(4, 8)) + block(4, 8).distance(to);
    let on_way = Base {
        momentum,
        on: On::To(to),
        rest: Some((length, 0.0)),
        stopping: movement::stopping(def, &def.movement, &mover, pos, facing, &map),
        ..base(kind, pos, facing)
    };
    let (way, _) = searched(
        &on_way,
        weapon(kind),
        Shape::point(at(18, 10)),
        &map,
        &grid,
        f32::INFINITY,
    );
    let kept = way.expect("a way").plan;
    let drive = Drive::of(&on_way, def, &map);
    let ticks = length / def.movement.max_speed() + drive.going_on;
    assert_eq!(kept.to, Some(to), "{kept:?}: its way's {ticks}");
    assert!((kept.ticks - ticks).abs() < 1e-3, "{kept:?}: its way's {ticks}");
}

/// `systems/controls/command_behaviors.md > AttackingLocation > Algorithm`, the approach to a firing position: a Hand
/// of Heaven at rest in the open, the location it is ordered to attack straight ahead beyond its Range, chases it, its
/// move to the location itself, as at a target standing still: driving at it, it has the location in Range sooner
/// than at the nearest tile in Range, the location half a tile short of a tile's centre, so that the nearest tile
/// whose centre has it in Range lies half a tile beyond where the chase first has it.
#[test]
fn a_hand_of_heaven_at_rest_with_a_location_ahead_beyond_its_range_chases_it() {
    let map = map(40, 20, |_, _| false);
    let hoh = base(ObjectKind::HandOfHeaven, at(5, 10), 0.0);
    let (attack, turret) = weapon(hoh.kind);
    let location = at(22, 10) - Vec2::new(32.0, 0.0);
    let target = Target {
        id: None,
        shape: Shape::point(location),
        elevation: Elevation::ground(&map, location),
        motion: Vec2::ZERO,
    };
    let grid = grid(hoh.kind, &map);
    let range = max_range(&attack, Elevation::ground(&map, hoh.pos), target.elevation);
    assert!(hoh.pos.distance(location) > range, "the location beyond its Range");
    let way = plan(&hoh, &attack, &turret, &target, &map, &grid, Leash::Free, f32::INFINITY).expect("a plan");
    let chase = way.plan;
    assert!(chase.chase, "{chase:?}: a chase");
    let rest = chase.to.expect("where it comes to rest");
    assert!(
        rest.distance(location) <= range && (rest.y - location.y).abs() < 1e-3,
        "{chase:?}: at rest on its way straight at the location, in Range"
    );
    let tiles = search_on(&hoh, (attack, turret), target.shape, &map, &grid, f32::INFINITY).0;
    let tiles = tiles.expect("a tile in Range");
    assert!(chase.ticks < tiles.ticks, "{chase:?}: sooner than the tiles' {tiles:?}");
}
