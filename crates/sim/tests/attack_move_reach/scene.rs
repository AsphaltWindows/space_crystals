//! The helpers of `attack_move_reach.rs`: a unit's AttackMove, what it engaged and rejected, and a walk watched tick
//! by tick. A file of no tests, which the `reach_inset` program includes too, for the scenes that play with the
//! acquisition reach's sight inset at 0.

use sc_sim::orders::state::{Judged, Leg};
use sc_sim::orders::{Behaviour, JUDGE_PATHS_PER_TICK};
use sc_sim::testing::TestSim;
pub(super) const REJUDGE_MOVE_SU: f32 = sc_sim::tuning::orders::BUILTIN.rejudge_move_su;
pub(super) const REJUDGE_SELF_SU: f32 = sc_sim::tuning::orders::BUILTIN.rejudge_self_su;
use sc_sim::{DebugCommand, ObjectId, ObjectKind, PlayerId, Shape, SimEvent, Tick, TilePos, Vec2};

pub(super) const P1: PlayerId = PlayerId(1);
pub(super) const P2: PlayerId = PlayerId(2);
pub(super) const PK: ObjectKind = ObjectKind::Peacekeeper; // 24 × 24 su, 4 su per tick, Range 3, Sight 7
pub(super) const DRONE: ObjectKind = ObjectKind::Drone; // 36 × 36 su, unarmed

pub(super) fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(super) fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

pub(super) fn centre(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

pub(super) fn pos(t: &TestSim, n: u32) -> Vec2 {
    t.sim().object(id(n)).expect("exists").pos
}

/// How far `b` is from `a` for `a`'s Range: from its centre to `b`'s shape.
pub(super) fn range_distance(t: &TestSim, a: u32, b: u32) -> f32 {
    let shape = |n| Shape::of(t.sim().object(id(n)).expect("exists"));
    shape(a).range_to(&shape(b))
}

pub(super) fn is_idle(t: &TestSim, n: u32) -> bool {
    t.sim().object(id(n)).unwrap().orders.as_ref().unwrap().is_idle()
}

/// The leg of unit `n`'s AttackMove, while it has one.
pub(super) fn leg(t: &TestSim, n: u32) -> Option<&Leg> {
    let orders = t.sim().object(id(n))?.orders.as_ref()?;
    match orders.current.as_ref().map(|active| &active.state) {
        Some(Behaviour::AttackMove(leg)) => Some(leg),
        _ => None,
    }
}

/// The target unit `n`'s AttackMove is engaged with, if any.
pub(super) fn engaged(t: &TestSim, n: u32) -> Option<ObjectId> {
    leg(t, n)?.engaged.map(|pursuit| pursuit.target)
}

/// The rejection unit `n`'s leg keeps of enemy `enemy`, if any.
pub(super) fn rejection(t: &TestSim, n: u32, enemy: u32) -> Option<Judged> {
    leg(t, n)?
        .rejected
        .iter()
        .copied()
        .find(|judged| judged.target == id(enemy))
}

pub(super) fn attack_ticks(t: &TestSim, attacker: u32) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker: a, .. } if *a == id(attacker)))
        .map(|&(tick, _)| tick)
        .collect()
}

pub(super) fn teleport(t: &mut TestSim, n: u32, to: Vec2) {
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::SetPosition { id: id(n), pos: to })
        .run_until(tick);
}

/// What a walk of unit 1 came to ([`walk`]).
#[derive(Debug, Default)]
pub(super) struct Walk {
    /// How often it took each enemy, by id: the times it went from not engaged with it to engaged.
    pub(super) taken: Vec<(ObjectId, u32)>,
    /// Paths planned to judge enemies, in all, and the most in one tick.
    pub(super) paths: u32,
    pub(super) most_paths: u32,
    /// Rejections judged again for the unit's own movement: replaced by one of the same enemy,
    /// standing where it stood, judged a grid unit or more from where the unit judged the one before.
    pub(super) again: u32,
    /// It never stepped back west.
    pub(super) never_back: bool,
}

impl Walk {
    pub(super) fn times_taken(&self, enemy: u32) -> u32 {
        (self.taken.iter().find(|&&(taken, _)| taken == id(enemy))).map_or(0, |&(_, times)| times)
    }
}

/// Steps until `done` (at most `limit` ticks from now), watching unit 1's AttackMove.
pub(super) fn walk(t: &mut TestSim, limit: Tick, done: impl Fn(&TestSim) -> bool) -> Walk {
    let mut seen = Walk {
        never_back: true,
        ..Walk::default()
    };
    let until = t.sim().tick() + limit;
    let mut was = engaged(t, 1);
    while !done(t) {
        assert!(
            t.sim().tick() < until,
            "not within {limit} ticks: {seen:?}\n{}",
            t.ascii(None)
        );
        let before = pos(t, 1).x;
        let rejected = leg(t, 1).map_or_else(Vec::new, |leg| leg.rejected.clone());
        t.step();
        let again = |now: &Judged| {
            (rejected.iter()).any(|was| {
                (was.target, was.at) == (now.target, now.at)
                    && (was.from.zip(now.from)).is_some_and(|(was, now)| was.distance(now) >= REJUDGE_SELF_SU)
            })
        };
        seen.again += leg(t, 1).map_or(0, |leg| leg.rejected.iter().filter(|now| again(now)).count() as u32);
        let counters = t.sim().reach_counters();
        assert!(
            counters.most_per_unit <= JUDGE_PATHS_PER_TICK,
            "tick {}: {counters:?}",
            t.sim().tick()
        );
        seen.paths += counters.paths;
        seen.most_paths = seen.most_paths.max(counters.paths);
        seen.never_back &= pos(t, 1).x >= before;
        let now = engaged(t, 1);
        if now != was
            && let Some(target) = now
        {
            match seen.taken.iter_mut().find(|(taken, _)| *taken == target) {
                Some((_, times)) => *times += 1,
                None => seen.taken.push((target, 1)),
            }
        }
        was = now;
    }
    seen
}
