//! What a unit whose turn is done leaves with (`factions/syndicate/structures/null_chamber.md > Insight (the Null
//! Chamber exit buff)`, `factions/syndicate/structures/null_chamber.md > Placeholder stats`; `network::services`): +2
//! grid units SightRange in its eye, and with Premonition a 20% damage-taken reduction before armour, with Urgency
//! ×1.2 MaxSpeed, while the buff lasts, its abrupt end 20 s after
//! the unit came out, its restart, by Side A or a Tier 3 Tunnel's air exit door, and none without a chamber of its
//! owner's; its eye's alone, its scans keeping the type's SightRange; and the DetectionRadius of 4 grid units it
//! gives for the whole buff.

use sc_sim::TICKS_PER_SECOND;
use sc_sim::combat::pre_armor_multiplier;
use sc_sim::defs::Tech;
use sc_sim::network::services;
use sc_sim::orders::Behaviour;
use sc_sim::vision::TILE_SIGHT_POINT;
use sc_sim::{VisibilityState, Vision};

use super::*;

const PK: ObjectKind = ObjectKind::Peacekeeper;
const PHANTOM: ObjectKind = ObjectKind::Phantom;
const SHADEBRINGER: ObjectKind = ObjectKind::Shadebringer;

/// The Guard's SightRange, grid units (`factions/syndicate/units/guard.md`). Its buffed eye sees 9.
const GUARD_SIGHT: f32 = 7.0;
/// The buff's +2 grid units SightRange.
const BONUS: f32 = 2.0;
/// The Phantom's SightRange (`factions/syndicate/units/phantom.md`).
const PHANTOM_SIGHT: f32 = 8.0;
/// A Peacekeeper's hit (`factions/gdo/units/peacekeeper.md`: Damage 8), less a Guard's PointArmor 1; 8 × 0.8 − 1 on a
/// buffed Guard (damage taken = Attack Damage × (1 − reduction) − armor).
const PLAIN_HIT: f32 = 7.0;
const BUFFED_HIT: f32 = 5.4;

/// Asserts that unit `id`'s eye sees as far as `radius` grid units and no farther: in a vision of its own
/// (`Vision::update` on a copy, with no other object; flat ground, so no ElevationModifier), each tile whose sight
/// point ([`TILE_SIGHT_POINT`]) lies within `radius` of it is Visible, and each other not, but for those on the edge
/// (within a hundredth of a grid unit of it), which may go either way.
fn sees_as_far_as(t: &TestSim, id: ObjectId, radius: f32) {
    let sim = t.sim();
    let o = object(t, id);
    let mut vision = Vision::new(sim.map(), [P1]);
    vision.update(sim.map(), [o], sim.tick(), &sim.tech_effects());
    let at = o.map_pos(sim.map());
    let mut seen = 0;
    for y in 0..sim.map().height() as i32 {
        for x in 0..sim.map().width() as i32 {
            let tile = TilePos::new(x, y);
            let point = Vec2::new(x as f32, y as f32) * SU_PER_GU + TILE_SIGHT_POINT;
            let far = point.distance(at) / SU_PER_GU;
            if (far - radius).abs() < 0.01 {
                continue;
            }
            let visible = vision.state(P1, tile) == VisibilityState::Visible;
            assert_eq!(
                visible,
                far < radius,
                "tick {}: {tile:?}, {far} GU from {id:?}",
                sim.tick()
            );
            seen += usize::from(visible);
        }
    }
    assert!(seen > 0, "{id:?} sees something");
}

/// [`buffed_guard_with`] Premonition, which unlocks the buff's damage reduction.
fn buffed_guard() -> (TestSim, ObjectId, Tick) {
    buffed_guard_with(&[Tech::Premonition])
}

