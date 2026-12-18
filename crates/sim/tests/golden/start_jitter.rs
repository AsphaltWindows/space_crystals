//! The infantry's start jitter (`systems/units.md > StrideMovement > Rules`, Start jitter), with the option on
//! (`SimConfig::start_jitter`): twelve Peacekeepers sent across a small map as one group set off over three ticks, and
//! re-ordered as one group while walking, each walks on along its old path for its wait before it takes the new one.

use std::f32::consts::TAU;

use sc_sim::jitter::draw;

use super::*;

/// The scenario's seed, which the waits are drawn from while the option is on (`Sim::jitter_seed`).
const SEED: u64 = 7;
/// The tick of the group's order across the map.
const GO: Tick = 4;
/// The tick of the group's new order, every unit on its way.
const REDIRECT: Tick = 44;
/// The units: ids 1–12.
const UNITS: u32 = 12;

/// The order across the map: a point due east of the group's middle, so each unit walks east along its own row (a
/// click outside the group's box moves each unit by the vector from the group's centre to the click).
fn across() -> OrderKind {
    OrderKind::Move(Target::Point(point(20, 7)))
}

/// The new order, given on the way: a point to the north-east, some 30 degrees off the old heading.
fn redirect() -> OrderKind {
    OrderKind::Move(Target::Point(point(14, 2)))
}

/// Twelve Peacekeepers (player 1, ids 1–12) in a block of four columns and three rows, 64 su apart, on a 24 × 14
/// map, the option on and the seed [`SEED`]: ordered as one group in tick [`GO`] to a point due east, and in tick
/// [`REDIRECT`], all of them walking, to a point to the north-east, where they end.
pub(crate) fn start_jitter() -> Game {
    let mut builder = ScenarioBuilder::new(&open(24, 14)).seed(SEED);
    for y in 6..=8 {
        for x in 2..=5 {
            builder = builder.spawn(PK, Some(P1), at(x, y));
        }
    }
    let mut scenario = builder.build();
    scenario.setup.config.start_jitter = true;
    Game {
        scenario,
        commands: vec![
            (GO, order(P1, 1..=UNITS, across())),
            (REDIRECT, order(P1, 1..=UNITS, redirect())),
        ],
        script: None,
        end: secs(20.0),
        during: scene,
        expect: |sim| {
            for unit in units_of(sim, P1) {
                let idle = unit.orders.as_ref().is_none_or(|orders| orders.current.is_none());
                let near = unit.pos.distance(point(14, 2)) < 2.0 * SU_PER_GU;
                assert!(
                    idle && near,
                    "#{} stands at its place round the new point: {}",
                    unit.id.0,
                    unit.pos
                );
            }
        },
    }
}

/// The angle between the facings `a` and `b`, radians.
fn turned(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

/// Whether the unit's step to this tick changed its place: its position, or its facing.
fn stepped(o: &sc_sim::Object) -> bool {
    o.pos != o.prev_pos || o.facing != o.prev_facing
}

/// The unit's current order.
fn current(o: &sc_sim::Object) -> Option<OrderKind> {
    let orders = o.orders.as_ref()?;
    orders.current.as_ref().map(|active| active.order.kind)
}

/// The checks after each step, each unit's ticks from its draws (`sc_sim::jitter::draw`: the seed, its id and the
/// tick it sets off in). Ordered in tick [`GO`], each unit stands until the tick its wait gives and sets off in it, the
/// order its current one from tick [`GO`] on; the waits are 0, 1 and 2 ticks among the twelve, so they set off over
/// three ticks. Re-ordered in tick [`REDIRECT`], each walks on for its wait as it was, not stopping and not turning,
/// the new order its current one at once, and turns onto its new path in the tick its wait gives.
fn scene(tick: Tick, sim: &Sim) {
    if tick == 1 {
        for at in [GO, REDIRECT] {
            let waits: Vec<Tick> = (1..=UNITS).map(|id| draw(SEED, at, ObjectId(id))).collect();
            for wait in 0..=2 {
                assert!(
                    waits.contains(&wait),
                    "no unit waits {wait} ticks from tick {at}: {waits:?}"
                );
            }
        }
    }
    for o in units_of(sim, P1) {
        let id = o.id.0;
        let wait = draw(SEED, GO, o.id);
        if tick < GO + wait {
            assert!(
                !stepped(o),
                "#{id} stands in tick {tick}, its wait of {wait} from tick {GO}"
            );
        } else if tick == GO + wait {
            assert!(stepped(o), "#{id} sets off in tick {tick}, after its wait of {wait}");
        }
        if (GO..=GO + wait).contains(&tick) {
            assert_eq!(
                current(o),
                Some(across()),
                "#{id}'s order is its own at once, tick {tick}"
            );
        }
        let wait = draw(SEED, REDIRECT, o.id);
        if (REDIRECT..REDIRECT + wait).contains(&tick) {
            assert_ne!(o.pos, o.prev_pos, "#{id} walks on in tick {tick}, its wait of {wait}");
            let turn = turned(o.facing, o.prev_facing);
            assert!(
                turn < 1e-3,
                "#{id} walks on along its old path in tick {tick}: it turned {turn}"
            );
        } else if tick == REDIRECT + wait {
            let turn = turned(o.facing, o.prev_facing);
            assert!(
                turn > 1e-2,
                "#{id} turns onto its new path in tick {tick}, after its wait of {wait}: {turn}"
            );
        }
        if (REDIRECT..=REDIRECT + wait).contains(&tick) {
            assert_eq!(
                current(o),
                Some(redirect()),
                "#{id}'s new order is its own at once, tick {tick}"
            );
        }
    }
}
