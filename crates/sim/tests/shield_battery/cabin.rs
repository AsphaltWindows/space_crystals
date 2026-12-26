//! The cabin, the Battery's cast source (`factions/colonists/units/shield_battery.md > Energy`;
//! `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`; `sc_sim::cast_source`): a full turn at 180°
//! a second, which turns to face the target before Overcharge or the Stasis Shield goes off, once its line crosses the
//! target's shape, the energy paid then. The Battery keeps its orders and drives on meanwhile; out of range, the cast
//! is its order, which drives into range, waits for the cabin, casts and leaves it standing, and so is a cast whose
//! target leaves the range while the cabin turns. At rest the cabin turns back to the hull's front. The Regeneration
//! Field needs no facing, and the casters without a turning source still aim at once.

use sc_sim::math::{degrees_to_radians, facing_vector, vector_angle, wrap_angle};
use sc_sim::{AreaAbility, OrderKind, SimEvent, Target, Tick};

use super::*;
use ObjectKind::{PrayerMobile, Seeker, Transporter};

/// Player 1's Rifle Legionnaire beside the Battery ([`with_mate`]).
const MATE: ObjectId = ObjectId(2);
/// Where the Battery stands: mid-map, with room both ways.
const HOME: Vec2 = Vec2::new(1200.0, 448.0);

/// `d` grid units east of [`HOME`] (west for a negative `d`).
fn off_home(d: f32) -> Vec2 {
    HOME + Vec2::new(d * GU, 0.0)
}

/// Player 1's Shield Battery (1) at [`HOME`], facing east, and its Rifle Legionnaire (2, [`MATE`]) `d` grid units east
/// of it on the same line (behind it for a negative `d`), and with `far` another (3) 12 grid units east; player 2 the
/// Cults; auto-targeting off.
fn with_mate(d: f32, far: bool) -> TestSim {
    let mut b = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), SpawnAt::Point(HOME))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(off_home(d)));
    if far {
        b = b.spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(off_home(12.0)));
    }
    let mut t = b.start();
    t.without_auto_targeting();
    t.step().step();
    t
}

/// Where the cabin points, radians (`sc_sim::combat::turret_facing`).
fn cabin(t: &TestSim) -> f32 {
    sc_sim::combat::turret_facing(t.sim().object(BATTERY).unwrap()).expect("a cabin")
}

/// How far the cabin points off the line from the Battery's centre to `id`'s, degrees.
fn cabin_off(t: &TestSim, id: ObjectId) -> f32 {
    let (from, to) = (pos(t, BATTERY), pos(t, id));
    wrap_angle(vector_angle(to - from) - cabin(t)).abs().to_degrees()
}

fn pos(t: &TestSim, id: ObjectId) -> Vec2 {
    t.sim().object(id).unwrap().pos
}

/// The order `id` carries out now.
fn current(t: &TestSim, id: ObjectId) -> Option<OrderKind> {
    let orders = t.sim().object(id)?.orders.as_ref()?;
    orders.current.as_ref().map(|active| active.order.kind)
}

/// The ticks of `caster`'s targeted unit casts so far (`SimEvent::CastOn`).
fn casts(t: &TestSim, caster: ObjectId) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|(tick, e)| matches!(*e, SimEvent::CastOn { caster: by, .. } if by == caster).then_some(*tick))
        .collect()
}

/// Steps until the Battery's first cast, at most `ticks` from now: its tick.
fn until_cast(t: &mut TestSim, ticks: Tick) -> Tick {
    let end = t.sim().tick() + ticks;
    while casts(t, BATTERY).is_empty() {
        assert!(t.sim().tick() < end, "no cast by tick {end}");
        t.step();
    }
    casts(t, BATTERY)[0]
}

