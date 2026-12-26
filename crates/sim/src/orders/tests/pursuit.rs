//! Pursuit braking (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4;
//! `orders::engage::close_in`): a turreted vehicle follows a target fleeing at half its top speed without stopping,
//! its turret firing, a Lancer, a Demolisher and the Hand of Heaven among them, whose bases turn in place; against a
//! standing target it stops a little inside its Range; infantry and a unit on Hold stop once in Range. A turret
//! unit whose base turns in place turns its hull, standing, to a target in its Range out of its arc. An Assault Bike
//! braked on the arc of its turn brakes straight along its facing. The target is a Seeker of player 2 slowed by its
//! `Mover::speed_factor`, its HP topped up each tick so that it lives through the chase; auto-targeting is off, so it
//! doesn't fight back.

use glam::Vec2;

use crate::combat::AttackPhase;
use crate::command::TickInputs;
use crate::defs::{AttackAttrs, MovementAttrs, ObjectKind, UnitDef};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::mover::MoveGoal;
use crate::orders::{OrderKind, Target};
use crate::ruleset::rules;
use crate::scenario::SpawnAt;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{TilePos, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const CHASER: ObjectId = ObjectId(1);
const PREY: ObjectId = ObjectId(2);
const START: Vec2 = Vec2::new(300.0, 384.0);

/// 64 × 12 open tiles.
fn open() -> String {
    format!("{}\n", ".".repeat(64)).repeat(12)
}

fn unit_def(kind: ObjectKind) -> &'static UnitDef {
    kind.def().unit.as_ref().expect("a unit")
}

fn attack(kind: ObjectKind) -> &'static AttackAttrs {
    unit_def(kind).attack.as_ref().expect("it attacks")
}

fn range(kind: ObjectKind) -> f32 {
    gu(attack(kind).range)
}

/// The distance between the centres, along x, of `chaser` and the prey (both facing along x) at which the prey is a
/// little beyond the chaser's Range (from its centre to the prey's near edge), and still in its sight.
fn beyond(chaser: ObjectKind) -> f32 {
    range(chaser) + ObjectKind::Seeker.def().silhouette().expect("a unit").x / 2.0 + 16.0
}

fn top_speed(kind: ObjectKind) -> f32 {
    unit_def(kind).movement.max_speed()
}

/// The prey's speed factor that has it go at half `chaser`'s top speed.
fn half_speed_of(chaser: ObjectKind) -> f32 {
    top_speed(chaser) / 2.0 / top_speed(ObjectKind::Seeker)
}

/// From the chaser's centre to the prey's shape: what its Range and MinRange are measured over (`systems/combat.md >
/// Range Measurement`).
fn distance(sim: &Sim) -> f32 {
    let shape = |id| Shape::of(sim.object(id).expect("exists"));
    shape(CHASER).range_to(&shape(PREY))
}

/// The prey keeps its speed factor and its HP.
fn keep(sim: &mut Sim, factor: f32) {
    let max = ObjectKind::Seeker.def().max_hp;
    let prey = sim.object_mut(PREY).expect("the prey lives");
    prey.hp = max;
    prey.mover.as_mut().expect("a unit").speed_factor = factor;
}

/// One tick: the chaser's step, and its shots at the prey in it.
fn tick(t: &mut TestSim, factor: f32) -> (f32, usize) {
    keep(t.sim_mut(), factor);
    let (before, events) = (t.pos(CHASER.0), t.events().len());
    t.step();
    let shots = t.events()[events..]
        .iter()
        .filter(|(_, e)| match e {
            SimEvent::Attacked { attacker, target, .. } => *attacker == CHASER && *target == PREY,
            SimEvent::ProjectileLaunched { shooter, target, .. } => *shooter == CHASER && *target == Some(PREY),
            _ => false,
        })
        .count();
    (t.pos(CHASER.0).distance(before), shots)
}

/// `chaser` of player 1 ordered at tick 2 to attack the prey, `centres` space units between their centres along x;
/// with `flee`, the prey is ordered at tick 2 to drive off along x.
fn chase(chaser: ObjectKind, centres: f32, flee: bool) -> TestSim {
    chase_to(chaser, centres, flee.then_some(Vec2::new(gu(62.0), START.y)))
}

