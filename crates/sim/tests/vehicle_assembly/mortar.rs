//! The Bike's mortar (`factions/syndicate/units/assault_bike.md`, `> Placeholder stats`), and its wheels (it crushes
//! nothing). On an open field, both players the Syndicate's, no structure: units only, debug-spawned, auto-targeting
//! off.

use std::f32::consts::PI;

use sc_sim::combat::{AttackPhase, LIGHT_INFANTRY_AREA, overlap, turret_facing};
use sc_sim::math;
use sc_sim::orders::Behaviour;

use super::*;

/// The mortar's circle: AoERadius 48 su, its area π × 48² su², and its Damage 80 total over the circle.
const RADIUS: f32 = 48.0;
const CIRCLE: f32 = PI * RADIUS * RADIUS;
const DAMAGE: f32 = 80.0;
/// Half the turret's TurnAngle of 40° total, radians: either side of the Bike's facing.
const HALF_ARC: f32 = 20.0 * PI / 180.0;
/// `tuning::combat::Combat::facing_tolerance`: 1°.
const TOLERANCE: f32 = PI / 180.0;
/// A Guard's radius and area: its Silhouette is round (`systems/units.md > Unit > Silhouette`; PointArmor 1,
/// `factions/syndicate/units/guard.md`).
const GUARD: ObjectKind = ObjectKind::Guard;
const GUARD_RADIUS: f32 = sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0;
const GUARD_AREA: f32 = PI * GUARD_RADIUS * GUARD_RADIUS;

/// An open `w` × `h` field, both players the Syndicate's, auto-targeting off.
fn field(w: usize, h: usize) -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(w, h))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .start();
    t.without_auto_targeting();
    t
}

/// A projectile launched so far (`SimEvent::ProjectileLaunched`): none homes in.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Launch {
    tick: Tick,
    shooter: ObjectId,
    from: Vec2,
    to: Vec2,
    lands_at: Tick,
}

fn launches(t: &TestSim) -> Vec<Launch> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter,
                from,
                to,
                lands_at,
                homing,
                ..
            } => {
                assert!(!homing, "a mortar round flies to a spot");
                Some(Launch {
                    tick: *tick,
                    shooter,
                    from,
                    to,
                    lands_at,
                })
            }
            _ => None,
        })
        .collect()
}

/// The blasts so far: their tick and centre, each of the AoERadius.
fn blasts(t: &TestSim) -> Vec<(Tick, Vec2)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast { at, radius, .. } => {
                assert_eq!(radius, RADIUS, "an AoERadius of 48 su");
                Some((*tick, at))
            }
            _ => None,
        })
        .collect()
}

/// The HP `target` took in each hit so far: (tick, damage).
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == target => Some((*tick, damage)),
            _ => None,
        })
        .collect()
}

/// `systems/combat.md > AoEDamage` for an object `inside` su² of whose `area` su² lie inside the circle, of PointArmor
/// `point`, hit with the directional multiplier `directional`: its share of the 80, less its effective armour (its
/// PointArmor for each light infantry area inside, `systems/units.md > FullArmor`), at least its share of the
/// MinimumDamage of 0.5.
fn expected(inside: f32, area: f32, point: f32, directional: f32) -> f32 {
    let fraction = inside / area;
    ((DAMAGE * inside / CIRCLE - point * inside / LIGHT_INFANTRY_AREA) * directional).max(0.5 * fraction)
}

/// The area of `id`'s shape inside the circle around `at`: a round one's, the two circles' lens ([`lens`]).
fn inside(t: &TestSim, id: ObjectId, at: Vec2) -> f32 {
    let shape = shape(t, id);
    if let Some(radius) = shape.round() {
        return lens(at.distance(shape.centre()), RADIUS, radius);
    }
    let (lo, hi) = shape.bounds();
    overlap(at, RADIUS, lo, hi)
}

/// The area two circles share, of radii `r0` and `r1`, their centres `d` apart: none apart, the smaller one's inside
/// the other, else the two segments their common chord cuts off.
fn lens(d: f32, r0: f32, r1: f32) -> f32 {
    if d >= r0 + r1 {
        return 0.0;
    }
    if d <= (r0 - r1).abs() {
        let r = r0.min(r1);
        return PI * r * r;
    }
    let x0 = (d * d + r0 * r0 - r1 * r1) / (2.0 * d);
    let segment = |r: f32, x: f32| {
        let acos = PI / 2.0 - math::asin((x / r).clamp(-1.0, 1.0));
        r * r * acos - x * math::sqrt((r * r - x * x).max(0.0))
    };
    segment(r0, x0) + segment(r1, d - x0)
}

/// The area of Bike `id`'s trapezoid inside the circle around `at`, summed across its length in its own frame: at `x`
/// along its facing from its centre it spans ±(15 − x ÷ 12) su across (12 at its front, 18 at its rear), the circle
/// ±√(48² − (x − cx)²) about the circle's centre (`cx`, `cy`) in that frame.
fn bike_inside(t: &TestSim, id: ObjectId, at: Vec2) -> f32 {
    const STEPS: u32 = 100_000;
    let o = object(t, id);
    let along = math::facing_vector(o.facing);
    let (cx, cy) = (
        f64::from((at - o.pos).dot(along)),
        f64::from((at - o.pos).dot(along.perp())),
    );
    let (length, radius) = (f64::from(BIKE_LENGTH), f64::from(RADIUS));
    let (front, rear) = (f64::from(BIKE_FRONT), f64::from(BIKE_WIDTH));
    let step = length / f64::from(STEPS);
    let mut area = 0.0;
    for k in 0..STEPS {
        let x = -length / 2.0 + (f64::from(k) + 0.5) * step;
        let half = rear / 2.0 + (front - rear) / 2.0 * (x / length + 0.5);
        let u = x - cx;
        if u.abs() < radius {
            let chord = (radius * radius - u * u).sqrt();
            area += (half.min(cy + chord) - (-half).max(cy - chord)).max(0.0) * step;
        }
    }
    area as f32
}