/// (a) Overcharge on the Legionnaire right behind a Battery driving east: the cabin turns half a turn, so the cast
/// goes off about a second after the press, as its line reaches the Legionnaire; all that time the Battery drives on
/// east, its hull facing east and its Move kept.
#[test]
fn an_overcharge_behind_goes_off_as_the_cabin_comes_round_and_the_battery_drives_on() {
    let mut t = with_mate(-2.0, false);
    let east = OrderKind::Move(Target::Point(off_home(18.0)));
    t.order_at(3, P1, &[BATTERY], east, false);
    t.run_until(3 + TICKS_PER_SECOND);
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    let mut x = pos(&t, BATTERY).x;
    while casts(&t, BATTERY).is_empty() {
        assert!(t.sim().tick() < press + 2 * TICKS_PER_SECOND, "no cast");
        t.step();
        let o = t.sim().object(BATTERY).unwrap();
        assert!(o.pos.x > x + 2.0, "it drives on: {x} to {}", o.pos.x);
        assert!(o.facing.abs() < 0.02, "its hull faces east: {}", o.facing);
        x = o.pos.x;
    }
    let turned = casts(&t, BATTERY)[0] - press;
    assert!((28..=32).contains(&turned), "about a second: {turned} ticks");
    assert!(
        cabin_off(&t, MATE) < 3.0,
        "the cabin faces it: {}°",
        cabin_off(&t, MATE)
    );
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(current(&t, BATTERY), Some(east), "its Move kept");
    t.run(4);
    assert!(pos(&t, BATTERY).x > x + 10.0, "and it drives on");
}

/// (b) Overcharge on the Legionnaire straight ahead: the cabin faces it already, so it goes off in the press's tick.
#[test]
fn an_overcharge_straight_ahead_goes_off_at_once() {
    let mut t = with_mate(3.0, false);
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    t.run_until(press);
    assert_eq!(casts(&t, BATTERY), [press]);
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(cabin(&t), t.sim().object(BATTERY).unwrap().facing, "no turn");
}

/// (c) The energy is paid when the cast goes off, not at the press: Overcharge on the Legionnaire behind a standing
/// Battery leaves its energy whole while the cabin turns, and takes the 50 as it goes off.
#[test]
fn the_energy_is_paid_as_the_cast_goes_off_not_at_the_press() {
    let mut t = with_mate(-3.0, false);
    let press = t.sim().tick() + 1;
    let before = energy_of(&t, BATTERY);
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    while casts(&t, BATTERY).is_empty() {
        assert!(energy_of(&t, BATTERY) >= before, "unpaid: {}", energy_of(&t, BATTERY));
        assert!(t.sim().tick() < press + 2 * TICKS_PER_SECOND, "no cast");
        t.step();
    }
    assert!(t.sim().tick() > press + 20, "it waited for the cabin");
    let regained = 0.75 * (t.sim().tick() + 1 - press) as f32 / TICKS_PER_SECOND as f32;
    let paid = before + regained - energy_of(&t, BATTERY);
    assert!((paid - 50.0).abs() < 0.1, "50 paid at the cast: {paid}");
}

/// (d) A Stasis Shield on player 2's Seeker beside the Battery, 150 su north of its centre and 88 su across, facing
/// east: the cabin turns a quarter turn toward it, and the Seeker is held as soon as the cabin's line crosses its
/// body, about 20° short of the line to its centre, before the line reaches the centre.
#[test]
fn a_stasis_shield_beside_goes_off_once_the_line_crosses_the_shape_before_its_centre() {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), SpawnAt::Point(HOME))
        .spawn(Seeker, Some(P2), SpawnAt::Point(HOME - Vec2::new(0.0, 150.0)))
        .start();
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    t.without_auto_targeting();
    // 100 energy: from 50 at three quarters a second.
    t.run_until(2200);
    let seeker = id(2);
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Stasis, seeker));
    let at = until_cast(&mut t, TICKS_PER_SECOND);
    assert!(stasis::holds(t.sim().object(seeker).unwrap()));
    assert!(at > press + 10, "after most of a quarter turn: {} ticks", at - press);
    // Its near side 120 su off, 44 su either way of the line to its centre: atan(44 / 120) is 20.1°.
    let off = cabin_off(&t, seeker);
    assert!(
        off > 5.0 && off < 20.2,
        "its line crosses the body short of the centre: {off}° off"
    );
}