/// [`chase`], the prey ordered at tick 2 to drive to `to`.
fn chase_to(chaser: ObjectKind, centres: f32, to: Option<Vec2>) -> TestSim {
    chase_seen(chaser, centres, to.map(|to| (2, to)), &[])
}

/// [`chase`], with `flight` the prey ordered at its tick to drive to its point, a Seeker of player 1 standing at each
/// of `spotters` from tick 1, its sight over the prey's way.
fn chase_seen(chaser: ObjectKind, centres: f32, flight: Option<(u32, Vec2)>, spotters: &[Vec2]) -> TestSim {
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, chaser, P1, START)
        .spawn_unit_at(1, ObjectKind::Seeker, P2, START + Vec2::new(centres, 0.0))
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false);
    for &at in spotters {
        t.spawn_unit_at(1, ObjectKind::Seeker, P1, at);
    }
    if let Some((at, to)) = flight {
        t.order_at(at, P2, &[PREY], OrderKind::Move(Target::Point(to)), false);
    }
    t.run_until(2);
    t
}

fn flee_at(t: &mut TestSim, at: u32) {
    let far = Vec2::new(gu(62.0), START.y);
    t.order_at(at, P2, &[PREY], OrderKind::Move(Target::Point(far)), false);
}

/// Steps until the prey is in the chaser's Range, at most 800 ticks.
fn close(t: &mut TestSim, chaser: ObjectKind, factor: f32) {
    while distance(t.sim()) > range(chaser) {
        assert!(
            t.sim().tick() < 800,
            "{chaser:?} never came into Range\n{}",
            t.ascii(None)
        );
        tick(t, factor);
    }
}

/// The shots `chaser` fires at the prey standing in its Range, it standing too, in `ticks` once it has begun.
fn standing_shots(chaser: ObjectKind, ticks: u32) -> usize {
    let mut t = chase(chaser, beyond(chaser) - range(chaser) / 2.0, false);
    for _ in 0..30 {
        tick(&mut t, 1.0);
    }
    (0..ticks).map(|_| tick(&mut t, 1.0).1).sum()
}

/// `chaser` after a prey fleeing at half its top speed, from out of Range: once in Range, and as fast as the prey
/// (a slow starter is still behind it as it comes into Range), it never stops, the prey stays in Range, and its turret
/// fires as often as at a standing target.
fn follows(chaser: ObjectKind) {
    follows_from(chaser, beyond(chaser), 2, &[]);
}

/// [`follows`], the prey `centres` space units from `chaser` and ordered off at tick `fled`, a Seeker of player 1
/// standing at each of `spotters` from tick 1, its sight over the prey's way.
fn follows_from(chaser: ObjectKind, centres: f32, fled: u32, spotters: &[Vec2]) {
    let mut t = caught_up(chaser, centres, fled, spotters);
    let ticks = 200;
    let shots: usize = (0..ticks).map(|_| following(&mut t, chaser)).sum();
    let standing = standing_shots(chaser, ticks);
    assert!(
        standing > 0 && shots + 1 >= standing,
        "{chaser:?} fired {shots} shots in {ticks} ticks, {standing} standing"
    );
}

/// `chaser` after a prey fleeing at half its top speed from `centres` space units off, the prey ordered off at tick
/// `fled` and a Seeker of player 1 standing at each of `spotters` from tick 1, its sight over the prey's way: stepped
/// until it has caught up, the prey moving, in its Range, and it as fast as the prey.
fn caught_up(chaser: ObjectKind, centres: f32, fled: u32, spotters: &[Vec2]) -> TestSim {
    let far = Vec2::new(gu(62.0), START.y);
    let mut t = chase_seen(chaser, centres, Some((fled, far)), spotters);
    loop {
        assert!(t.sim().tick() < 800, "{chaser:?} never caught up\n{}", t.ascii(None));
        let prey = t.pos(PREY.0);
        let (step, _) = tick(&mut t, half_speed_of(chaser));
        let went = t.pos(PREY.0).distance(prey);
        if distance(t.sim()) <= range(chaser) && went > 0.0 && step >= went {
            return t;
        }
    }
}