/// [`with_chamber`] started, player 1 granted `techs` in tick 2, with a Guard sent in, done with its turn and ejected
/// in the first tick it may leave: the game, at the end of that tick, the Guard and the tick.
fn buffed_guard_with(techs: &[Tech]) -> (TestSim, ObjectId, Tick) {
    let mut t = started(with_chamber(), 1);
    for &tech in techs {
        t.grant_at(2, P1, tech);
    }
    let guard = guards_in(&mut t, 1)[0];
    let out = entered(&t, guard) + TURN;
    t.at(out, P1, eject(T1, GUARD));
    run_checked(&mut t, out);
    assert_eq!(left(&t, guard), out, "out in the first tick it may leave");
    (t, guard, out)
}

/// Player 2's Peacekeeper, spawned in the next tick at `at`, on Hold: its id.
fn peacekeeper(t: &mut TestSim, at: Vec2) -> ObjectId {
    let pk = id(next_id(t));
    let now = t.sim().tick();
    t.debug_at(now + 1, spawn(PK, P2, SpawnAt::Point(at)));
    t.at(now + 2, P2, order(&[pk], OrderKind::Hold));
    run_checked(t, now + 2);
    pk
}

/// The hits on `target` from the tick after `since` on: their damage.
fn hits_since(t: &TestSim, target: ObjectId, since: Tick) -> Vec<f32> {
    (hits_on(t, target).into_iter())
        .filter(|&(tick, ..)| tick > since)
        .map(|(.., damage)| damage)
        .collect()
}

/// A Guard that spent 2 s in the network with a chamber leaves buffed: a hit of 8 deals 8 × 0.8 − armour. Out in the
/// first tick it may leave, it holds the buff for 20 s; its eye sees 9 grid units (the Guard's SightRange is 7) from
/// that tick, where a Guard that never went in sees 7; and a Peacekeeper's hit of 8 takes 5.4 HP of it, 7 of the other.
#[test]
fn a_guard_2_s_inside_with_a_chamber_leaves_seeing_farther_and_taking_less_before_armour() {
    let (mut t, guard, out) = buffed_guard();
    assert_eq!(buff_until(&t, guard), Some(out + DURATION));
    assert_eq!(object(&t, guard).def().sight_range, GUARD_SIGHT);
    sees_as_far_as(&t, guard, GUARD_SIGHT + BONUS);
    let plain = id(next_id(&t));
    t.spawn_unit_at(out + 1, GUARD, P1, Vec2::new(1200.0, 500.0));
    run_checked(&mut t, out + 1);
    let pk = peacekeeper(&mut t, Vec2::new(1060.0, 400.0));
    sees_as_far_as(&t, plain, GUARD_SIGHT);
    let map = t.sim().map();
    assert_eq!(pre_armor_multiplier(map, object(&t, guard), t.sim().research()), 0.8);
    assert_eq!(pre_armor_multiplier(map, object(&t, plain), t.sim().research()), 1.0);
    let now = t.sim().tick();
    t.at(now + 1, P2, order(&[pk], OrderKind::Attack(guard)));
    step_until(&mut t, 80, "the Peacekeeper hits the buffed Guard", |t| {
        !hits_on(t, guard).is_empty()
    });
    assert_eq!(hits_on(&t, guard)[0].1, pk);
    assert_eq!(hits_since(&t, guard, 0), [BUFFED_HIT], "8 × 0.8 − 1");
    let now = t.sim().tick();
    t.at(now + 1, P2, order(&[pk], OrderKind::Attack(plain)));
    step_until(&mut t, 80, "the Peacekeeper hits the other", |t| {
        !hits_on(t, plain).is_empty()
    });
    assert_eq!(hits_since(&t, plain, 0), [PLAIN_HIT], "8 − 1");
    assert!(t.sim().tick() < out + DURATION, "all while the buff lasts");
}

