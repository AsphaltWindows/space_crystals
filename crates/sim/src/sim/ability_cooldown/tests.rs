//! Ability cooldowns through the whole sim (`crate::ability_cooldown`), on Sabre Legionnaires that a test def gives no
//! energy pool and two free casts with cooldowns, Mark and Stasis ([`game`]).

use glam::Vec2;

use super::*;
use crate::ability_cooldown::{AbilityCooldown, AbilityCooldownsCapability};
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, SpellDef};
use crate::events::SimEvent;
use crate::hash::StateHasher;
use crate::ids::PlayerId;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Reject;
use crate::sim::capabilities::Capability;
use crate::testing::ScenarioBuilder;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's caster.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Rifle Legionnaire beside it.
const OWN: ObjectId = ObjectId(2);
/// Player 2's Rifle Legionnaire in its sight, which its casts on own units don't take.
const ENEMY: ObjectId = ObjectId(3);
/// Player 1's Rifle Legionnaire far off, out of Mark's range.
const FAR_OWN: ObjectId = ObjectId(4);
/// Player 1's second caster.
const OTHER_CASTER: ObjectId = ObjectId(5);

/// Mark's Cooldown, ticks.
const MARK_COOLDOWN: u32 = 40;
/// Stasis's Cooldown, ticks.
const STASIS_COOLDOWN: u32 = 100;
/// Stasis's duration, ticks.
const STASIS_TIME: u32 = 16;

const MARK: SpellKey = SpellKey::OnUnit(OnUnitEffect::Mark);
const STASIS: SpellKey = SpellKey::OnUnit(OnUnitEffect::Stasis);

fn free(effect: OnUnitEffect, range: Option<f32>, time: u32, cooldown: u32) -> SpellDef {
    SpellDef::OnUnit(OnUnitDef {
        effect,
        cost: CastCost::Free,
        range,
        targets: CastTargets::Own,
        time,
        amount: 0.0,
        cooldown,
        bases: &[],
        gate: None,
        leash: None,
        queueable: true,
    })
}

/// The game of the module docs, one tick in, so that each player has its vision.
fn game() -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = None;
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![
        free(OnUnitEffect::Mark, Some(3.0), 0, MARK_COOLDOWN),
        free(OnUnitEffect::Stasis, None, STASIS_TIME, STASIS_COOLDOWN),
    ]);
    let defs = vec![TestDef::set(caster)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(420.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(540.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(1400.0, 700.0))
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 820.0));
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn cast_by(caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![caster],
            ability: Ability::CastOn { spell, target },
        },
    }
}

fn mark(target: ObjectId) -> PlayerCommand {
    cast_by(CASTER, OnUnitEffect::Mark, target)
}

fn order(kind: OrderKind, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![CASTER],
            kind,
            queue,
        },
    }
}

/// One tick: its events.
fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

/// The casts among `events`: caster, target and spell.
fn casts(events: &[SimEvent]) -> Vec<(ObjectId, ObjectId, OnUnitEffect)> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::CastOn { caster, target, spell } => Some((caster, target, spell)),
            _ => None,
        })
        .collect()
}

fn refused(sim: &Sim, command: &PlayerCommand) -> Option<Reject> {
    sim.validate(command).err()
}

/// Cast in tick `t`, Mark is refused with `Reject::CoolingDown` in ticks `t + 1` to `t + n - 1`, its presses there
/// casting nothing, and is cast again in tick `t + n`; the query counts the ticks left down to its end.
#[test]
fn a_cast_waits_out_its_cooldown_to_the_tick() {
    let (_defs, mut sim) = game();
    assert_eq!(sim.ability_cooldown(CASTER, MARK), None, "ready");
    assert_eq!(
        casts(&step(&mut sim, vec![mark(OWN)])),
        [(CASTER, OWN, OnUnitEffect::Mark)]
    );
    let cast_tick = sim.tick();
    for k in 1..MARK_COOLDOWN {
        let left = MARK_COOLDOWN - k;
        assert_eq!(
            sim.ability_cooldown(CASTER, MARK),
            Some((left, MARK_COOLDOWN)),
            "tick t + {k}"
        );
        assert_eq!(refused(&sim, &mark(OWN)), Some(Reject::CoolingDown), "tick t + {k}");
        assert_eq!(casts(&step(&mut sim, vec![mark(OWN)])), [], "tick t + {k}");
    }
    assert_eq!(sim.ability_cooldown(CASTER, MARK), None);
    assert_eq!(refused(&sim, &mark(OWN)), None);
    assert_eq!(casts(&step(&mut sim, vec![mark(OWN)])).len(), 1, "tick t + n");
    assert_eq!(sim.tick(), cast_tick + MARK_COOLDOWN);
}