/// Seekers of player 1 that keep a prey fleeing along x in their owner's sight for hundreds of ticks.
fn spotters() -> [Vec2; 4] {
    [700.0, 1300.0, 1900.0, 2500.0].map(|x| START + Vec2::new(x, 192.0))
}

/// A tick of `chaser` following the prey it has [`caught_up`] with: it doesn't stop, and the prey stays in its Range.
/// Its shots at the prey in the tick.
fn following(t: &mut TestSim, chaser: ObjectKind) -> usize {
    let (step, fired) = tick(t, half_speed_of(chaser));
    let at = t.sim().tick();
    assert!(step > 0.0, "{chaser:?} stopped at tick {at}");
    assert!(
        distance(t.sim()) <= range(chaser),
        "the prey left the Range at tick {at}: {}",
        distance(t.sim())
    );
    fired
}

/// The chaser's attack phase.
fn phase(t: &TestSim) -> Option<AttackPhase> {
    t.sim()
        .object(CHASER)
        .expect("it lives")
        .attack
        .as_ref()
        .and_then(|a| a.phase)
}

/// The Hand of Heaven, with its narrow arc and long Aim, after a prey fleeing at half its top speed: it pursues
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4, Pursuit braking). Its thrust is weak
/// beside its braking: a chase begun deep inside its Range, or caught up at its top speed, brakes it to a crawl from
/// which the prey slips out of Range, the stop-start the design accepts well inside Range. So it sets off from rest a
/// little beyond its Range after a standing prey, which flees as it comes into Range: it catches up near its Range at
/// little more than the prey's speed. It sees less far than it shoots; spotters keep the prey in its owner's sight.
/// Once it has caught up it never stops, the prey staying in its Range; in more ticks than its whole attack sequence
/// takes, its Aim runs to its end, never cut off, with the prey in its arc, and its launcher fires: rarely, its Aim and
/// reload long, a rate the design accepts.
#[test]
fn the_hand_of_heaven_follows_a_fleeing_target_without_stopping() {
    hand_of_heaven_follows(-12.0, 10);
}

/// [`the_hand_of_heaven_follows_a_fleeing_target_without_stopping`]'s chase: the prey `off` su from [`beyond`], fleeing
/// from tick `fled`.
fn hand_of_heaven_follows(off: f32, fled: u32) {
    let chaser = ObjectKind::HandOfHeaven;
    let mut t = caught_up(chaser, beyond(chaser) + off, fled, &spotters());
    let aiming = |t: &TestSim| matches!(phase(t), Some(AttackPhase::Aiming { .. }));
    let (mut aims, mut shots) = (0, 0);
    for _ in 0..400 {
        let was = aiming(&t);
        shots += following(&mut t, chaser);
        let at = t.sim().tick();
        if was && !aiming(&t) {
            assert!(
                matches!(phase(&t), Some(AttackPhase::FiringAt { .. })),
                "its Aim was cut off at tick {at}: {:?}",
                phase(&t)
            );
            assert!(
                prey_in_arc(&t, chaser, false),
                "its Aim ended with the prey out of its arc at tick {at}"
            );
            aims += 1;
        }
    }
    assert!(aims > 0 && shots > 0, "{aims} Aims completed, {shots} shots");
}

#[test]
fn a_seeker_follows_a_fleeing_target_without_stopping_its_turret_firing() {
    follows(ObjectKind::Seeker);
}

#[test]
fn a_raptor_follows_a_fleeing_target_without_stopping() {
    follows(ObjectKind::Raptor);
}

/// The Lancer, a HoverVehicle braking by its thrust and drag, whose base turns in place and whose arc is narrow: it
/// pursues a target in its arc, as every turret unit but a glider does.
#[test]
fn a_hover_follows_a_fleeing_target_without_stopping() {
    follows(ObjectKind::Lancer);
}