/// A buffed unit on Attack Move reveals 2 GU more of the map but engages at the same distance as an unbuffed one
/// (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)`: vision only, target scans
/// keep the unbuffed SightRange). With auto-targeting on, the buffed Guard and one that never went in AttackMove east
/// in the same tick, each from the same spot of a lane of its own, 1152 su apart (so that the same tiles lie round
/// each): past a Shadebringer of player 2's (no weapon, so that nothing fires first) 8 grid units to the side, which
/// the buffed one's owner sees and the other's not, and which neither turns on, beyond the scan's 6; then on to another
/// straight ahead, which both engage at the same gap (within their start jitter's ticks), where the scan first reaches
/// it: its centre 6 grid units from the Shadebringer's edge. Scans reach the target by its edge
/// (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`), so a lone Guard engages at the same
/// distance buffed and unbuffed: the same with a Shadebringer of player 1's beyond each target, spotting it for both,
/// and without. The one ahead lies where the unbuffed eye sees it before the scan reaches it: the sight point of the
/// nearest tile it covers, (32, 3), lies 10 su short of its west edge, 26 su off the lane.
#[test]
fn a_buffed_guard_on_attack_move_sees_farther_but_engages_where_an_unbuffed_one_does() {
    let spotted = engagement(true);
    assert_eq!(engagement(false), spotted, "spotted or lone");
}

/// The race of [`a_buffed_guard_on_attack_move_sees_farther_but_engages_where_an_unbuffed_one_does`], with the
/// spotters or without: the tick both Guards engage in, counted from the buffed one's coming out, and their gap then.
fn engagement(spotted: bool) -> (Tick, f32) {
    let (mut t, buffed, out) = buffed_guard();
    const LANES: [f32; 2] = [250.0, 1402.0];
    const START: f32 = 1298.0;
    let plain = id(next_id(&t));
    t.spawn_unit_at(out + 1, GUARD, P1, Vec2::new(START, LANES[1]));
    // The side Shadebringers, away from the other lane; the ones ahead, and their spotters.
    let first = next_id(&t) + 1;
    let at = |n: u32| id(first + n);
    let (beside, ahead, spotters) = ([at(0), at(1)], [at(2), at(3)], [at(4), at(5)]);
    let sides = [LANES[0] + 8.0 * SU_PER_GU, LANES[1] - 8.0 * SU_PER_GU];
    let spawns = [(P2, 1600.0, sides), (P2, 2118.0, LANES), (P1, 2250.0, LANES)];
    for (owner, x, ys) in spawns.into_iter().take(2 + usize::from(spotted)) {
        for y in ys {
            t.debug_at(out + 1, spawn(SHADEBRINGER, owner, SpawnAt::Point(Vec2::new(x, y))));
        }
    }
    run_checked(&mut t, out + 40);
    assert!(
        object(&t, buffed).orders.as_ref().is_some_and(|o| o.current.is_none()),
        "out 1 GU, and idle"
    );
    t.debug_at(
        out + 41,
        DebugCommand::SetPosition {
            id: buffed,
            pos: Vec2::new(START, LANES[0]),
        },
    );
    t.debug_at(out + 41, DebugCommand::SetAutoTargeting { on: true });
    let east = |y: f32| OrderKind::AttackMove(Vec2::new(2600.0, y));
    t.at(out + 42, P1, order(&[buffed], east(LANES[0])));
    t.at(out + 42, P1, order(&[plain], east(LANES[1])));
    run_checked(&mut t, out + 42);
    sees_as_far_as(&t, buffed, GUARD_SIGHT + BONUS);
    let guards = [buffed, plain];
    let engaged = |t: &TestSim, guard: ObjectId| match object(t, guard).orders.as_ref().and_then(|o| o.current.as_ref())
    {
        Some(active) => match &active.state {
            Behaviour::AttackMove(leg) => leg.engaged.map(|pursuit| pursuit.target),
            _ => None,
        },
        None => None,
    };
    let mut seen_beside = [false; 2];
    let mut took: [Option<(Tick, f32)>; 2] = [None; 2];
    while took.iter().any(Option::is_none) {
        assert!(t.sim().tick() < out + DURATION, "both engage while the buff lasts");
        step_checked(&mut t);
        for (k, guard) in guards.into_iter().enumerate() {
            assert!(buff_until(&t, guard).is_some() == (k == 0), "only the first is buffed");
            seen_beside[k] |= t.sim().is_visible(P1, object(&t, beside[k]));
            match engaged(&t, guard) {
                None => {}
                Some(target) if target == ahead[k] && took[k].is_none() => {
                    let o = object(&t, guard);
                    let shape = sc_sim::Shape::on_map(o, t.sim().map());
                    let gap = shape.gap(&sc_sim::Shape::on_map(object(&t, ahead[k]), t.sim().map()));
                    took[k] = Some((t.sim().tick(), gap));
                }
                Some(target) => assert_eq!(target, ahead[k], "tick {}: {guard:?}", t.sim().tick()),
            }
        }
    }
    assert_eq!(seen_beside, [true, false], "the buffed one's owner sees 2 GU farther");
    let [Some((tick, gap)), Some(other)] = took else {
        unreachable!();
    };
    // Each waits 0, 1 or 2 frames before it sets off (`systems/units.md > StrideMovement > Rules`, start jitter), so
    // their ticks may differ by up to 2, and the gap, which is what the scan reaches, may not.
    assert_eq!(other.1, gap, "engaged at the same gap");
    assert!(
        tick.abs_diff(other.0) <= 2,
        "within the start jitter: {tick} and {}",
        other.0
    );
    // The scan reads where the tick began: the Guard's centre then first lay within its acquisition reach, its unbuffed
    // SightRange less 1 grid unit (`sc_sim::testing::acquisition_reach`), of the Shadebringer ahead's west edge, on its
    // row, the gap between them that less the round Guard's radius; and the scan
    // reads every other tick, the Guard walking up to 7.2 su (a stride's longest step) in each.
    let face = sc_sim::testing::acquisition_reach(ObjectKind::Guard) - sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0;
    assert!(gap <= face && gap > face - 14.5, "at the scan's reach: {gap}");
    if spotted {
        assert!(t.sim().is_visible(P1, object(&t, spotters[0])));
    }
    (tick - out, gap)
}