/// Steps until the first launch, at most `ticks` ticks.
fn until_launched(t: &mut TestSim, ticks: Tick) -> Launch {
    step_until(t, ticks, "the launch", |t| !launches(t).is_empty());
    launches(t)[0]
}

/// The mortar hits a group by the area rule (`systems/combat.md > AoEDamage`), from a DoublyDisjointed round (`>
/// AttackAttributes`). Player 1's Bike, facing east, attacks the middle one of player 2's three Guards in a row 4 grid
/// units east of it, 45 su apart; a fourth stands 80 su south of the middle one. The round leaves from the Bike for the
/// middle Guard's spot and lands there 13 ticks later (256 su at 20 su a tick, 12.8 rounded up). The middle Guard,
/// wholly inside the 48 su circle, takes 80 × its area / 7238.2 less its armour (1 for each light infantry area it
/// covers), about 12.29; each of the two beside it, partly inside, its share of the 80 less its share of the armour;
/// the fourth, out of the circle, nothing.
#[test]
fn a_round_hits_a_group_by_the_area_rule() {
    let mut t = field(16, 10);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(256.0, 0.0);
    let (bike, middle) = (id(1), id(3));
    t.spawn_unit_at(1, BIKE, P1, from);
    for spot in [
        at - Vec2::new(45.0, 0.0),
        at,
        at + Vec2::new(45.0, 0.0),
        at + Vec2::new(0.0, 80.0),
    ] {
        t.spawn_unit_at(1, GUARD, P2, spot);
    }
    t.at(2, P1, order(&[bike], OrderKind::Attack(middle)));
    let launch = until_launched(&mut t, 80);
    let lands_at = launch.tick + 13;
    assert_eq!(
        (launch.shooter, launch.from, launch.to, launch.lands_at),
        (bike, from, at, lands_at)
    );
    run_checked(&mut t, lands_at - 1);
    assert_eq!(blasts(&t), [], "in the air");
    step_checked(&mut t);
    assert_eq!(blasts(&t), [(lands_at, at)]);
    let whole = expected(GUARD_AREA, GUARD_AREA, 1.0, 1.0);
    assert!((whole - 12.286).abs() < 1e-3, "{whole}");
    for guard in [id(2), middle, id(4)] {
        let inside = inside(&t, guard, at);
        assert!(inside > 0.0);
        let [(tick, taken)] = hits_on(&t, guard)[..] else {
            panic!("{guard:?} hit once: {:?}", hits_on(&t, guard));
        };
        assert_eq!(tick, lands_at);
        let share = expected(inside, GUARD_AREA, 1.0, 1.0);
        assert!((taken - share).abs() < 1e-4, "{guard:?}: {taken}, not {share}");
        let full = GUARD.def().max_hp.unwrap();
        assert!((object(&t, guard).hp.unwrap() - (full - taken)).abs() < 1e-4);
    }
    let partly = inside(&t, id(2), at);
    assert!(partly < GUARD_AREA - 100.0, "the two beside it partly: {partly}");
    assert_eq!(hits_on(&t, id(5)), [], "out of the circle");
    assert_eq!(hits_on(&t, bike), []);
}

/// The round is slow and dodgeable (`> AttackAttributes`): player 1's Bike attacks player 2's Bike, facing east 4 grid
/// units east of it, which stands, then, in the second game, drives off east as the round's Firing begins, at the end
/// of the Aiming. Standing, it takes the whole of its trapezoid's share of the 80 (its 72 × 36 box wholly inside the
/// circle, its corners 40.2 su from the centre): 80 × 2160 ÷ 7238.2, less its armour (PointArmor 0), times its side-on
/// 1 (`systems/combat.md > DirectionalArmor`, a vehicle's, from the circle's centre: its own), about 23.873; driving
/// off, it is out of the circle when the round lands where it stood, and takes nothing.
#[test]
fn a_bike_that_drives_off_as_the_round_is_fired_dodges_it() {
    for drives in [false, true] {
        let mut t = field(30, 10);
        let from = Vec2::new(200.0, 320.0);
        let stood = from + Vec2::new(256.0, 0.0);
        let (bike, target) = (id(1), id(2));
        t.spawn_unit_at(1, BIKE, P1, from).spawn_unit_at(1, BIKE, P2, stood);
        t.at(2, P1, order(&[bike], OrderKind::Attack(target)));
        run_checked(&mut t, 1);
        let firing = |t: &TestSim| {
            let phase = object(t, bike).attack.as_ref().and_then(|attack| attack.phase);
            matches!(phase, Some(AttackPhase::FiringAt { .. }))
        };
        step_until(&mut t, 80, "the Firing", firing);
        let Some(AttackPhase::FiringAt { at, .. }) = object(&t, bike).attack.as_ref().and_then(|a| a.phase) else {
            unreachable!()
        };
        assert_eq!(at, stood, "where it stood at the end of the Aiming");
        if drives {
            let away = Target::Point(Vec2::new(1800.0, 320.0));
            t.order_at(t.sim().tick() + 1, P2, &[target], OrderKind::Move(away), false);
        }
        let launch = until_launched(&mut t, 10);
        assert_eq!(launch.to, stood);
        run_checked(&mut t, launch.lands_at);
        assert_eq!(blasts(&t), [(launch.lands_at, stood)]);
        let o = object(&t, target);
        if drives {
            assert!(!shape(&t, target).overlaps(&Shape::silhouette(BIKE, stood, 0.0)));
            assert!(inside(&t, target, stood) == 0.0, "clear of the circle: at {}", o.pos);
            assert_eq!((hits_on(&t, target), o.hp), (vec![], Some(85.0)), "untouched");
        } else {
            let whole = BIKE_AREA;
            assert_eq!(
                inside(&t, target, stood),
                BIKE_LENGTH * BIKE_WIDTH,
                "its box wholly inside"
            );
            assert!((bike_inside(&t, target, stood) - whole).abs() < 0.01, "wholly inside");
            let share = expected(whole, whole, 0.0, 1.0);
            assert!((share - 23.873).abs() < 0.01, "{share}");
            let [(_, taken)] = hits_on(&t, target)[..] else {
                panic!("one hit: {:?}", hits_on(&t, target));
            };
            assert!((taken - share).abs() < 1e-4, "{taken}, not {share}");
        }
    }
}