/// The Demolisher, a TrackedVehicle, whose base turns in place: it pursues a target in its arc. Its thrust is weak
/// beside its braking, so its chase starts as the Hand of Heaven's does
/// ([`the_hand_of_heaven_follows_a_fleeing_target_without_stopping`]): from rest, a little beyond its Range, the prey
/// fleeing as it comes into Range, here ordered off in tick 17, just before its approach look-ahead would start its
/// stop (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach look-ahead), while it
/// still drives: one that has stopped as the prey flees starts again from rest, catches it up fast, brakes within
/// Range and loses it, the stop-start Pursuit braking accepts. It sees no farther than it shoots, from its centre:
/// spotters keep the prey in its owner's sight.
#[test]
fn a_tracked_vehicle_follows_a_fleeing_target_without_stopping() {
    let chaser = ObjectKind::Demolisher;
    follows_from(chaser, beyond(chaser) - 4.0, 17, &spotters());
}

/// An Assault Bike braked by its behaviour on the arc of its turn, its `Mover::brake` set before each tick as
/// `orders::engage::close_in` sets it. A FixedTurnRadiusMovement unit can't turn as it stops (`systems/combat.md >
/// LocomotionOrientationConstraints[FixedTurnRadiusMovement]`): it brakes straight along its facing, its heading held,
/// its speed falling in each tick until it is at rest, as `orders::engage::coast` predicts. Ordered to a point 320 su
/// off and 0.6 rad off the way it faces, outside its turning circle, it turns onto its way on an arc; it brakes from
/// the tick its heading turned in at more than two ticks' braking of speed, so that it brakes over several ticks.
#[test]
fn an_assault_bike_braked_on_the_arc_of_its_turn_brakes_straight_along_its_facing() {
    let MovementAttrs::FixedTurnRadius {
        deceleration: Some(deceleration),
        ..
    } = unit_def(ObjectKind::AssaultBike).movement
    else {
        panic!("the Assault Bike drives by FixedTurnRadiusMovement, braking by its Deceleration");
    };
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::AssaultBike, P1, START);
    t.run_until(1);
    let facing = |t: &TestSim| t.sim().object(CHASER).expect("the Bike").facing;
    let to = START + Vec2::from_angle(facing(&t) + 0.6) * 320.0;
    t.order_at(2, P1, &[CHASER], OrderKind::Move(Target::Point(to)), false);
    let mut speed = 0.0;
    while speed <= 2.0 * deceleration {
        assert!(t.sim().tick() < 200, "it drove onto its arc\n{}", t.ascii(None));
        let (pos, heading) = (t.pos(CHASER.0), facing(&t));
        t.step();
        let turned = facing(&t) != heading;
        speed = if turned { t.pos(CHASER.0).distance(pos) } else { 0.0 };
    }
    let held = facing(&t);
    for braked in 1..=20 {
        let bike = t.sim_mut().object_mut(CHASER).expect("the Bike");
        bike.mover.as_mut().expect("a unit").brake = true;
        let pos = t.pos(CHASER.0);
        t.step();
        let step = t.pos(CHASER.0) - pos;
        assert_eq!(facing(&t), held, "braking tick {braked}: its heading held");
        if step == Vec2::ZERO {
            assert!(braked > 2, "it braked over a few ticks, not {braked}");
            return;
        }
        assert!(
            step.length() < speed,
            "braking tick {braked}: its speed fell from {speed} su a tick, to {}",
            step.length()
        );
        assert!(
            step.normalize().dot(Vec2::from_angle(held)) > 0.9999,
            "braking tick {braked}: it moved {step} along its facing {held}"
        );
        speed = step.length();
    }
    panic!("it came to rest braking within 20 ticks");
}