/// The buff ends at once, 20 s after the unit leaves. Held until 20 s from the tick its unit came out in, it works in
/// the 639th tick after's hits, which come before the buffs' step, and is dropped in that step, before the tick's
/// vision (`crate::buffs`): at the end of the 638th the Guard's eye sees 9 grid units and its pre-armour multiplier is
/// 0.8, at the end of the 639th 7 and 1. A Peacekeeper firing on it across the end takes 5.4 HP a hit until then, and 7
/// after.
#[test]
fn the_buff_ends_at_once_20_s_after_the_unit_came_out() {
    let (mut t, guard, out) = buffed_guard();
    let pk = peacekeeper(&mut t, Vec2::new(1060.0, 400.0));
    let fire = out + DURATION - 60;
    t.at(fire, P2, order(&[pk], OrderKind::Attack(guard)));
    let last = out + DURATION - 1;
    run_checked(&mut t, last - 1);
    assert_eq!(buff_until(&t, guard), Some(out + DURATION));
    sees_as_far_as(&t, guard, GUARD_SIGHT + BONUS);
    assert_eq!(
        pre_armor_multiplier(t.sim().map(), object(&t, guard), t.sim().research()),
        0.8
    );
    step_checked(&mut t);
    assert_eq!(t.sim().tick(), last);
    assert_eq!(object(&t, guard).buffs, []);
    sees_as_far_as(&t, guard, GUARD_SIGHT);
    assert_eq!(
        pre_armor_multiplier(t.sim().map(), object(&t, guard), t.sim().research()),
        1.0
    );
    run_checked(&mut t, out + DURATION + 60);
    let hits = hits_on(&t, guard);
    let (during, after): (Vec<_>, Vec<_>) = hits.iter().partition(|&&(tick, ..)| tick <= last);
    assert!(during.len() >= 2 && after.len() >= 2, "{hits:?}");
    assert!(during.iter().all(|&&(.., damage)| damage == BUFFED_HIT), "{hits:?}");
    assert!(after.iter().all(|&&(.., damage)| damage == PLAIN_HIT), "{hits:?}");
}