/// (e) Overcharge on the Legionnaire 8 grid units behind, out of range (6): the cast is its order; the Battery drives
/// into range and casts once its cabin faces the Legionnaire, then stands, no orders left.
#[test]
fn an_overcharge_out_of_range_drives_into_range_casts_facing_it_then_stands() {
    let mut t = with_mate(-8.0, false);
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    t.run_until(press);
    let order = OrderKind::CastOn {
        spell: OnUnitEffect::Overcharge,
        target: MATE,
    };
    assert_eq!(current(&t, BATTERY), Some(order), "an order");
    until_cast(&mut t, 10 * TICKS_PER_SECOND);
    let apart = pos(&t, BATTERY).distance(pos(&t, MATE));
    assert!(apart < 6.0 * GU + 16.0, "in range: {apart}");
    assert!(
        cabin_off(&t, MATE) < 3.0,
        "the cabin faces it: {}°",
        cabin_off(&t, MATE)
    );
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(current(&t, BATTERY), None, "no orders left");
    t.run(TICKS_PER_SECOND);
    let settled = pos(&t, BATTERY);
    t.run(TICKS_PER_SECOND);
    assert!(pos(&t, BATTERY).distance(settled) < 0.5, "it stands");
}

/// A new cast replaces a cast order (`systems/mechanics/energy_and_effects.md > Targeted unit cast`): driving east to
/// cast on the Legionnaire 12 grid units off, the Battery is given an Overcharge on the one 2 grid units behind it,
/// in range. It stops, its order standing until the cabin has turned round, casts about a second after the press, and
/// stands: the far cast is gone.
#[test]
fn a_cast_in_range_replacing_a_cast_order_stands_until_the_cabin_faces_its_target() {
    let mut t = with_mate(-2.0, true);
    let far = id(3);
    t.at(3, P1, cast(OnUnitEffect::Overcharge, far));
    t.run_until(3 + TICKS_PER_SECOND / 2);
    assert!(pos(&t, BATTERY).x > HOME.x, "on its way east");
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    let at = until_cast(&mut t, 2 * TICKS_PER_SECOND);
    assert!(
        (28..=32).contains(&(at - press)),
        "about a second: {} ticks",
        at - press
    );
    assert_eq!((max_shields(&t, MATE), current(&t, BATTERY)), (45.0, None));
    t.run(3 * TICKS_PER_SECOND);
    assert_eq!(
        (max_shields(&t, far), casts(&t, BATTERY).len()),
        (15.0, 1),
        "the far cast is gone"
    );
}

/// (f) The Regeneration Field whichever way the cabin faces: with Shields shot off the Legionnaire 3 grid units east
/// of the Battery, an Overcharge on the Legionnaire behind turns the cabin round to the west, as far as its line
/// crosses that Legionnaire, and the Shields come back at 6 a second, the base rate's 4 and the field's 2, while the
/// cabin swings back from there, still facing away from the front.
#[test]
fn the_field_works_whichever_way_the_cabin_faces() {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), SpawnAt::Point(HOME))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(off_home(-2.0)))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(off_home(3.0)))
        .start();
    let east = id(3);
    t.step().step();
    t.spawn_unit_at(3, RifleLegionnaire, P2, off_home(5.0) + Vec2::new(0.0, GU));
    let mut guard = 0;
    while shields(&t, east) > 2.0 {
        t.step();
        guard += 1;
        assert!(guard < 800, "the enemy never hit it");
    }
    let enemy = (t.sim().objects()).find(|o| o.owner == Some(P2)).expect("the enemy").id;
    let tick = t.sim().tick();
    t.debug_at(tick + 1, DebugCommand::Remove { id: enemy });
    t.at(tick + 2, P1, cast(OnUnitEffect::Overcharge, MATE));
    until_cast(&mut t, 2 * TICKS_PER_SECOND);
    let hull = t.sim().object(BATTERY).unwrap().facing;
    let west = cabin(&t);
    assert!(
        wrap_angle(west - std::f32::consts::PI).abs() < 0.2,
        "the cabin faces west: {west}"
    );
    // Over eight ticks, 6 a second is 1.5.
    let low = shields(&t, east);
    t.run(8);
    let on = shields(&t, east) - low;
    assert!((on - 1.5).abs() < 0.01, "{on}");
    let off = wrap_angle(cabin(&t) - hull).abs().to_degrees();
    assert!(off > 120.0, "the cabin still faces away from the front: {off}°");
}