/// `chaser` attacking a standing prey `centres` space units away in its Range beyond its MinRange, but 135° off its
/// facing, out of its arc: whether it went toward the prey (a move goal) while the prey was out of its arc, which it
/// brings it into, and fires on it then.
fn out_of_arc(chaser: ObjectKind, centres: f32) -> bool {
    let attrs = unit_def(chaser).turret.expect("a turret");
    assert!(
        attrs.turn_angle / 2.0 < (135.0f32 - 10.0).to_radians(),
        "out of its arc"
    );
    let at = START + Vec2::new(400.0, 0.0);
    let off = Vec2::from_angle(135.0f32.to_radians()) * centres;
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, chaser, P1, at)
        .spawn_unit_at(1, ObjectKind::Seeker, P2, at + off)
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false)
        .run_until(2);
    let min = gu(attack(chaser).min_range);
    assert!(
        distance(t.sim()) <= range(chaser) && distance(t.sim()) > min,
        "in Range, beyond MinRange"
    );
    let mut went = false;
    loop {
        assert!(
            t.sim().tick() < 400,
            "{chaser:?} never brought the prey into its arc\n{}",
            t.ascii(None)
        );
        tick(&mut t, 1.0);
        let unit = t.sim().object(CHASER).expect("it lives");
        if crate::combat::turret::in_arc(
            &attrs,
            unit.facing,
            unit.pos,
            &Shape::of(t.sim().object(PREY).expect("it lives")),
        ) {
            break;
        }
        went |= t.mover(CHASER.0).goal != MoveGoal::None;
    }
    let mut shots = 0;
    while shots == 0 {
        assert!(t.sim().tick() < 800, "{chaser:?} never fired\n{}", t.ascii(None));
        shots += tick(&mut t, 1.0).1;
    }
    went
}

/// The Hand of Heaven attacking a prey in its Range out of its arc: it stands and turns its hull.
#[test]
fn the_hand_of_heaven_turns_its_hull_to_a_target_out_of_its_arc_standing() {
    assert!(
        !out_of_arc(ObjectKind::HandOfHeaven, 390.0),
        "it went toward the target"
    );
}

/// The Lancer, standing, attacking a prey in its Range out of its arc: it doesn't go toward it, but turns its hull to
/// it, standing, its soonest way to a firing position (`orders::approach`;
/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4;
/// `factions/colonists/units/lancer.md > TurretAttributes`), and fires once the prey is in its arc.
#[test]
fn a_standing_lancer_turns_its_hull_to_a_target_in_range_out_of_its_arc() {
    assert!(!out_of_arc(ObjectKind::Lancer, 120.0), "it went toward the target");
}

/// A Laser Battery, mobile (a TrackedVehicle, its turret's arc narrow), attacking a building it stands alongside, in
/// its Range but out of its arc: it doesn't give the building up, but turns its hull to it, standing, its soonest way
/// to a firing position, and fires (`orders::approach`; `systems/controls/command_behaviors.md > AttackingObject >
/// Algorithm` 4).
#[test]
fn a_laser_battery_alongside_a_building_turns_its_hull_to_it_and_fires() {
    let chaser = ObjectKind::LaserBattery;
    let at = Vec2::new(640.0, 160.0);
    let mut t = ScenarioBuilder::new(&open())
        .spawn(chaser, Some(P1), SpawnAt::Point(at))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(9, 5)))
        .start();
    t.without_auto_targeting()
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false)
        .run_until(2);
    let attrs = unit_def(chaser).turret.expect("a turret");
    let unit = t.sim().object(CHASER).expect("it lives");
    assert!(
        !crate::combat::turret::in_arc(
            &attrs,
            unit.facing,
            unit.pos,
            &Shape::of(t.sim().object(PREY).expect("it lives"))
        ),
        "out of its arc"
    );
    assert!(distance(t.sim()) <= range(chaser), "in Range");
    let mut shots = 0;
    while shots == 0 {
        assert!(t.sim().tick() < 600, "it never fired\n{}", t.ascii(None));
        let events = t.events().len();
        t.step();
        assert!(
            t.pos(CHASER.0).distance(at) < 16.0,
            "it went off at tick {}",
            t.sim().tick()
        );
        shots += t.events()[events..]
            .iter()
            .filter(|(_, e)| {
                matches!(e, SimEvent::Attacked { attacker, target, .. } if *attacker == CHASER && *target == PREY)
            })
            .count();
    }
}

/// Whether the prey's shape, or with `centre` its centre alone ([`Shape::point`]), is within `chaser`'s arc.
fn prey_in_arc(t: &TestSim, chaser: ObjectKind, centre: bool) -> bool {
    let attrs = unit_def(chaser).turret.expect("a turret");
    let unit = t.sim().object(CHASER).expect("it lives");
    let shape = Shape::of(t.sim().object(PREY).expect("it lives"));
    let shape = if centre { Shape::point(shape.centre()) } else { shape };
    crate::combat::turret::in_arc(&attrs, unit.facing, unit.pos, &shape)
}