/// Refresh (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)`): the buffed Guard
/// goes back in, keeping its buff inside, takes its turn again from the tick it goes in and comes out with the buff
/// restarted, 20 s from then: one buff, not two. Then in again with no chamber left: no new turn, and it comes out with
/// the buff it had, which ends at its own end.
#[test]
fn leaving_again_restarts_the_buff_and_leaving_without_a_new_turn_keeps_the_old_one() {
    let (mut t, guard, out) = buffed_guard();
    t.at(out + 40, P1, order(&[guard], OrderKind::Enter(T1)));
    step_until(&mut t, 100, "back in", |t| t.sim().held_unit(guard).is_some());
    let came_in = entered(&t, guard);
    assert_eq!(turn(&t, guard), Some(1), "a new turn");
    assert_eq!(buff_until(&t, guard), Some(out + DURATION), "kept inside");
    let again = came_in + TURN;
    t.at(again, P1, eject(T1, GUARD));
    run_checked(&mut t, again);
    assert_eq!(left(&t, guard), again);
    assert_eq!(object(&t, guard).buffs.len(), 1);
    assert_eq!(buff_until(&t, guard), Some(again + DURATION), "restarted");
    // In again with the chamber gone, and out with no new turn.
    t.debug_at(again + 1, DebugCommand::Remove { id: id(2) });
    t.at(again + 10, P1, order(&[guard], OrderKind::Enter(T1)));
    step_until(&mut t, 100, "in once more", |t| t.sim().held_unit(guard).is_some());
    let last_in = entered(&t, guard);
    t.at(last_in + TURN, P1, eject(T1, GUARD));
    run_checked(&mut t, last_in + TURN);
    assert_eq!(left(&t, guard), last_in + TURN);
    assert_eq!(buff_until(&t, guard), Some(again + DURATION), "the old one");
    run_checked(&mut t, again + DURATION - 2);
    assert_eq!(buff_until(&t, guard), Some(again + DURATION));
    step_checked(&mut t);
    assert_eq!(buff_until(&t, guard), None, "at its own end");
}