/// The mortar can Attack Ground (`systems/controls/commands.md > AttackGround`), and it is ground only (the blast's
/// domain is the attack's TargetDomain, Ground, which hits Ground and surfaced Underground units, not Air ones, and
/// friendly fire applies, whoever owns them): player 1's Bike fires at a spot of the open field 4 grid units east,
/// where player 1's own Guard stands under player 2's Phantom (a HoverCraft, of the Air domain), and keeps firing
/// there, one round every 64 ticks. Each round's blast hits the Guard, its own player's, wholly inside the circle, for
/// its 12.29; the Phantom above it, never. In another game, an Attack on the Phantom itself finds no target
/// (`systems/combat.md > ValidTarget`: its TargetDomain, Ground, doesn't reach the air): the Bike never fires at it.
#[test]
fn it_attacks_the_ground_and_its_blast_hits_ground_units_only() {
    let mut t = field(16, 10);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(256.0, 0.0);
    let (bike, guard, phantom) = (id(1), id(2), id(3));
    t.spawn_unit_at(1, BIKE, P1, from)
        .spawn_unit_at(1, GUARD, P1, at)
        .spawn_unit_at(1, ObjectKind::Phantom, P2, at);
    run_checked(&mut t, 1);
    assert_eq!(gate(&t, P1, order(&[bike], OrderKind::AttackGround(at))), Ok(()));
    assert_eq!(object(&t, phantom).pos, at, "over the Guard");
    t.at(2, P1, order(&[bike], OrderKind::AttackGround(at)));
    let first = until_launched(&mut t, 80);
    run_checked(&mut t, first.tick + 64 + 13);
    let thrown: Vec<(Tick, Vec2)> = launches(&t).iter().map(|launch| (launch.tick, launch.to)).collect();
    assert_eq!(
        thrown,
        [(first.tick, at), (first.tick + 64, at)],
        "one round per 64 frames"
    );
    let landed: Vec<Tick> = blasts(&t).iter().map(|&(tick, _)| tick).collect();
    assert_eq!(landed, [first.lands_at, first.lands_at + 64]);
    let taken: Vec<f32> = hits_on(&t, guard).iter().map(|&(_, damage)| damage).collect();
    let whole = expected(GUARD_AREA, GUARD_AREA, 1.0, 1.0);
    assert!(
        taken.len() == 2 && taken.iter().all(|&d| (d - whole).abs() < 1e-4),
        "{taken:?}"
    );
    let full = ObjectKind::Phantom.def().max_hp;
    assert_eq!(
        (hits_on(&t, phantom), object(&t, phantom).hp),
        (vec![], full),
        "the air unit, never"
    );
    assert!(object(&t, phantom).pos.distance(at) < 1.0, "it stayed over the blasts");
    let mut t = field(16, 10);
    t.spawn_unit_at(1, BIKE, P1, from)
        .spawn_unit_at(1, ObjectKind::Phantom, P2, at);
    run_checked(&mut t, 1);
    assert_eq!(
        gate(&t, P1, order(&[id(1)], OrderKind::Attack(id(2)))),
        Err(Reject::CannotHit(id(2))),
        "an order to attack an aircraft is refused"
    );
    t.at(2, P1, order(&[id(1)], OrderKind::Attack(id(2))));
    run_checked(&mut t, 200);
    assert_eq!(launches(&t), [], "never fired at the air unit");
}

/// An idle Bike, auto-targeting on, ignores an aircraft overhead: a Phantom hovering 4 grid units off, well within its
/// sight and Range, draws no round (`systems/combat.md > ValidTarget`; `factions/syndicate/units/assault_bike.md >
/// AttackAttributes`).
#[test]
fn an_idle_bike_ignores_an_aircraft_overhead() {
    let mut t = ScenarioBuilder::new(&flat(16, 10))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .start();
    t.spawn_unit_at(1, BIKE, P1, Vec2::new(200.0, 320.0)).spawn_unit_at(
        1,
        ObjectKind::Phantom,
        P2,
        Vec2::new(456.0, 320.0),
    );
    run_checked(&mut t, 300);
    assert_eq!(launches(&t), [], "the idle Bike never fired at the air unit");
}

/// The Bike's blast is the Grenadier's (`factions/syndicate/units/assault_bike.md > AttackAttributes`): the same
/// 48 su circle on the same domain, so a shell and a grenade landing on one spot catch the same units (the area rule
/// in `a_round_hits_a_group_by_the_area_rule` and the Grenadier's in `tests/grenadier.rs`).
#[test]
fn the_bikes_blast_is_the_grenadiers() {
    let blast = |kind: ObjectKind| kind.def().unit.as_ref().unwrap().attack.unwrap().target_type;
    assert_eq!(blast(BIKE), blast(ObjectKind::Grenadier));
    assert!(matches!(blast(BIKE), sc_sim::defs::TargetType::AoE { radius, .. } if radius * 64.0 == RADIUS));
}

/// Unit `bike`'s angle off its facing to `at`, radians in `(-PI, PI]`, and its turret's.
fn off_facing(t: &TestSim, bike: ObjectId, at: Vec2) -> (f32, f32) {
    let o = object(t, bike);
    let towards = math::vector_angle(at - o.pos);
    let turret = turret_facing(o).expect("a turret");
    (math::wrap_angle(towards - o.facing), math::wrap_angle(towards - turret))
}