/// (h) At rest the cabin turns back to face the hull's front (`systems/mechanics/energy_and_effects.md > Cast source
/// (like a turret)`): after an Overcharge on the Legionnaire behind a standing Battery, the cabin, facing west, swings
/// back east at 180° a second, about a second for its half turn, and then stays straight ahead, the hull standing.
#[test]
fn after_a_cast_behind_the_cabin_swings_back_to_the_front_at_180_degrees_a_second() {
    let mut t = with_mate(-3.0, false);
    let press = t.sim().tick() + 1;
    t.at(press, P1, cast(OnUnitEffect::Overcharge, MATE));
    let at = until_cast(&mut t, 2 * TICKS_PER_SECOND);
    let (hull, home) = (t.sim().object(BATTERY).unwrap().facing, pos(&t, BATTERY));
    let off = |t: &TestSim| wrap_angle(cabin(t) - hull).abs().to_degrees();
    let behind = off(&t);
    assert!(behind > 160.0, "the cabin faces west: {behind}° off the front");
    let mut last = behind;
    while off(&t) > 0.0 {
        assert!(t.sim().tick() < at + 2 * TICKS_PER_SECOND, "never back: {}°", off(&t));
        t.step();
        let turned = last - off(&t);
        assert!(turned > 0.0 && turned < 5.626, "at most 180° a second: {turned}°");
        last = off(&t);
    }
    let back = t.sim().tick() - at;
    assert!((28..=32).contains(&back), "about a second: {back} ticks");
    assert_eq!(cabin(&t), hull, "straight ahead");
    t.run(TICKS_PER_SECOND);
    assert_eq!(cabin(&t), hull, "it stays");
    assert!(pos(&t, BATTERY).distance(home) < 0.01, "the hull stands");
}

/// The cast that waits for the cabin, and the orders `id` has queued behind its current one.
fn pending_and_queued(t: &TestSim, id: ObjectId) -> (bool, usize) {
    let o = t.sim().object(id).unwrap();
    let pending = o.cast_source.is_some_and(|source| source.pending.is_some());
    (pending, o.orders.as_ref().map_or(0, |orders| orders.queue.len()))
}

/// Steps until the Battery's current order is the Overcharge on [`MATE`], at most `ticks` from now, checking each tick
/// that it hasn't cast (`Sim::step_cast_sources` gives the order, phase 5a starts it a tick later).
fn until_cast_order(t: &mut TestSim, ticks: Tick) {
    let order = OrderKind::CastOn {
        spell: OnUnitEffect::Overcharge,
        target: MATE,
    };
    let end = t.sim().tick() + ticks;
    while current(t, BATTERY) != Some(order) {
        assert!(t.sim().tick() < end, "no cast order by tick {end}");
        assert!(casts(t, BATTERY).is_empty(), "no cast yet");
        t.step();
    }
}

