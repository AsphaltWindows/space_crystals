//! The scene of `attack_behind_friends` (`main.rs`): a Deployment Center that units of the other side assault, and
//! what the attackers did. A file of no tests, which the `reach_inset` program includes too, for the scenes that
//! play with the acquisition reach's sight inset at 0. Its `ScenarioBuilder` is its parent's: in `reach_inset`, the
//! one that sets the inset in each game's first tick.

use super::ScenarioBuilder;
use sc_sim::testing::TestSim;
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, Tick, TilePos, Vec2};

pub(super) const P1: PlayerId = PlayerId(1);
pub(super) const P2: PlayerId = PlayerId(2);
pub(super) const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su a tick, Range 3, Sight 7
pub(super) const GUARD: ObjectKind = ObjectKind::Guard; // round, 4.5 su a tick, Range 4, Sight 7
pub(super) const DC: ObjectKind = ObjectKind::DeploymentCenter; // 4 × 4 tiles, 1000 HP: it outlasts the approach

/// The attackers are objects 3 and up: 1 is the target, 2 a far structure that keeps its owner in the game.
pub(super) const FIRST: u32 = 3;

pub(super) fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

pub(super) fn gu(x: f32, y: f32) -> Vec2 {
    Vec2::new(x * 64.0, y * 64.0)
}

/// The first tick in which each of the `n` attackers' attacks took effect, `None` for one that never fired.
pub(super) fn first_shots(t: &TestSim, n: u32) -> Vec<Option<Tick>> {
    (FIRST..FIRST + n)
        .map(|unit| {
            t.events()
                .iter()
                .find(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } if *attacker == id(unit)))
                .map(|&(tick, _)| tick)
        })
        .collect()
}

pub(super) fn move_failures(t: &TestSim) -> usize {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::MoveFailed { .. }))
        .count()
}

/// How the attackers stand when they are ordered.
#[derive(Copy, Clone, Debug)]
pub(super) enum Formation {
    /// One behind the other, the first nearest the target, `spacing` su from centre to centre.
    Column,
    /// Side by side, facing the target.
    Line,
}

/// 40 × 12 open tiles with player 1's Deployment Center on tiles (15, 3) to (18, 6), x 960 to 1216 and y 192 to
/// 448, and `n` units of `kind` of player 2 east of it: a column along the row `y` from 26 GU on, or a line 27 GU
/// east. An AttackMove sends them to the ground just east of the building. For an explicit Attack they start where
/// they see it (21.5 GU; the order is on what its owner sees), which is in range for the first of them.
///
/// Returns the game after `ticks`, or as the building fell.
pub(super) fn assault(
    kind: ObjectKind,
    n: u32,
    formation: Formation,
    spacing: f32,
    y: f32,
    attack: bool,
    ticks: Tick,
) -> TestSim {
    let row = ".".repeat(40);
    let map = vec![row; 12].join("\n");
    let mut builder = ScenarioBuilder::new(&map)
        .spawn(DC, Some(P1), SpawnAt::Tile(TilePos::new(15, 3)))
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(1, 9)));
    let x = if attack { 21.5 * 64.0 } else { 26.0 * 64.0 };
    for i in 0..n {
        let at = match formation {
            Formation::Column => Vec2::new(x + spacing * i as f32, y),
            Formation::Line => Vec2::new(x + 64.0, 40.0 + spacing * i as f32),
        };
        builder = builder.spawn(kind, Some(P2), SpawnAt::Point(at));
    }
    let mut t = builder.start();
    let units: Vec<ObjectId> = (FIRST..FIRST + n).map(id).collect();
    let goal = if attack {
        t.sim().object(id(1)).unwrap().pos
    } else {
        gu(19.6, 4.5)
    };
    let order = if attack {
        OrderKind::Attack(id(1))
    } else {
        OrderKind::AttackMove(goal)
    };
    // Facing their goal: how a standing walker turns round to one behind it is no part of this.
    for &unit in &units {
        let from = t.sim().object(unit).unwrap().pos;
        t.face(unit.0, sc_sim::math::vector_angle(goal - from));
    }
    t.order_at(2, P2, &units, order, false);
    while t.sim().tick() < ticks && t.sim().object(id(1)).is_some() {
        t.step();
    }
    t
}

/// Every attacker of [`assault`] fired within `bound` ticks, and no move failed.
pub(super) fn assert_all_fire(kind: ObjectKind, n: u32, formation: Formation, attack: bool, bound: Tick) {
    assert_eq!(not_all_fire(kind, n, formation, attack, bound), []);
}

/// The layouts of [`assault`] (how far apart the units walk, the least as wide as one, and their row) in which not
/// every attacker fired within `bound` ticks or before the building fell, each with the tick the game ended in. No move
/// fails in any layout in which they all fire.
pub(super) fn not_all_fire(
    kind: ObjectKind,
    n: u32,
    formation: Formation,
    attack: bool,
    bound: Tick,
) -> Vec<(f32, f32, Tick)> {
    let mut short = Vec::new();
    let spacings: &[f32] = if kind == PK {
        &[27.0, 36.0, 40.0, 64.0]
    } else {
        &[41.0, 45.0, 64.0]
    };
    for &spacing in spacings {
        for y in [288.0, 250.0, 200.0, 100.0] {
            let t = assault(kind, n, formation, spacing, y, attack, bound);
            let shots = first_shots(&t, n);
            if !shots.iter().all(Option::is_some) {
                println!(
                    "{n} {kind:?} in a {formation:?}, spacing {spacing}, y {y}, attack {attack}: first shots {shots:?} \
                     by tick {}",
                    t.sim().tick()
                );
                short.push((spacing, y, t.sim().tick()));
            }
            // No move fails where every unit fires; a unit that hasn't fired gave its chase up.
            let failures = move_failures(&t);
            assert!(
                failures == 0 || !shots.iter().all(Option::is_some),
                "{kind:?} {formation:?} {spacing} {y} {attack}: {failures} moves failed"
            );
        }
    }
    short
}