/// Steps until the chaser fires at the prey, before tick `by`, never moving: aiming at the prey's centre, its turret at
/// the edge of its arc, its hull turns toward the centre only till the centre is at that edge, never squarely at it
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming: turret first, then hull).
fn fires_turning_to_the_arc_edge(t: &mut TestSim, chaser: ObjectKind, by: u32) {
    let half = unit_def(chaser).turret.expect("a turret").turn_angle / 2.0;
    let at = t.pos(CHASER.0);
    let off = |t: &TestSim| {
        let unit = t.sim().object(CHASER).expect("it lives");
        let centre = Shape::of(t.sim().object(PREY).expect("it lives")).centre();
        crate::math::wrap_angle(crate::math::vector_angle(centre - unit.pos) - unit.facing).abs()
    };
    let mut was = off(t);
    loop {
        assert!(t.sim().tick() < by, "it never fired\n{}", t.ascii(None));
        let events = t.events().len();
        t.step();
        let (tick, now) = (t.sim().tick(), off(t));
        assert!(t.pos(CHASER.0).distance(at) < 1e-3, "it moved at tick {tick}");
        assert!(
            now <= was + 1e-6 && now >= half - 1e-4,
            "tick {tick}: its target's centre {}° off its heading",
            now.to_degrees()
        );
        was = now;
        let fired = t.events()[events..].iter().any(|(_, e)| match e {
            SimEvent::Attacked { attacker, target, .. } => *attacker == CHASER && *target == PREY,
            SimEvent::ProjectileLaunched { shooter, target, .. } => *shooter == CHASER && *target == Some(PREY),
            _ => false,
        });
        if fired {
            assert!(
                (now - half).abs() < 1e-4,
                "tick {tick}: its target's centre at its arc's edge as it fires, {}° off",
                now.to_degrees()
            );
            return;
        }
    }
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2: a Lancer, standing, attacking a Seeker in
/// its Range whose centre is 20° off its facing, beyond its 30° arc, but whose near corners are within it: it aims at
/// once, and its hull turns on the spot only the 5° that bring the Seeker's centre to the arc's edge, where its turret
/// fires.
#[test]
fn a_target_with_only_its_edge_in_the_arc_is_fired_at_as_the_hull_brings_its_centre_to_the_arc() {
    let chaser = ObjectKind::Lancer;
    let at = START + Vec2::new(400.0, 0.0);
    let off = Vec2::from_angle(20.0f32.to_radians()) * 110.0;
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, chaser, P1, at)
        .spawn_unit_at(1, ObjectKind::Seeker, P2, at + off)
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false)
        .run_until(1);
    assert!(prey_in_arc(&t, chaser, false), "its near corners in the arc");
    assert!(!prey_in_arc(&t, chaser, true), "its centre out of it");
    assert!(
        distance(t.sim()) <= range(chaser) && distance(t.sim()) > gu(attack(chaser).min_range),
        "in Range"
    );
    fires_turning_to_the_arc_edge(&mut t, chaser, 200);
}

/// A Laser Battery, mobile, attacking a Factory in its Range whose centre is 21° off its facing, beyond its 30° arc,
/// but the nearest corner of whose footprint is 10° off, within it: its hull turns on the spot only till the Factory's
/// centre is at the arc's edge, and it fires.
#[test]
fn a_laser_battery_with_a_corner_of_a_building_in_its_arc_turns_only_till_its_centre_is_at_the_arc_edge() {
    let chaser = ObjectKind::LaserBattery;
    let mut t = ScenarioBuilder::new(&open())
        .spawn(chaser, Some(P1), SpawnAt::Point(Vec2::new(300.0, 270.0)))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(9, 5)))
        .start();
    t.without_auto_targeting()
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false)
        .run_until(1);
    assert!(prey_in_arc(&t, chaser, false), "a corner of it in the arc");
    assert!(!prey_in_arc(&t, chaser, true), "its centre out of it");
    assert!(distance(t.sim()) <= range(chaser), "in Range");
    fires_turning_to_the_arc_edge(&mut t, chaser, 300);
}