/// (i) The target leaves the range while the cabin turns (`systems/mechanics/energy_and_effects.md > Cast source (like
/// a turret)`): driving east, away from the Legionnaire behind it at the edge of the range (6), the Battery is given
/// an Overcharge on it at once, its cabin facing away. The Legionnaire drops out of range before the cabin faces it:
/// the cast becomes the Battery's order, its Move dropped. It drives back into range, casts once the cabin faces the
/// Legionnaire, and stands, no orders left.
#[test]
fn a_target_left_behind_while_the_cabin_turns_makes_the_cast_an_order_that_drops_the_move() {
    let mut t = with_mate(-6.2, false);
    let east = OrderKind::Move(Target::Point(off_home(12.0)));
    t.order_at(3, P1, &[BATTERY], east, false);
    t.at(4, P1, cast(OnUnitEffect::Overcharge, MATE));
    t.run_until(4);
    assert_eq!(
        (current(&t, BATTERY), pending_and_queued(&t, BATTERY)),
        (Some(east), (true, 0)),
        "made at once"
    );
    until_cast_order(&mut t, TICKS_PER_SECOND);
    let (far, apart) = (pos(&t, BATTERY).x, pos(&t, BATTERY).distance(pos(&t, MATE)));
    assert!(apart > 6.0 * GU + 20.5, "out of range: {apart}");
    assert!(
        cabin_off(&t, MATE) > 10.0,
        "the cabin not round yet: {}°",
        cabin_off(&t, MATE)
    );
    assert_eq!(pending_and_queued(&t, BATTERY), (false, 0), "the Move dropped");
    until_cast(&mut t, 5 * TICKS_PER_SECOND);
    let apart = pos(&t, BATTERY).distance(pos(&t, MATE));
    assert!(apart < 6.0 * GU + 20.5, "back in range: {apart}");
    assert!(
        pos(&t, BATTERY).x < far,
        "it drove back west: {far} to {}",
        pos(&t, BATTERY).x
    );
    assert!(
        cabin_off(&t, MATE) < 3.0,
        "the cabin faces it: {}°",
        cabin_off(&t, MATE)
    );
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(
        (current(&t, BATTERY), pending_and_queued(&t, BATTERY)),
        (None, (false, 0)),
        "no orders left"
    );
    t.run(TICKS_PER_SECOND);
    let settled = pos(&t, BATTERY);
    t.run(TICKS_PER_SECOND);
    assert!(pos(&t, BATTERY).distance(settled) < 0.5, "it stands");
}

/// (j) The same with the target moving: the Legionnaire at the edge of the range behind a standing Battery walks west
/// as the Overcharge on it is given. It is out of range before the cabin faces it, so the cast becomes the Battery's
/// order: the Battery drives after it, casts once in range and facing it, and stands.
#[test]
fn a_target_walking_out_of_range_while_the_cabin_turns_makes_the_cast_an_order() {
    let mut t = with_mate(-6.2, false);
    let home = pos(&t, BATTERY);
    t.at(3, P1, cast(OnUnitEffect::Overcharge, MATE));
    t.order_at(3, P1, &[MATE], OrderKind::Move(Target::Point(off_home(-9.0))), false);
    t.run_until(3);
    assert_eq!(
        (current(&t, BATTERY), pending_and_queued(&t, BATTERY)),
        (None, (true, 0)),
        "made at once"
    );
    until_cast_order(&mut t, TICKS_PER_SECOND);
    assert!(pos(&t, BATTERY).distance(home) < 1.0, "it stood till then");
    let apart = pos(&t, BATTERY).distance(pos(&t, MATE));
    assert!(apart > 6.0 * GU + 20.5, "out of range: {apart}");
    assert!(
        cabin_off(&t, MATE) > 10.0,
        "the cabin not round yet: {}°",
        cabin_off(&t, MATE)
    );
    until_cast(&mut t, 5 * TICKS_PER_SECOND);
    let apart = pos(&t, BATTERY).distance(pos(&t, MATE));
    assert!(apart < 6.0 * GU + 20.5, "in range: {apart}");
    assert!(
        pos(&t, BATTERY).x < home.x - GU,
        "it drove after it: {}",
        pos(&t, BATTERY).x
    );
    assert!(
        cabin_off(&t, MATE) < 3.0,
        "the cabin faces it: {}°",
        cabin_off(&t, MATE)
    );
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(current(&t, BATTERY), None, "no orders left");
    t.run(TICKS_PER_SECOND);
    let settled = pos(&t, BATTERY);
    t.run(TICKS_PER_SECOND);
    assert!(pos(&t, BATTERY).distance(settled) < 0.5, "it stands");
}

