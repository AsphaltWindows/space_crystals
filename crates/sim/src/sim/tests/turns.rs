//! (G) One turn budget per tick (`movement::Turns`): the movement step (5d) and the aim (5e) share a unit's
//! TurnRate, with the defs of M1, whose units turn 90° per tick.

use super::*;
use crate::math::{self, PI};
use crate::mover::MoveGoal;
const FACING_TOLERANCE: f32 = crate::tuning::combat::BUILTIN.facing_tolerance;

/// A Peacekeeper that walks off to the east-south-east turns 22.5° in phase 5d, and in 5e of the same tick begins to aim
/// at an enemy to its south-south-east, 45° further. The aim has only the 22.5° left of the tick's 45° (its TurnRate,
/// `systems/units.md > StrideMovement > Placeholder`): the unit ends the tick facing 45°, not its target. In the next
/// tick its attack holds its base, 5d doesn't turn it, and the aim turns it onto the target.
#[test]
fn moving_and_aiming_share_the_turn_rate_of_a_tick() {
    let mut scenario = scenarios::empty(16, 12);
    scenario.setup.config = SimConfig::DEBUG;
    let mut sim = Sim::new(&scenario);
    let start = Vec2::new(500.0, 300.0);
    let walker = insert_unit(&mut sim, start);
    let enemy = insert_unit(
        &mut sim,
        start + Vec2::from_angle(0.375 * PI) * (100.0 * 2.0_f32.sqrt()),
    );
    for id in [walker, enemy] {
        let o = obj(&mut sim, id.0);
        (o.facing, o.prev_facing, o.orders) = (0.0, 0.0, None);
    }
    obj(&mut sim, enemy.0).owner = Some(PlayerId(2));
    let end = start + Vec2::from_angle(0.125 * PI) * (200.0 * 2.0_f32.sqrt());
    mover(&mut sim, walker.0).go_to(MoveGoal::Point(end), None, 0);
    mover(&mut sim, walker.0).follow(vec![start, end], end, 0);
    attack(&mut sim, walker.0).engage(Some(enemy));
    sim.vision
        .update(&sim.map, sim.objects.values(), sim.tick, &sim.tech_effects());

    sim.step(&TickInputs::default());
    let moved = sim.nav.turns().angle(walker);
    assert!(
        (moved - 0.125 * PI).abs() < 1e-6,
        "5d turned it east-south-east: {moved}"
    );
    let o = &sim.objects[&walker];
    assert_ne!(o.pos, start, "and it walked");
    assert_eq!(
        o.attack.as_ref().unwrap().phase,
        Some(AttackPhase::Aiming { target: enemy })
    );
    // The aim turned it by the rest of the budget, the same way: 45° in all.
    assert_eq!(o.facing, math::wrap_angle(moved + ((PI / 4.0) - moved)));
    assert!(
        (o.facing - (PI / 4.0)).abs() < 1e-6,
        "it faces south-east: {}",
        o.facing
    );
    let bearing = |sim: &Sim| {
        let (o, e) = (&sim.objects[&walker], &sim.objects[&enemy]);
        math::wrap_angle(math::vector_angle(e.pos - o.pos))
    };
    let off = math::wrap_angle(bearing(&sim) - o.facing).abs();
    assert!(off > FACING_TOLERANCE, "not yet at its target: {off} rad off");

    sim.step(&TickInputs::default());
    assert_eq!(sim.nav.turns().angle(walker), 0.0, "held by its attack");
    assert_eq!(sim.objects[&walker].facing, bearing(&sim));
}

/// A unit that turns by its speed (FixedTurnRadiusMovement: `movement::turn_rate` is 0) spends no TurnRate as
/// it turns in 5d, so the aim in 5e isn't left a budget overdrawn by the turn, which would turn it in place by as much.
#[test]
fn a_wheeled_unit_s_turn_is_no_part_of_the_budget() {
    let mut scenario = scenarios::empty(16, 12);
    scenario.setup.config = SimConfig::DEBUG;
    let mut sim = Sim::new(&scenario);
    let start = Vec2::new(300.0, 300.0);
    let seeker = insert_unit(&mut sim, start);
    let o = obj(&mut sim, seeker.0);
    (o.kind, o.mode_toggle, o.orders, o.facing, o.prev_facing) = (ObjectKind::Seeker, None, None, 0.0, 0.0);
    sim.cover_kind(ObjectKind::Seeker);
    let end = start + Vec2::new(300.0, 300.0);
    mover(&mut sim, seeker.0).go_to(MoveGoal::Point(end), None, 0);
    mover(&mut sim, seeker.0).follow(vec![start, end], end, 0);
    for _ in 0..4 {
        let was = sim.objects[&seeker].facing;
        sim.step(&TickInputs::default());
        assert_ne!(sim.objects[&seeker].facing, was, "it turns as it drives");
        assert_eq!(sim.nav.turns().angle(seeker), 0.0);
    }
}