/// A Seeker halted against a standing target, in Range, sets off when the target flees at a quarter of its speed (a
/// target at half of it, 4.5 su a tick, outruns the Seeker's 0.28125 su a tick² start and leaves its Range of 256 su),
/// before the target leaves its Range, which it never does.
#[test]
fn a_halted_seeker_sets_off_after_its_target_before_it_leaves_range() {
    let chaser = ObjectKind::Seeker;
    let factor = half_speed_of(chaser) / 2.0;
    let mut t = chase(chaser, 200.0, false);
    for _ in 0..30 {
        tick(&mut t, factor);
    }
    let (step, _) = tick(&mut t, factor);
    assert_eq!(step, 0.0, "halted");
    assert_eq!(t.mover(CHASER.0).goal, MoveGoal::None, "halted");
    let fled = t.sim().tick() + 1;
    flee_at(&mut t, fled);
    let mut set_off = None;
    for _ in 0..150 {
        let (step, _) = tick(&mut t, factor);
        let at = t.sim().tick();
        assert!(
            distance(t.sim()) <= range(chaser),
            "the prey left the Range at tick {at}: {}",
            distance(t.sim())
        );
        if step > 0.0 && set_off.is_none() {
            set_off = Some(at);
        }
    }
    assert!(set_off.is_some(), "it never set off");
}

/// A Seeker after a standing target stops within its Range, a little inside it: at most the margin and its braking
/// distance from its top speed, and a step.
#[test]
fn a_seeker_stops_a_little_inside_its_range_of_a_standing_target() {
    let chaser = ObjectKind::Seeker;
    let mut t = chase(chaser, beyond(chaser), false);
    let mut still = 0;
    while still < 20 {
        assert!(t.sim().tick() < 600, "it never stopped\n{}", t.ascii(None));
        let (step, _) = tick(&mut t, 1.0);
        still = if step == 0.0 { still + 1 } else { 0 };
    }
    let speed = top_speed(chaser);
    let margin = speed * rules().tuning.orders.pursuit_margin_ticks as f32;
    let decel = crate::units::per_sec2(480.0);
    let braking = speed * (speed / decel + 1.0) / 2.0;
    let distance = distance(t.sim());
    assert!(distance <= range(chaser), "out of Range: {distance}");
    assert!(
        distance >= range(chaser) - margin - braking - speed,
        "too far in: {distance}"
    );
}

/// A Seeker after a fleeing target that then stops coasts in and stops within its Range.
#[test]
fn a_seeker_after_a_target_that_stops_stops_within_range() {
    let chaser = ObjectKind::Seeker;
    let factor = half_speed_of(chaser);
    let there = START + Vec2::new(beyond(chaser) + 400.0, 0.0);
    let mut t = chase_to(chaser, beyond(chaser), Some(there));
    let mut still = 0;
    while still < 20 {
        assert!(t.sim().tick() < 1000, "it never stopped\n{}", t.ascii(None));
        let (step, _) = tick(&mut t, factor);
        let prey_still = t.mover(PREY.0).velocity == Vec2::ZERO;
        still = if step == 0.0 && prey_still { still + 1 } else { 0 };
    }
    assert!(
        t.pos(PREY.0).distance(there) < 32.0,
        "the prey arrived: {}",
        t.pos(PREY.0)
    );
    assert!(
        distance(t.sim()) <= range(chaser),
        "out of Range: {}",
        distance(t.sim())
    );
}

/// A unit the rule leaves out, after a prey fleeing at half its top speed from `centres` away, stops once the prey
/// is in its Range, and stands while it stays there, as before.
fn stops_in_range(chaser: ObjectKind, centres: f32) {
    let factor = half_speed_of(chaser);
    let mut t = chase(chaser, centres, true);
    close(&mut t, chaser, factor);
    let mut stopped = false;
    for _ in 0..100 {
        let (step, _) = tick(&mut t, factor);
        assert!(!stopped || step == 0.0, "{chaser:?} set off at tick {}", t.sim().tick());
        stopped |= step == 0.0;
        if distance(t.sim()) > range(chaser) {
            assert!(stopped, "{chaser:?} never stopped in Range");
            return;
        }
    }
    assert!(stopped, "{chaser:?} never stopped in Range");
}

#[test]
fn infantry_stop_in_range_of_a_fleeing_target() {
    stops_in_range(ObjectKind::Peacekeeper, beyond(ObjectKind::Peacekeeper));
}