/// A cast the gate refuses starts nothing, and nor does a press whose caster has yet to close in: its cooldown starts
/// at the cast, when its order reaches it.
#[test]
fn a_refused_cast_or_one_not_yet_made_starts_nothing() {
    let (_defs, mut sim) = game();
    assert_eq!(refused(&sim, &mark(ENEMY)), Some(Reject::InvalidCastTarget));
    assert_eq!(casts(&step(&mut sim, vec![mark(ENEMY)])), []);
    assert_eq!(sim.ability_cooldown(CASTER, MARK), None, "refused");
    assert_eq!(
        casts(&step(&mut sim, vec![mark(FAR_OWN)])),
        [],
        "out of range: it closes in"
    );
    let mut cast = false;
    for _ in 0..600 {
        if casts(&step(&mut sim, Vec::new())).is_empty() {
            assert_eq!(sim.ability_cooldown(CASTER, MARK), None, "not cast yet");
        } else {
            cast = true;
            break;
        }
    }
    assert!(cast);
    assert_eq!(
        sim.ability_cooldown(CASTER, MARK),
        Some((MARK_COOLDOWN - 1, MARK_COOLDOWN))
    );
}

/// A queued cast dropped at its turn, its target gone, starts nothing; one whose cooldown is under way at its turn is
/// dropped too.
#[test]
fn a_dropped_queued_cast_starts_nothing() {
    let dropped = |events: &[SimEvent]| {
        (events.iter()).any(|e| {
            matches!(
                e,
                SimEvent::OrderDropped {
                    unit: CASTER,
                    order: OrderKind::CastOn { .. }
                }
            )
        })
    };
    let queue = |target| {
        vec![
            order(OrderKind::Move(Target::Point(Vec2::new(220.0, 700.0))), false),
            order(
                OrderKind::CastOn {
                    spell: OnUnitEffect::Mark,
                    target,
                },
                true,
            ),
        ]
    };
    for case in ["target gone", "cooling down"] {
        let (_defs, mut sim) = game();
        assert!(casts(&step(&mut sim, queue(OWN))).is_empty(), "{case}");
        match case {
            "target gone" => sim.remove_objects(&[OWN]),
            _ => assert_eq!(casts(&step(&mut sim, vec![mark(CASTER)])).len(), 1, "{case}"),
        }
        let before = sim.ability_cooldown(CASTER, MARK);
        let mut turn = false;
        for _ in 0..MARK_COOLDOWN - 2 {
            let events = step(&mut sim, Vec::new());
            assert!(casts(&events).is_empty(), "{case}");
            turn |= dropped(&events);
            if turn {
                break;
            }
        }
        assert!(turn, "{case}: dropped at its turn");
        let left = before.map(|(left, total)| (left - 1, total));
        let left = left.filter(|_| case == "cooling down");
        assert!(sim.ability_cooldown(CASTER, MARK) <= left, "{case}: nothing started");
    }
}

/// Each ability its own timer: a cast of Mark leaves Stasis ready, and a cast of Stasis then starts Stasis's alone.
#[test]
fn each_ability_has_its_own_timer() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![mark(OWN)]);
    assert_eq!(sim.ability_cooldown(CASTER, STASIS), None);
    let stasis = cast_by(CASTER, OnUnitEffect::Stasis, OWN);
    assert_eq!(refused(&sim, &stasis), None);
    assert_eq!(casts(&step(&mut sim, vec![stasis])).len(), 1);
    assert_eq!(
        sim.ability_cooldown(CASTER, MARK),
        Some((MARK_COOLDOWN - 2, MARK_COOLDOWN))
    );
    assert_eq!(
        sim.ability_cooldown(CASTER, STASIS),
        Some((STASIS_COOLDOWN - 1, STASIS_COOLDOWN))
    );
    assert_eq!(sim.ability_cooldown(OTHER_CASTER, MARK), None, "the other caster's own");
}