/// (k) A target that stays in range: driving east from the Legionnaire 4.5 grid units behind it, the Battery is given
/// an Overcharge on it at once. The Legionnaire is still in range when the cabin faces it, about a second later, so
/// the cast goes off on the move and the Battery drives on, its Move kept.
#[test]
fn a_target_that_stays_in_range_is_cast_on_on_the_move_and_the_move_kept() {
    let mut t = with_mate(-4.5, false);
    let east = OrderKind::Move(Target::Point(off_home(12.0)));
    t.order_at(3, P1, &[BATTERY], east, false);
    t.at(4, P1, cast(OnUnitEffect::Overcharge, MATE));
    t.run_until(4);
    while casts(&t, BATTERY).is_empty() {
        assert!(t.sim().tick() < 4 + 2 * TICKS_PER_SECOND, "no cast");
        assert_eq!(current(&t, BATTERY), Some(east), "its Move kept");
        t.step();
    }
    let turned = casts(&t, BATTERY)[0] - 4;
    assert!((26..=32).contains(&turned), "about a second: {turned} ticks");
    assert!(
        pos(&t, BATTERY).x > HOME.x + GU / 2.0,
        "on the move: {}",
        pos(&t, BATTERY).x
    );
    assert_eq!(max_shields(&t, MATE), 45.0);
    assert_eq!(current(&t, BATTERY), Some(east), "its Move kept");
    let x = pos(&t, BATTERY).x;
    t.run(4);
    assert!(pos(&t, BATTERY).x > x + 10.0, "and it drives on");
}

/// (g) The casters without a turning cast source aim at once: player 1's Transporter casts Transport on its Rifle
/// Legionnaire right behind it, and player 2's Prayer-mobile, facing east, Suppress at a point 40° off its facing,
/// within its 90° CastArc: both go off in the press's tick.
#[test]
fn a_transporters_and_a_prayer_mobiles_casts_within_their_arc_go_off_at_once() {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(Transporter, Some(P1), SpawnAt::Point(HOME))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(off_home(-2.0)))
        .spawn(PrayerMobile, Some(P2), SpawnAt::Point(HOME + Vec2::new(0.0, 6.0 * GU)))
        .start();
    t.without_auto_targeting();
    let (transporter, rifle, pm) = (id(1), id(2), id(3));
    // The Prayer-mobile's 100 for Suppress: from 50 at three quarters a second.
    t.run_until(2200);
    let press = t.sim().tick() + 1;
    let transport = Command::Ability {
        units: vec![transporter],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Transport,
            target: rifle,
        },
    };
    t.at(press, P1, transport);
    let o = t.sim().object(pm).unwrap();
    let at = o.pos + 3.0 * GU * facing_vector(o.facing + degrees_to_radians(40.0));
    let suppress = Command::Cast {
        casters: vec![pm],
        ability: AreaAbility::Suppress,
        at,
    };
    t.at(press, P2, suppress);
    t.run_until(press);
    assert_eq!(casts(&t, transporter), [press], "Transport at once");
    let screeched = (t.events().iter()).any(|(tick, e)| {
        *tick == press
            && matches!(
                *e,
                SimEvent::Cast {
                    ability: AreaAbility::Suppress,
                    ..
                }
            )
    });
    assert!(screeched, "Suppress at once");
}