/// A Seeker halted against a standing target across a wall, its way to it bending round the wall's end: when the
/// target flees, it doesn't set off and halt from one tick to the next.
#[test]
fn a_pursuer_whose_way_bends_does_not_alternate_setting_off_and_halting() {
    let mut map = String::new();
    for row in 0..14 {
        let wall = if row < 10 { "M" } else { "." };
        map += &format!("{}{wall}{}\n", ".".repeat(12), ".".repeat(27));
    }
    let chaser = ObjectKind::Seeker;
    let factor = half_speed_of(chaser);
    // The prey's near side 10 su east of the wall (x 768 to 832), 842 − 608 = 234 su from the chaser's centre: in its
    // Range of 4 grid units.
    let (from, to) = (Vec2::new(608.0, 288.0), Vec2::new(842.0 + 44.0, 288.0));
    let mut t = ScenarioBuilder::new(&map).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, chaser, P1, from)
        .spawn_unit_at(1, ObjectKind::Seeker, P2, to)
        .order_at(2, P1, &[CHASER], OrderKind::Attack(PREY), false)
        .run_until(20);
    assert!(distance(t.sim()) <= range(chaser), "in Range across the wall");
    assert_eq!(t.mover(CHASER.0).goal, MoveGoal::None, "halted");
    let away = Vec2::new(gu(38.0), 288.0);
    let fled = t.sim().tick() + 1;
    t.order_at(fled, P2, &[PREY], OrderKind::Move(Target::Point(away)), false);
    let mut moving = false;
    let mut changes: Vec<u32> = Vec::new();
    for _ in 0..400 {
        tick(&mut t, factor);
        let now = t.mover(CHASER.0).goal != MoveGoal::None;
        if now != moving {
            changes.push(t.sim().tick());
            moving = now;
        }
    }
    assert!(
        changes.windows(2).all(|w| w[1] - w[0] > 2),
        "it set off and halted from one tick to the next: {changes:?}"
    );
    assert!(changes.len() <= 6, "{changes:?}");
}

/// A game saved and loaded in mid-chase plays on as without the save.
#[test]
fn a_save_in_mid_chase_plays_on_as_without_it() {
    let chaser = ObjectKind::Seeker;
    let factor = half_speed_of(chaser);
    let mut t = chase(chaser, beyond(chaser), true);
    close(&mut t, chaser, factor);
    for _ in 0..10 {
        tick(&mut t, factor);
    }
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..60 {
        tick(&mut t, factor);
        keep(&mut loaded, factor);
        loaded.step(&TickInputs::default());
        let at = t.sim().tick();
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {at}");
        assert_eq!(loaded.object(CHASER), t.sim().object(CHASER), "tick {at}");
    }
}

/// A Seeker on Hold Position fires at a target in its Range, and never sets off after it as it flees out of Range
/// (`systems/controls/command_behaviors.md > HoldingPosition`). Auto-targeting is on: a unit on Hold takes its targets
/// itself.
#[test]
fn a_unit_on_hold_never_sets_off_after_a_fleeing_target() {
    let chaser = ObjectKind::Seeker;
    let factor = half_speed_of(chaser);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, chaser, P1, START)
        .spawn_unit_at(
            1,
            ObjectKind::Seeker,
            P2,
            START + Vec2::new(range(chaser) / 2.0 + 32.0, 0.0),
        )
        .order_at(2, P1, &[CHASER], OrderKind::Hold, false)
        .order_at(
            2,
            P2,
            &[PREY],
            OrderKind::Move(Target::Point(Vec2::new(gu(62.0), START.y))),
            false,
        )
        .run_until(2);
    let mut shots = 0;
    for _ in 0..300 {
        let max = ObjectKind::Seeker.def().max_hp;
        t.sim_mut().object_mut(CHASER).expect("it lives").hp = max;
        let (step, fired) = tick(&mut t, factor);
        assert_eq!(step, 0.0, "it set off at tick {}", t.sim().tick());
        shots += fired;
    }
    assert!(shots > 0, "it never fired");
    assert!(distance(t.sim()) > range(chaser), "the prey never left its Range");
}