/// Whether any part of unit `of`'s Silhouette lies within `half` radians either side of the direction `base` from unit
/// `bike`: the bearings of its corners off `base` reach into ±`half`; a round one's, those of the points its tangents
/// from `bike` touch (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2: any part of a target's
/// shape counts). For a Silhouette ahead, less than a half turn off `base`.
fn reaches(t: &TestSim, bike: ObjectId, of: ObjectId, base: f32, half: f32) -> bool {
    let from = object(t, bike).pos;
    let shape = shape(t, of);
    let offs: Vec<f32> = match shape.round() {
        Some(radius) => {
            let centre = math::wrap_angle(math::vector_angle(shape.centre() - from) - base);
            let tangent = math::asin(radius / shape.centre().distance(from));
            vec![centre - tangent, centre + tangent]
        }
        None => (shape.corners())
            .map(|corner| math::wrap_angle(math::vector_angle(corner - from) - base))
            .collect(),
    };
    offs.iter().any(|&off| off <= half) && offs.iter().any(|&off| off >= -half)
}

/// Whether a part of player 2's Guard (2) is within the arc of `bike`'s mortar, 20° either side of its facing, and
/// its turret onto it.
fn aimed_at_guard(t: &TestSim, bike: ObjectId) -> (bool, bool) {
    let o = object(t, bike);
    let aim = turret_facing(o).expect("a turret");
    (
        reaches(t, bike, id(2), o.facing, HALF_ARC + TOLERANCE),
        reaches(t, bike, id(2), aim, 2.0 * TOLERANCE),
    )
}

/// `bike`'s attack phase now.
fn phase(t: &TestSim, bike: ObjectId) -> Option<AttackPhase> {
    object(t, bike).attack.as_ref().and_then(|attack| attack.phase)
}

/// Player 1's Bike, standing and facing east at (640, 1100) of an open 30 × 24 field, ordered in tick 2 to attack
/// player 2's Guard, `far` su off on a bearing `degrees` north of east; tick 1 has run.
fn bearing_game(degrees: f32, far: f32) -> (TestSim, Vec2) {
    let mut t = field(30, 24);
    let from = Vec2::new(640.0, 1100.0);
    let at = from + math::facing_vector(-degrees.to_radians()) * far;
    t.spawn_unit_at(1, BIKE, P1, from).spawn_unit_at(1, GUARD, P2, at);
    t.at(2, P1, order(&[id(1)], OrderKind::Attack(id(2))));
    run_checked(&mut t, 1);
    (t, at)
}

/// The Bike's turret with a narrow arc (`> Placeholder stats`;
/// `systems/controls/command_behaviors.md > AttackingObject`, steps 2 and 4). Player 1's Bike, standing and facing
/// east, attacks player 2's Guard. 4 grid units off and 15° north of its facing, within the arc and in range: it fires
/// from where it stands, its hull still, its turret turned the 15° onto the Guard in one tick of its 15° a tick. 400 su
/// off (out of its range) and 60°, 90° and 120° off, out of the arc: it drives on, turning toward the Guard as its
/// wheels let it (it can't turn on the spot: the wheeled invariant W1 checks every tick), and its Aiming ends, the
/// round's spot locked, only with a part of the Guard within 20° of its facing (any part counts) and its turret onto
/// it.
#[test]
fn it_fires_from_its_40_degree_turret_once_its_hull_points_the_target_into_the_arc() {
    let (mut t, at) = bearing_game(15.0, 256.0);
    let bike = id(1);
    step_until(&mut t, 4, "the turret turns", |t| phase(t, bike).is_some());
    let launch = until_launched(&mut t, 20);
    let o = object(&t, bike);
    assert_eq!(
        (o.pos, o.facing, launch.from, launch.to),
        (Vec2::new(640.0, 1100.0), 0.0, o.pos, at)
    );
    let (off, turret) = off_facing(&t, bike, at);
    assert!(
        (off + 15.0_f32.to_radians()).abs() < 1e-4 && turret.abs() < 1e-4,
        "{off}, {turret}"
    );
    for degrees in [60.0, 90.0, 120.0] {
        let (mut t, at) = bearing_game(degrees, 400.0);
        let aimed = |t: &TestSim| matches!(phase(t, bike), Some(AttackPhase::FiringAt { .. }));
        step_until(&mut t, 400, "the Aiming ends", aimed);
        let (off, turret) = off_facing(&t, bike, at);
        assert_eq!(
            aimed_at_guard(&t, bike),
            (true, true),
            "{degrees}°: its centre {}° off its facing, {}° off its turret",
            off.to_degrees(),
            turret.to_degrees()
        );
        let o = object(&t, bike);
        assert!(
            o.pos.distance(Vec2::new(640.0, 1100.0)) > 100.0,
            "{degrees}°: it drove on"
        );
        assert!(
            math::wrap_angle(o.facing).abs() > 40.0_f32.to_radians(),
            "{degrees}°: its hull turned"
        );
        let launch = until_launched(&mut t, 4);
        assert_eq!(launch.to, at, "{degrees}°");
    }
}