/// A Guard 3 s inside without a Null Chamber of its owner's takes no turn and leaves unbuffed, seeing 7 grid units, a
/// hit taking it as ever; player 2's chamber (the Syndicate too, with its own Tunnel) serves player 2's network only.
#[test]
fn without_a_chamber_of_its_owner_s_a_guard_leaves_unbuffed() {
    let scenario = ScenarioBuilder::new(&flat(64, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(TUNNEL, Some(P1), tile(12, 10))
        .spawn(TUNNEL, Some(P2), tile(44, 10))
        .spawn(CHAMBER, Some(P2), tile(42, 8));
    let mut t = started(scenario, 1);
    let guard = guards_in(&mut t, 1)[0];
    let out = entered(&t, guard) + 3 * TICKS_PER_SECOND;
    t.at(out, P1, eject(T1, GUARD));
    while t.sim().tick() < out - 1 {
        step_checked(&mut t);
        assert_eq!(turn(&t, guard), None, "tick {}: no turn", t.sim().tick());
    }
    step_checked(&mut t);
    assert_eq!(left(&t, guard), out);
    assert_eq!(buff_until(&t, guard), None);
    sees_as_far_as(&t, guard, GUARD_SIGHT);
    assert_eq!(
        pre_armor_multiplier(t.sim().map(), object(&t, guard), t.sim().research()),
        1.0
    );
}

/// A Phantom, manned, comes in by a Tier 3 Tunnel's air entry door, takes its turn as a Guard does, and leaves buffed
/// by the air exit door. Over the door, rising, with its buff for 20 s from the tick it comes out, its eye seeing 8 + 2
/// grid units.
#[test]
fn a_phantom_out_of_the_air_exit_door_leaves_buffed() {
    let mut t = started(with_chamber(), 3);
    let phantom = id(next_id(&t));
    t.spawn_unit_at(2, PHANTOM, P1, Vec2::new(896.0, 300.0));
    t.at(3, P1, order(&[phantom], OrderKind::Enter(T1)));
    step_until(&mut t, 200, "the Phantom descends into the air entry door", |t| {
        t.sim().held_unit(phantom).is_some()
    });
    let came_in = entered(&t, phantom);
    assert_eq!(turn(&t, phantom), Some(1));
    let out = came_in + TURN;
    t.at(out, P1, eject(T1, PHANTOM));
    run_checked(&mut t, out);
    assert_eq!(left(&t, phantom), out);
    let o = object(&t, phantom);
    assert_eq!(o.pos, paths(&t, T1).air_exit, "over the air exit door");
    assert!(o.mover.as_ref().is_some_and(|mover| mover.rise.is_some()), "rising");
    assert_eq!(buff_until(&t, phantom), Some(out + DURATION));
    assert_eq!(o.def().sight_range, PHANTOM_SIGHT);
    sees_as_far_as(&t, phantom, PHANTOM_SIGHT + BONUS);
}

/// Detection (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)`, `> Placeholder
/// stats`): the buffed Guard detects within 4 grid units for the whole buff. Player 2's mines, spawned the tick after
/// it comes out 2.5 grid units north of it and 6 north (inside its buffed sight, beyond the DetectionRadius): the near
/// one is revealed to player 1 in each tick the Guard holds the buff and hidden again in the tick the buff ends; the
/// far one never is.
#[test]
fn a_buffed_guard_reveals_mines_within_4_gu_for_the_whole_buff() {
    let (mut t, guard, out) = buffed_guard();
    let at = object(&t, guard).pos;
    let (near, far) = (id(next_id(&t)), id(next_id(&t) + 1));
    let mine = |back: f32| {
        spawn(
            ObjectKind::Mine,
            P2,
            SpawnAt::Point(at - Vec2::new(0.0, back * SU_PER_GU)),
        )
    };
    t.debug_at(out + 1, mine(2.5));
    t.debug_at(out + 1, mine(6.0));
    run_checked(&mut t, out + 1);
    let revealed = |t: &TestSim, mine: ObjectId| !t.sim().hidden_from(object(t, mine), P1);
    while t.sim().tick() < out + DURATION + 10 {
        let tick = t.sim().tick();
        let holds = buff_until(&t, guard).is_some();
        assert_eq!(holds, tick < out + DURATION - 1, "tick {tick}: the buff");
        assert_eq!(revealed(&t, near), holds, "tick {tick}: the near mine");
        assert!(!revealed(&t, far), "tick {tick}: the far mine");
        step_checked(&mut t);
    }
}

/// Without Premonition (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)`): a
/// Guard out of the network with a chamber of its owner's detects within 4 grid units and sees 2 farther, but a
/// Peacekeeper's hit of 8 takes the full 7 HP of it; once Premonition completes, in the buff, its next hit takes 5.4
/// (`core/tech_and_research.md > Research > Shared Rules`: the running buff gains the reduction at once).
#[test]
fn without_premonition_insight_detects_and_sees_farther_and_gains_the_reduction_when_it_completes() {
    let (mut t, guard, out) = buffed_guard_with(&[]);
    assert_eq!(buff_until(&t, guard), Some(out + DURATION));
    sees_as_far_as(&t, guard, GUARD_SIGHT + BONUS);
    assert_eq!(services::detection_radius(object(&t, guard)), 4.0);
    let research = t.sim().research();
    assert_eq!(pre_armor_multiplier(t.sim().map(), object(&t, guard), research), 1.0);
    let pk = peacekeeper(&mut t, Vec2::new(1060.0, 400.0));
    let now = t.sim().tick();
    t.at(now + 1, P2, order(&[pk], OrderKind::Attack(guard)));
    step_until(&mut t, 80, "the Peacekeeper hits the Guard", |t| {
        !hits_on(t, guard).is_empty()
    });
    assert_eq!(hits_since(&t, guard, 0), [PLAIN_HIT], "8 − 1");
    let granted = t.sim().tick() + 1;
    t.grant_at(granted, P1, Tech::Premonition);
    run_checked(&mut t, granted);
    let research = t.sim().research();
    assert_eq!(pre_armor_multiplier(t.sim().map(), object(&t, guard), research), 0.8);
    step_until(&mut t, 80, "its next hit", |t| hits_since(t, guard, granted).len() == 1);
    assert_eq!(hits_since(&t, guard, granted), [BUFFED_HIT], "8 × 0.8 − 1");
    assert!(t.sim().tick() < out + DURATION, "all while the buff lasts");
}

/// With Urgency (`factions/syndicate/structures/null_chamber.md > Research`): a buffed Guard's MaxSpeed is ×1.2 a
/// Guard's that never went in, from the tick it comes out to the buff's end, and the same as the other's after it.
#[test]
fn with_urgency_a_buffed_guard_moves_a_fifth_faster_for_the_buff() {
    let (mut t, guard, out) = buffed_guard_with(&[Tech::Urgency]);
    let plain = id(next_id(&t));
    t.spawn_unit_at(out + 1, GUARD, P1, Vec2::new(1200.0, 500.0));
    run_checked(&mut t, out + 1);
    let speeds = |t: &TestSim| {
        let research = t.sim().research();
        (
            object(t, guard).max_speed(research),
            object(t, plain).max_speed(research),
        )
    };
    while t.sim().tick() < out + DURATION + 10 {
        let tick = t.sim().tick();
        let (buffed, other) = speeds(&t);
        let factor = if buff_until(&t, guard).is_some() { 1.2 } else { 1.0 };
        assert!(
            (buffed - other * factor).abs() < 1e-4,
            "tick {tick}: {buffed} vs {other}"
        );
        step_checked(&mut t);
    }
    assert_eq!(buff_until(&t, guard), None);
}

/// `systems/units.md > StrideMovement > Rules`: Urgency plays the Guard's stride a fifth faster with the same steps.
/// Its cycle of 16 ticks takes 16 / 1.2, so its phase advances 0.075 a tick, and a cycle still covers 72 su (its 144
/// su/s is 4.5 su a tick over 16 ticks). A stride ends in the tick that covers its last distance, its phase back at 0,
/// and the time left over in that tick is the next stride's first tick's extra (`systems/units.md > StrideMovement >
/// Rules`): 40 ticks of walking east are three cycles, 216 su, from any point of its cycle.
#[test]
fn with_urgency_a_buffed_guard_plays_its_stride_a_fifth_faster() {
    let (mut t, guard, out) = buffed_guard_with(&[Tech::Urgency]);
    let spot = Vec2::new(1200.0, 700.0);
    t.debug_at(out + 1, DebugCommand::SetPosition { id: guard, pos: spot });
    let east = OrderKind::Move(sc_sim::Target::Point(Vec2::new(1800.0, 700.0)));
    t.at(out + 2, P1, order(&[guard], east));
    // Two ticks turn it east at most (its TurnRate, 90° a tick): from then on it walks straight.
    run_checked(&mut t, out + 4);
    let start = object(&t, guard).pos;
    let stride = |t: &TestSim| object(t, guard).mover.as_ref().expect("a unit").stride;
    let mut phase = stride(&t);
    let mut carry = 0.0;
    for _ in 0..40 {
        step_checked(&mut t);
        let now = stride(&t);
        let tick = t.sim().tick();
        let advanced = ((now - phase).rem_euclid(1.0) - (0.075 + carry)).abs() < 1e-4;
        let ended = now == 0.0 && phase + 0.075 >= 1.0;
        assert!(advanced || ended, "tick {tick}: {phase} to {now}");
        carry = if ended { phase + 0.075 - 1.0 } else { 0.0 };
        phase = now;
    }
    let walked = object(&t, guard).pos.distance(start);
    assert!((walked - 216.0).abs() < 1e-2, "three cycles of 72 su: {walked}");
    assert!(buff_until(&t, guard).is_some(), "buffed throughout");
}
