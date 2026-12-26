//! The cabin, the Battery's cast source (`factions/colonists/units/shield_battery.md > Energy`;
//! `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`; `sc_sim::cast_source`): a full turn at 180°
//! a second, which turns to face the target before Overcharge or the Stasis Shield goes off, once its line crosses the
//! target's shape, the energy paid then. The Battery keeps its orders and drives on meanwhile; out of range, the cast
//! is its order, which drives into range, waits for the cabin, casts and leaves it standing. The Regeneration Field
//! needs no facing, and the casters without a turning source still aim at once.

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

/// (f) The Regeneration Field whichever way the cabin faces: an Overcharge on the Legionnaire behind turns the cabin
/// round to the west, as far as its line crosses that Legionnaire, where it stays, and the Shields shot off the
/// Legionnaire 3 grid units east of the Battery come back at 6 a second, the base rate's 4 and the field's 2.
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
    t.at(3, P1, cast(OnUnitEffect::Overcharge, MATE));
    until_cast(&mut t, 2 * TICKS_PER_SECOND);
    let west = cabin(&t);
    assert!(
        wrap_angle(west - std::f32::consts::PI).abs() < 0.2,
        "the cabin faces west: {west}"
    );
    let tick = t.sim().tick() + 1;
    t.spawn_unit_at(tick, RifleLegionnaire, P2, off_home(5.0) + Vec2::new(0.0, GU));
    let mut guard = 0;
    while shields(&t, east) > 2.0 {
        t.step();
        guard += 1;
        assert!(guard < 800, "the enemy never hit it");
    }
    let enemy = (t.sim().objects()).find(|o| o.owner == Some(P2)).expect("the enemy").id;
    let tick = t.sim().tick();
    t.debug_at(tick + 1, DebugCommand::Remove { id: enemy });
    t.run_until(tick + 2);
    assert_eq!(cabin(&t), west, "it stays");
    // Over eight ticks, 6 a second is 1.5.
    let low = shields(&t, east);
    t.run(8);
    let on = shields(&t, east) - low;
    assert!((on - 1.5).abs() < 0.01, "{on}");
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