/// A unit that can't turn in place stops where it will still have the target in its arc at rest
/// (`systems/controls/command_behaviors.md > AttackingObject` step 2: Locomotion = Stopping; `orders::engage`'s
/// `rests_in_arc`): player 1's Bike, standing and facing east, attacks player 2's Guard 4 grid units off, in its range,
/// 45°, 60° or 90° north of its facing, out of its arc. It drives on, turning as its wheels let it, and stops only
/// where the Guard will still be in its arc at rest: braking straight on (Stopping + Turning is invalid), it keeps a
/// part of the Guard within 20° of its facing from its Aiming to its launch, and fires at it, its turret onto it. (Were
/// it to brake as soon as the Guard came into its arc, then coasting on straight the Guard would slip out of it again,
/// its Aiming cancelled, and it would end beside the Guard and give the Attack up without firing.) The Guard lies
/// inside the circle it turns on, or less than 2.5 grid units beyond its rim (`orders::aim`'s margin of a grid unit,
/// and its mortar's MinRange, 1.5 grid units): it can't aim from where it stands (`> Can't aim from where it stands`),
/// so it repositions first, straight on (a vehicle backs up only on the Reverse order) until the Guard lies that far
/// beyond the rim, and comes round onto it from there, to rest beyond its MinRange, so that its own blast never hits
/// it.
#[test]
fn a_bike_drives_on_until_a_target_in_range_far_out_of_its_arc_stays_in_it_at_rest_and_fires() {
    let bike = id(1);
    for degrees in [45.0, 60.0, 90.0] {
        let (mut t, at) = bearing_game(degrees, 256.0);
        let mut aiming = false;
        let launch = loop {
            step_checked(&mut t);
            aiming |= phase(&t, bike).is_some();
            if aiming {
                let (off, _) = off_facing(&t, bike, at);
                assert!(
                    aimed_at_guard(&t, bike).0,
                    "{degrees}°: its centre {}° off its facing in tick {}",
                    off.to_degrees(),
                    t.sim().tick()
                );
            }
            if let Some(&launch) = launches(&t).first() {
                break launch;
            }
            let current = (object(&t, bike).orders.as_ref()).and_then(|orders| orders.current.as_ref());
            assert!(current.is_some(), "{degrees}°: the Attack goes on");
            assert!(t.sim().tick() < 200, "{degrees}°: it fires");
        };
        assert_eq!((launch.shooter, launch.to), (bike, at), "{degrees}°");
        let (_, turret) = off_facing(&t, bike, at);
        assert!(
            aimed_at_guard(&t, bike).1,
            "{degrees}°: its turret {}° off its centre",
            turret.to_degrees()
        );
        let o = object(&t, bike);
        assert!(
            o.pos.distance(Vec2::new(640.0, 1100.0)) > 100.0,
            "{degrees}°: it drove on"
        );
        assert!(
            math::wrap_angle(o.facing).abs() > HALF_ARC,
            "{degrees}°: its hull turned"
        );
        run_for(&mut t, 60);
        let hp = |t: &TestSim, of| t.sim().object(of).and_then(|o| o.hp);
        assert!(
            hp(&t, id(2)) < GUARD.def().max_hp,
            "{degrees}°: the round hits the Guard"
        );
        assert_eq!(hp(&t, bike), Some(85.0), "{degrees}°: its own blast misses it");
    }
}

/// Can't aim from where it stands (`systems/controls/command_behaviors.md > AttackingObject`; `orders::aim`). Player
/// 1's Bike, standing and facing east, attacks player 2's Guard 3 grid units off, 120° or 125° north of its facing: in
/// its range, out of its arc, inside the circle it turns on (its radius 128 su), near the rim. It drives straight on,
/// east, until the Guard lies 2.5 grid units beyond the circle's rim (the margin, and its mortar's MinRange), more than
/// 64 su, comes round onto it, and fires at it from beyond its MinRange and its own round's blast, the Attack running
/// all the while.
#[test]
fn a_bike_repositions_from_a_target_inside_its_turning_circle_and_fires() {
    let bike = id(1);
    for degrees in [120.0, 125.0] {
        let (mut t, at) = bearing_game(degrees, 192.0);
        let mut east = 0.0_f32;
        let launch = loop {
            step_checked(&mut t);
            if let Some(&launch) = launches(&t).first() {
                break launch;
            }
            east = east.max(object(&t, bike).pos.x - 640.0);
            let current = (object(&t, bike).orders.as_ref()).and_then(|orders| orders.current.as_ref());
            assert!(current.is_some(), "{degrees}°: the Attack goes on");
            assert!(t.sim().tick() < 200, "{degrees}°: it fires");
        };
        assert_eq!((launch.shooter, launch.to), (bike, at), "{degrees}°");
        assert!(east > 64.0, "{degrees}°: it drove straight on first, {east} su");
        run_for(&mut t, 80);
        let hp = |t: &TestSim, of| t.sim().object(of).and_then(|o| o.hp);
        assert!(
            hp(&t, id(2)) < GUARD.def().max_hp,
            "{degrees}°: the round hits the Guard"
        );
        assert_eq!(hp(&t, bike), Some(85.0), "{degrees}°: its own blast misses it");
    }
}

/// A grid of close targets, every one in the Bike's range and out of its arc ([`bearing_game`]: the Guard 168 to 224 su
/// off, every 8, and 50° to 130° north of its facing, every 5°): it fires in every one, within 240 ticks, its Attack
/// never given up, from 96 to 384 su off the Guard (its MinRange and its Range), measured from its centre to the
/// Guard's edge (`systems/combat.md > Range Measurement`), beyond its mortar's MinRange of 1.5 grid units: it plans its
/// way to a firing position (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Approach to a
/// firing position), the fastest way to one from which the Guard is in Range and part of it in its arc, at 12 su a tick
/// and on a 160 su circle, so it fires from wherever in its Range that is; and its own blast never hits it.
#[test]
fn it_fires_at_every_close_target_of_the_grid_beyond_its_own_blast() {
    let bike = id(1);
    for far in (168..=224).step_by(8) {
        for degrees in (50..=130).step_by(5) {
            let (mut t, at) = bearing_game(degrees as f32, far as f32);
            let launch = loop {
                step_checked(&mut t);
                if let Some(&launch) = launches(&t).first() {
                    break launch;
                }
                let current = (object(&t, bike).orders.as_ref()).and_then(|orders| orders.current.as_ref());
                assert!(current.is_some(), "{far} su, {degrees}°: the Attack goes on");
                assert!(t.sim().tick() < 240, "{far} su, {degrees}°: it fires");
            };
            assert_eq!(launch.to, at, "{far} su, {degrees}°");
            let off = shape(&t, bike).range_to(&shape(&t, id(2)));
            assert!(
                (96.0..=384.0).contains(&off),
                "{far} su, {degrees}°: fired from {off} su off"
            );
            run_for(&mut t, 80);
            assert_eq!(
                object(&t, bike).hp,
                Some(85.0),
                "{far} su, {degrees}°: its own blast misses it"
            );
        }
    }
}