/// A unit that joins the game, as a trained unit does, has every cooldown ready, while another of its type waits.
#[test]
fn a_new_unit_has_every_cooldown_ready() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![mark(OWN)]);
    let new = sim.insert_object(
        ObjectKind::SabreLegionnaire,
        Some(P1),
        Vec2::new(300.0, 600.0),
        None,
        None,
    );
    assert!(sim.object(new).unwrap().ability_cooldowns.is_empty());
    assert_eq!(refused(&sim, &cast_by(new, OnUnitEffect::Mark, OWN)), None);
    assert_eq!(refused(&sim, &cast_by(new, OnUnitEffect::Stasis, OWN)), None);
    assert_eq!(refused(&sim, &mark(OWN)), Some(Reject::CoolingDown));
}

/// A caster in stasis from tick `t + a` to `t + a + s - 1` keeps its timers: Mark, cast in tick `t`, is ready in tick
/// `t + n + s` exactly.
#[test]
fn a_stasis_puts_readiness_off_by_its_duration() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![mark(OWN)]);
    let cast_tick = sim.tick();
    for _ in 0..9 {
        step(&mut sim, Vec::new());
    }
    let stasis = cast_by(OTHER_CASTER, OnUnitEffect::Stasis, CASTER);
    assert_eq!(casts(&step(&mut sim, vec![stasis])).len(), 1, "tick t + 10");
    let left = sim.ability_cooldown(CASTER, MARK);
    assert_eq!(
        left,
        Some((MARK_COOLDOWN - 10, MARK_COOLDOWN)),
        "the stasis's first tick skipped"
    );
    let ready = cast_tick + MARK_COOLDOWN + STASIS_TIME;
    while sim.tick() + 1 < ready {
        assert!(
            casts(&step(&mut sim, vec![mark(OWN)])).is_empty(),
            "tick {}",
            sim.tick()
        );
    }
    assert_eq!(refused(&sim, &mark(OWN)), None);
    assert_eq!(casts(&step(&mut sim, vec![mark(OWN)])).len(), 1);
    assert_eq!(sim.tick(), ready);
}

/// A free cast by a unit without an energy pool is cast, and spends nothing: it still has no pool.
#[test]
fn a_free_cast_needs_no_energy_pool() {
    let (_defs, mut sim) = game();
    assert_eq!(sim.object(CASTER).unwrap().energy, None);
    assert_eq!(refused(&sim, &mark(OWN)), None);
    assert_eq!(casts(&step(&mut sim, vec![mark(OWN)])).len(), 1);
    assert_eq!(sim.object(CASTER).unwrap().energy, None);
}

/// A caster with a timer under way saves and loads equal, its hash the same, and goes on alike; one without writes
/// nothing of them to its file or its hash, as before cooldowns existed.
#[test]
fn timers_survive_save_and_load_and_are_hashed_only_while_set() {
    let (_defs, mut sim) = game();
    let o = sim.object(CASTER).unwrap();
    let mut h = StateHasher::new();
    AbilityCooldownsCapability.hash(o, &mut h);
    assert_eq!(h.finish(), StateHasher::new().finish(), "nothing hashed");
    assert!(
        !serde_json::to_string(o).unwrap().contains("ability_cooldowns"),
        "nothing saved"
    );
    step(&mut sim, vec![mark(OWN), cast_by(CASTER, OnUnitEffect::Stasis, OWN)]);
    assert_eq!(
        sim.object(CASTER).unwrap().ability_cooldowns,
        [
            AbilityCooldown {
                spell: MARK,
                left: MARK_COOLDOWN - 1
            },
            AbilityCooldown {
                spell: STASIS,
                left: STASIS_COOLDOWN - 1
            },
        ]
    );
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.object(CASTER), sim.object(CASTER));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    for _ in 0..MARK_COOLDOWN {
        let (a, b) = (step(&mut sim, vec![mark(OWN)]), step(&mut loaded, vec![mark(OWN)]));
        assert_eq!(casts(&a), casts(&b));
    }
    assert_eq!(loaded.state_hash(), sim.state_hash());
}