/// Order a Bike to attack a target 80 su to its side, edge to edge: the Guard, 80 su north of player 1's Bike, is 96 su
/// from its centre to the Guard's edge (`systems/combat.md > Range Measurement`), exactly its mortar's MinRange of 1.5
/// grid units (`factions/syndicate/units/assault_bike.md > Placeholder stats`), so not inside it and no back-off
/// (`systems/controls/command_behaviors.md > Target inside MinRange`). It plans its way to a firing position
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Approach to a firing position): it loops
/// round, its hull pointing the Guard into its arc, and fires within 172 ticks (the time driving straight at the Guard
/// takes), from beyond MinRange, round after round until the Guard falls, its own HP whole.
#[test]
fn ordered_onto_a_target_at_its_min_range_beside_it_the_bike_loops_round_and_fires_from_beyond_it() {
    let mut t = field(30, 24);
    let (bike, guard) = (id(1), id(2));
    let from = Vec2::new(640.0, 1100.0);
    // Its half width 16 su, and the Guard's radius.
    let at = from + Vec2::new(0.0, -(16.0 + 80.0 + GUARD_RADIUS));
    t.spawn_unit_at(1, BIKE, P1, from).spawn_unit_at(1, GUARD, P2, at);
    t.at(2, P1, order(&[bike], OrderKind::Attack(guard)));
    run_checked(&mut t, 1);
    assert!((shape(&t, bike).range_to(&shape(&t, guard)) - 96.0).abs() < 1e-3);
    let first = loop {
        step_checked(&mut t);
        if let Some(&launch) = launches(&t).first() {
            break launch;
        }
        assert!(t.sim().tick() <= 172, "it fires no later than tick 172");
    };
    assert_eq!((first.shooter, first.to), (bike, at));
    let off = shape(&t, bike).range_to(&shape(&t, guard));
    assert!(off >= 96.0, "it fires from {off} su off, beyond MinRange");
    let (off, turret) = off_facing(&t, bike, at);
    assert_eq!(
        aimed_at_guard(&t, bike),
        (true, true),
        "it came round: its centre {}° off its facing, {}° off its turret",
        off.to_degrees(),
        turret.to_degrees()
    );
    step_until(&mut t, 1200, "the Guard falls", |t| t.sim().object(guard).is_none());
    run_for(&mut t, 80);
    assert!(launches(&t).len() > 1, "round after round");
    assert_eq!(object(&t, bike).hp, Some(85.0), "its own rounds never hit it");
}

/// Player 1's Bike, standing and facing east at (640, 1100) of an open 30 × 24 field, ordered in tick 2 to attack the
/// ground `far` su off on a bearing `degrees` north of east; tick 1 has run.
fn ground_game(degrees: f32, far: f32) -> (TestSim, Vec2) {
    let mut t = field(30, 24);
    let from = Vec2::new(640.0, 1100.0);
    let at = from + math::facing_vector(-degrees.to_radians()) * far;
    t.spawn_unit_at(1, BIKE, P1, from);
    t.at(2, P1, order(&[id(1)], OrderKind::AttackGround(at)));
    run_checked(&mut t, 1);
    (t, at)
}

/// Attack Ground at a spot in range but out of its arc: the Bike repositions and keeps shelling the spot, and doesn't
/// circle it forever (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`; `orders::attack_ground`
/// and `orders::aim`). Player 1's Bike, standing and facing east, attacks the ground in its range, out of its arc: 96
/// to 256 su off, every 32, and 30° to 150° north of its facing, every 15°. In every one it plans its way to a firing
/// position (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`), fires at the spot within 200
/// ticks from beyond its MinRange of 1.5 grid units, measured from its centre
/// (`systems/combat.md > Range Measurement`), and goes on, from where it stopped, one round every 64 frames, the order
/// running. A Bike still moving as its round lands may drive into the blast and take its share
/// (`factions/syndicate/units/assault_bike.md > Placeholder stats`): its HP is not this test's.
#[test]
fn attacking_the_ground_out_of_its_arc_it_repositions_and_keeps_shelling_the_spot() {
    let bike = id(1);
    for far in (96..=256).step_by(32) {
        for degrees in (30..=150).step_by(15) {
            let (mut t, at) = ground_game(degrees as f32, far as f32);
            let first = loop {
                step_checked(&mut t);
                if let Some(&launch) = launches(&t).first() {
                    break launch;
                }
                assert!(t.sim().tick() < 400, "{far} su, {degrees}°: it fires");
            };
            let off = object(&t, bike).pos.distance(at);
            assert!(
                off >= 96.0,
                "{far} su, {degrees}°: it fires from {off} su off, beyond its MinRange"
            );
            run_checked(&mut t, first.tick + 4 * 64 + 16);
            let thrown: Vec<(Tick, Vec2)> = launches(&t).iter().map(|launch| (launch.tick, launch.to)).collect();
            let every: Vec<(Tick, Vec2)> = (0..5).map(|n| (first.tick + 64 * n, at)).collect();
            assert_eq!(thrown, every, "{far} su, {degrees}°: one round per 64 frames");
            run_for(&mut t, 80);
            let current = (object(&t, bike).orders.as_ref()).and_then(|orders| orders.current.as_ref());
            assert!(current.is_some(), "{far} su, {degrees}°: the order goes on");
        }
    }
}

/// Its own blast never hits a Bike at rest (`factions/syndicate/units/assault_bike.md > Placeholder stats`: the
/// mortar's MinRange). Player 1's Bike, at rest, turned to each facing, every 15°, is ordered to Attack Ground straight
/// ahead, 1.5 grid units off (96 su from its centre, `systems/combat.md > Range Measurement`, and a thousandth, clear
/// of rounding): in its arc, and not inside its MinRange. It fires from where it stands, round after round, each round
/// landing on the spot, and is never hit: the blast reads its shape (`combat::area`), turned with it, whose front edge
/// crosses the line to the spot 36 su ahead of its centre (half its 72 su length), so it stays 60 su from the spot,
/// beyond the 48 su circle.
#[test]
fn a_bike_at_rest_attacking_the_ground_at_its_min_range_is_clear_of_its_own_blast_at_every_facing() {
    let bike = id(1);
    let from = Vec2::new(640.0, 760.0);
    for degrees in (0..360).step_by(15) {
        let facing = (degrees as f32).to_radians();
        let at = from + math::facing_vector(facing) * (96.0 + 1e-3);
        let mut t = field(30, 24);
        t.spawn_unit_at(1, BIKE, P1, from);
        t.at(2, P1, order(&[bike], OrderKind::AttackGround(at)));
        run_checked(&mut t, 1);
        // Turned outside the rules: the invariant checks start again from the turned Bike.
        t.face(1, facing).check_invariants(true);
        let first = until_launched(&mut t, 80);
        run_checked(&mut t, first.tick + 3 * 64 + 40);
        let landed: Vec<(Tick, Vec2)> = launches(&t).iter().map(|launch| (launch.lands_at, launch.to)).collect();
        assert_eq!(blasts(&t), landed, "{degrees}°: each round lands");
        assert_eq!(landed.len(), 4, "{degrees}°: round after round");
        assert!(landed.iter().all(|&(_, to)| to == at), "{degrees}°: on the spot");
        let o = object(&t, bike);
        assert_eq!((o.pos, o.facing), (from, facing), "{degrees}°: it never moves");
        assert_eq!(inside(&t, bike, at), 0.0, "{degrees}°: its box is clear of the circle");
        assert_eq!((hits_on(&t, bike), o.hp), (vec![], Some(85.0)), "{degrees}°: never hit");
    }
}

/// A Bike that fires on the move may drive into its own blast, and takes its share
/// (`factions/syndicate/units/ assault_bike.md > Placeholder stats`: the mortar's MinRange;
/// `systems/combat.md > AoEDamage`: the blast hits every object in its domain, its firer too). Player 1's Bike, at rest
/// and facing east, attacks the ground 1.5 grid units straight ahead (96 su from its centre and a thousandth: in its
/// arc, not inside its MinRange); as its round's Firing begins, its round committed, it is ordered on east, past the
/// spot. It drives off a tick later, 0.9375 su a tick faster each tick; its round leaves after the Firing's 4 ticks, 96
/// su off the spot, and lands 5 ticks later (20 su a tick, 4.8 rounded up), as the Bike, 9 ticks and 42.1875 su on
/// (0.46875 × 9 × 10), is 53.8 su short of the spot: its front 17.8 su from the circle's centre, about 779 su² of its
/// trapezoid inside the 48 su circle, it takes its share of the 80 for the part inside less its FullArmor of 0, times
/// its front's 0.75 (`systems/combat.md > DirectionalArmor`: the circle's centre ahead of it), about 6.46.
#[test]
fn a_bike_that_drives_into_its_own_blast_takes_its_share() {
    let bike = id(1);
    let mut t = field(30, 24);
    let from = Vec2::new(640.0, 760.0);
    let at = from + Vec2::new(96.0 + 1e-3, 0.0);
    t.spawn_unit_at(1, BIKE, P1, from);
    t.at(2, P1, order(&[bike], OrderKind::AttackGround(at)));
    run_checked(&mut t, 1);
    step_until(&mut t, 80, "the Firing", |t| {
        matches!(phase(t, bike), Some(AttackPhase::FiringAt { .. }))
    });
    assert_eq!(object(&t, bike).pos, from, "it fires from where it stands");
    let east = Target::Point(from + Vec2::new(800.0, 0.0));
    t.order_at(t.sim().tick() + 1, P1, &[bike], OrderKind::Move(east), false);
    let launch = until_launched(&mut t, 10);
    assert_eq!((launch.shooter, launch.to), (bike, at));
    run_checked(&mut t, launch.lands_at);
    assert_eq!(blasts(&t), [(launch.lands_at, at)]);
    let on = object(&t, bike).pos;
    assert!(
        on.distance(from + Vec2::new(42.1875, 0.0)) < 1e-3,
        "42.1875 su on, short of the spot: at {on}"
    );
    let whole = BIKE_AREA;
    let part = bike_inside(&t, bike, at);
    assert!((part - 779.28).abs() < 0.05, "partly inside: {part} of {whole}");
    let share = expected(part, whole, 0.0, 0.75);
    let [(tick, taken)] = hits_on(&t, bike)[..] else {
        panic!("one hit: {:?}", hits_on(&t, bike));
    };
    assert_eq!(tick, launch.lands_at);
    assert!((taken - share).abs() < 1e-4, "{taken}, not {share}");
    assert_eq!(object(&t, bike).hp, Some(85.0 - taken));
}

/// Order Attack Ground right next to the Bike
/// (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`). Player 1's Bike, standing and facing
/// east, attacks the ground 80 su north of its edge: 96 su from its centre (`systems/combat.md > Range Measurement`),
/// exactly its mortar's MinRange of 1.5 grid units, so not inside it and no back-off. It plans its way to a firing
/// position, loops round and fires at the spot from beyond MinRange, then round after round.
#[test]
fn attacking_the_ground_at_its_min_range_beside_it_it_loops_round_and_fires_from_beyond_it() {
    let bike = id(1);
    // Its half width 16 su.
    let (mut t, at) = ground_game(90.0, 16.0 + 80.0);
    assert!((object(&t, bike).pos.distance(at) - 96.0).abs() < 1e-3);
    let first = until_launched(&mut t, 150);
    assert_eq!(first.to, at);
    let off = object(&t, bike).pos.distance(at);
    assert!(off >= 96.0, "it fires from {off} su off, beyond MinRange");
    run_checked(&mut t, first.tick + 2 * 64 + 40);
    assert_eq!(launches(&t).len(), 3, "round after round");
}

/// Order Attack Ground inside its MinRange
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`, which `> AttackingLocation`
/// applies to a location): player 1's Bike, standing and facing east, attacks the ground 48 su north of its edge, 64 su
/// from its centre, inside its mortar's MinRange of 1.5 grid units. It backs off, firing nothing meanwhile, and fires
/// from MinRange + 1 grid unit off (160 su, beyond MinRange), round after round, its own blast never hitting it.
#[test]
fn attacking_the_ground_inside_its_min_range_it_backs_off_and_fires_clear_of_its_own_blast() {
    let bike = id(1);
    let (mut t, at) = ground_game(90.0, 16.0 + 48.0);
    assert!((object(&t, bike).pos.distance(at) - 64.0).abs() < 1e-3);
    let backing_off = |t: &TestSim| {
        let orders = object(t, bike).orders.as_ref();
        let state = orders
            .and_then(|orders| orders.current.as_ref())
            .map(|active| &active.state);
        matches!(state, Some(Behaviour::AttackGround(s)) if s.backing_off.is_some())
    };
    step_until(&mut t, 20, "the back-off", backing_off);
    step_until(&mut t, 400, "the back-off's end", |t| !backing_off(t));
    assert!(launches(&t).is_empty(), "nothing fired in the back-off");
    let first = until_launched(&mut t, 400);
    assert_eq!(first.to, at);
    let off = object(&t, bike).pos.distance(at);
    // The back-off ends at MinRange + 1 grid unit (160 su); it drives on at up to 12 su a tick through its stop (12² ÷
    // 2 × 1.875 = 38.4 su) and its Aim (4 ticks, up to 48 su).
    assert!(
        (160.0..=246.4).contains(&off),
        "it fires from {off} su off, from MinRange + 1 grid unit on"
    );
    run_checked(&mut t, first.tick + 2 * 64 + 40);
    assert_eq!(launches(&t).len(), 3, "round after round");
    assert_eq!(object(&t, bike).hp, Some(85.0), "its own blast never hits it");
}

/// Auto-targeting skips enemies inside MinRange, as for every weapon (`systems/combat.md > ValidTarget`;
/// `factions/syndicate/units/assault_bike.md > Placeholder stats`: the mortar's MinRange of 1.5 grid units). Player 1's
/// idle Bike, auto-targeting on, faces east; player 2's Shadebringer, unarmed, stands straight ahead of it, in its arc
/// and its range. 48 su off (from its centre to the Shadebringer's edge, `systems/combat.md > Range Measurement`),
/// inside its MinRange, the Bike never takes it for a target and stands where it is; 128 su off, beyond it, the Bike
/// fires at it.
#[test]
fn an_idle_bike_never_takes_an_enemy_inside_its_min_range_for_a_target() {
    for (gap, fires) in [(48.0, false), (128.0, true)] {
        let mut t = ScenarioBuilder::new(&flat(30, 24))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Syndicate)
            .start();
        let (bike, from) = (id(1), Vec2::new(640.0, 1100.0));
        // The Shadebringer's half length, along its facing east.
        let half = ObjectKind::Shadebringer.def().half_extents().expect("its Silhouette").x;
        let at = from + Vec2::new(gap + half, 0.0);
        t.spawn_unit_at(1, BIKE, P1, from)
            .spawn_unit_at(1, ObjectKind::Shadebringer, P2, at);
        run_checked(&mut t, 1);
        assert!((shape(&t, bike).range_to(&shape(&t, id(2))) - gap).abs() < 1e-3);
        run_checked(&mut t, 400);
        assert_eq!(!launches(&t).is_empty(), fires, "{gap} su off");
        if !fires {
            let o = object(&t, bike);
            let target = o.attack.as_ref().and_then(|attack| attack.target);
            assert_eq!(
                (o.pos, target),
                (from, None),
                "{gap} su off: it stands, without a target"
            );
        }
    }
}

/// The Bike doesn't crush (`systems/units.md > UnitCollision > Crushing` (TrackedVehicle, ...); a WheeledVehicle
/// can't). Player 1's Bike, sent east through a line of five of player 2's Peacekeepers (GDO Light Infantry, crushable
/// by a crusher) standing across its way, crushes none: it gets past them, and all five stand, untouched, at the end.
#[test]
fn it_crushes_nothing() {
    let mut t = ScenarioBuilder::new(&flat(30, 12))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .start();
    t.without_auto_targeting();
    let (bike, line) = (id(1), [id(2), id(3), id(4), id(5), id(6)]);
    t.spawn_unit_at(1, BIKE, P1, Vec2::new(200.0, 384.0));
    for n in 0..5 {
        t.spawn_unit_at(
            1,
            ObjectKind::Peacekeeper,
            P2,
            Vec2::new(640.0 + 48.0 * n as f32, 384.0),
        );
    }
    let goal = Vec2::new(1600.0, 384.0);
    t.at(2, P1, order(&[bike], OrderKind::Move(Target::Point(goal))));
    run_checked(&mut t, 1);
    step_until(&mut t, 800, "the Bike gets there", |t| {
        object(t, bike).pos.distance(goal) < 64.0
    });
    let crushed = (t.events().iter()).any(|(_, e)| matches!(e, SimEvent::Crushed { .. }));
    assert!(!crushed, "nobody crushed");
    for unit in line {
        assert_eq!(
            object(&t, unit).hp,
            ObjectKind::Peacekeeper.def().max_hp,
            "{unit:?} untouched"
        );
    }
    assert!(!(ObjectKind::AssaultBike.def().unit.as_ref().unwrap().base_def().crushes));
}
