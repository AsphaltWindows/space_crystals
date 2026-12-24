//! Targeted unit casts through the whole sim (`sim/cast_on.rs`, `orders::cast_on`), on a Sabre Legionnaire a test def
//! gives an energy pool and a cast ([`game`]).

use glam::Vec2;

use super::*;
use crate::command::{Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, ObjectDef, PoolDef, PoolStart, Refill};
use crate::ids::PlayerId;
use crate::orders::Target;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::ScenarioBuilder;
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Sabre Legionnaire with the cast.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Rifle Legionnaire beside it, of BeaconCapacityCost 2.
const OWN: ObjectId = ObjectId(2);
/// Player 2's Rifle Legionnaire in its sight.
const ENEMY: ObjectId = ObjectId(3);
/// Player 1's Armory.
const BUILDING: ObjectId = ObjectId(4);
/// Player 2's Rifle Legionnaire far out of sight.
const FAR_ENEMY: ObjectId = ObjectId(5);
/// Player 2's Peacekeeper within sight, which a test def makes always invisible.
const HIDDEN: ObjectId = ObjectId(6);
/// Player 1's Rifle Legionnaire far off.
const FAR_OWN: ObjectId = ObjectId(7);
/// Player 1's second Sabre Legionnaire with the cast.
const OTHER_CASTER: ObjectId = ObjectId(8);

fn spell(cost: CastCost, range: Option<f32>, targets: CastTargets) -> OnUnitDef {
    OnUnitDef {
        effect: OnUnitEffect::Mark,
        cost,
        range,
        targets,
        time: 0,
        amount: 0.0,
        cooldown: 0,
        bases: &[],
        gate: None,
        leash: None,
        queueable: true,
    }
}

/// The game of the module docs, its casters with `energy` points, one tick in, so that each player has its vision.
fn game(spell: OnUnitDef, energy: f32) -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(energy),
        refill: Refill::PerSecond(0.0),
        min: 0.0,
    });
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::OnUnit(spell)]);
    let hidden = ObjectDef {
        always_invisible: true,
        ..ObjectKind::Peacekeeper.def().clone()
    };
    let guards = vec![TestDef::set(caster), TestDef::set(hidden)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(420.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(540.0, 700.0))
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(4, 2)))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(3500.0, 700.0))
        .spawn(ObjectKind::Peacekeeper, Some(P2), at(420.0, 820.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(1400.0, 700.0))
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 820.0));
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    (guards, sim)
}

fn cast_by(units: &[ObjectId], target: ObjectId) -> PlayerCommand {
    let ability = Ability::CastOn {
        spell: OnUnitEffect::Mark,
        target,
    };
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: units.to_vec(),
            ability,
        },
    }
}

fn cast(target: ObjectId) -> PlayerCommand {
    cast_by(&[CASTER], target)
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

fn move_to(x: f32, y: f32, queue: bool) -> PlayerCommand {
    order(OrderKind::Move(Target::Point(Vec2::new(x, y))), queue)
}

fn cast_on_order(target: ObjectId) -> OrderKind {
    OrderKind::CastOn {
        spell: OnUnitEffect::Mark,
        target,
    }
}

/// One tick: its events.
fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

/// The casts among `events`: caster and target.
fn casts(events: &[SimEvent]) -> Vec<(ObjectId, ObjectId)> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::CastOn { caster, target, .. } => Some((caster, target)),
            _ => None,
        })
        .collect()
}

fn energy_of(sim: &Sim, id: ObjectId) -> u32 {
    sim.object(id).unwrap().energy.unwrap()
}

fn pos(sim: &Sim, id: ObjectId) -> Vec2 {
    sim.object(id).unwrap().pos
}

/// From `a`'s centre to `b`'s shape, space units, as a cast range is measured (`systems/combat.md > Range
/// Measurement`).
fn distance(sim: &Sim, a: ObjectId, b: ObjectId) -> f32 {
    let shape = |id| Shape::on_map(sim.object(id).unwrap(), &sim.map);
    shape(a).range_to(&shape(b))
}

/// Ticks until a cast, at most `limit`: its tick's index and events.
fn until_cast(sim: &mut Sim, limit: usize) -> (usize, Vec<SimEvent>) {
    for i in 0..limit {
        let events = step(sim, Vec::new());
        if !casts(&events).is_empty() {
            return (i, events);
        }
    }
    panic!("no cast in {limit} ticks");
}

/// A cast on a valid target: paid at the cast, from the caster's energy, its event once, the caster's orders kept.
#[test]
fn a_cast_on_a_valid_target_is_paid_at_the_cast_its_event_once() {
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 120.0);
    step(&mut sim, vec![move_to(300.0, 1000.0, false)]);
    let events = step(&mut sim, vec![cast(OWN)]);
    assert_eq!(casts(&events), [(CASTER, OWN)]);
    assert_eq!(energy_of(&sim, CASTER), energy::units(70.0));
    let current = sim.object(CASTER).unwrap().orders.as_ref().unwrap().current.as_ref();
    assert!(
        matches!(current.unwrap().order.kind, OrderKind::Move(_)),
        "its Move goes on"
    );
    for _ in 0..20 {
        assert!(casts(&step(&mut sim, Vec::new())).is_empty(), "once");
    }
    assert_eq!(energy_of(&sim, CASTER), energy::units(70.0));
}

/// The gate refuses a building, an enemy for a cast on own units only, an enemy out of sight and a hidden one not
/// detected, and a caster without the energy, for a fixed cost and for a cost by BeaconCapacityCost; nothing is spent.
#[test]
fn the_gate_refuses_targets_the_cast_does_not_take_and_too_little_energy() {
    let refused = |sim: &Sim, target| sim.validate(&cast(target)).err();
    let (_defs, sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 120.0);
    assert_eq!(refused(&sim, BUILDING), Some(Reject::InvalidCastTarget), "a building");
    assert_eq!(refused(&sim, ENEMY), Some(Reject::InvalidCastTarget), "an enemy");
    assert_eq!(refused(&sim, OWN), None);
    assert_eq!(refused(&sim, CASTER), None, "itself, an own unit");
    drop(_defs);
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Any), 120.0);
    assert_eq!(refused(&sim, ENEMY), None, "an enemy in sight");
    assert_eq!(
        refused(&sim, FAR_ENEMY),
        Some(Reject::InvalidCastTarget),
        "out of sight"
    );
    assert_eq!(
        refused(&sim, HIDDEN),
        Some(Reject::InvalidCastTarget),
        "hidden, not detected"
    );
    assert_eq!(refused(&sim, BUILDING), Some(Reject::InvalidCastTarget));
    let before = energy_of(&sim, CASTER);
    let events = step(&mut sim, vec![cast(FAR_ENEMY), cast(HIDDEN), cast(BUILDING)]);
    assert!(casts(&events).is_empty());
    assert_eq!(energy_of(&sim, CASTER), before, "nothing spent");
    drop(_defs);
    let (_defs, sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 40.0);
    assert_eq!(refused(&sim, OWN), Some(Reject::NotEnoughEnergy), "50 of 40");
    drop(_defs);
    let (_defs, mut sim) = game(spell(CastCost::PerCapacity(25.0), None, CastTargets::Own), 40.0);
    assert_eq!(refused(&sim, OWN), Some(Reject::NotEnoughEnergy), "25 × 2 of 40");
    assert!(casts(&step(&mut sim, vec![cast(OWN)])).is_empty());
    assert_eq!(energy_of(&sim, CASTER), energy::units(40.0), "nothing spent");
    sim.objects.get_mut(&CASTER).unwrap().energy = Some(energy::units(50.0));
    assert_eq!(refused(&sim, OWN), None, "25 × 2 of 50");
    assert_eq!(casts(&step(&mut sim, vec![cast(OWN)])), [(CASTER, OWN)]);
    assert_eq!(energy_of(&sim, CASTER), 0);
}

/// Several casters: one cast, by the first in id order that may; the other keeps its energy.
#[test]
fn several_casters_make_one_cast() {
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 120.0);
    let events = step(&mut sim, vec![cast_by(&[OTHER_CASTER, CASTER], OWN)]);
    assert_eq!(casts(&events), [(CASTER, OWN)]);
    assert_eq!(energy_of(&sim, OTHER_CASTER), energy::units(120.0));
    sim.objects.get_mut(&CASTER).unwrap().energy = Some(0);
    let events = step(&mut sim, vec![cast_by(&[OTHER_CASTER, CASTER], OWN)]);
    assert_eq!(casts(&events), [(OTHER_CASTER, OWN)], "the first that has the energy");
}

/// Out of range, the caster closes in and casts on arrival, within the range from its centre; a target that moves is
/// followed; without a range, the cast is at once across the map.
#[test]
fn out_of_range_the_caster_closes_in_and_follows() {
    let range = 2.0 * SU_PER_GU;
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), Some(2.0), CastTargets::Own), 120.0);
    let start = pos(&sim, CASTER);
    let events = step(&mut sim, vec![cast(FAR_OWN)]);
    assert!(casts(&events).is_empty(), "out of range");
    assert_eq!(energy_of(&sim, CASTER), energy::units(120.0), "not paid yet");
    let (_, events) = until_cast(&mut sim, 2000);
    assert_eq!(casts(&events), [(CASTER, FAR_OWN)]);
    let at_cast = distance(&sim, CASTER, FAR_OWN);
    assert!(at_cast <= range && at_cast > range - SU_PER_GU, "on arrival: {at_cast}");
    assert!(pos(&sim, CASTER).distance(start) > 500.0);
    assert_eq!(energy_of(&sim, CASTER), energy::units(70.0));
    drop(_defs);

    // The target walks off as the caster sets out: followed.
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), Some(2.0), CastTargets::Own), 120.0);
    let flee = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![FAR_OWN],
            kind: OrderKind::Move(Target::Point(Vec2::new(2400.0, 1100.0))),
            queue: false,
        },
    };
    step(&mut sim, vec![cast(FAR_OWN), flee]);
    let (_, events) = until_cast(&mut sim, 3000);
    assert_eq!(casts(&events), [(CASTER, FAR_OWN)]);
    assert!(distance(&sim, CASTER, FAR_OWN) <= range);
    assert!(
        pos(&sim, FAR_OWN).distance(Vec2::new(1400.0, 700.0)) > 500.0,
        "it had walked off"
    );
    drop(_defs);

    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 120.0);
    let events = step(&mut sim, vec![cast(FAR_OWN)]);
    assert_eq!(casts(&events), [(CASTER, FAR_OWN)], "no range: at once");
    let orders = sim.object(CASTER).unwrap().orders.as_ref();
    assert!(orders.is_none_or(|orders| orders.current.is_none()), "no approach");
}

/// `systems/combat.md > Range Measurement`: a cast range is measured as weapon Range, from the caster's centre to the
/// target's shape. After the first tick, in which the caster steps 8.796875 su east toward the enemy in its sight (the
/// first step of its stride: 0.1 of its cycle of 88 su), the caster's own Rifle Legionnaire is 93.203125 su from its
/// centre (120 su between the centres, less its 18 su half width and the step): with a range of 94 su the cast lands
/// at once; with 93 su the caster closes in first, and casts from within it.
#[test]
fn a_cast_range_is_from_the_casters_centre() {
    for (range, at_once) in [(94.0, true), (93.0, false)] {
        let spell = spell(CastCost::Fixed(50.0), Some(range / SU_PER_GU), CastTargets::Own);
        let (_defs, mut sim) = game(spell, 120.0);
        assert_eq!(distance(&sim, CASTER, OWN), 93.203125);
        let events = step(&mut sim, vec![cast(OWN)]);
        assert_eq!(casts(&events).is_empty(), !at_once, "range {range} su");
        if !at_once {
            until_cast(&mut sim, 100);
            assert!(distance(&sim, CASTER, OWN) <= range);
        }
    }
}

/// Queued between two Moves, the cast comes at its turn and the caster moves on; a step whose target died meanwhile,
/// or whose cost the energy no longer covers, is dropped with the refusal event, and the next step runs. Player 2's
/// [`ENEMY`] and [`HIDDEN`] are removed first: within their acquisition reach (6 grid units), they would fight the
/// caster on its Moves and the target before its turn.
#[test]
fn a_queued_cast_comes_at_its_turn_or_is_dropped() {
    let first = Vec2::new(300.0, 1000.0);
    let last = Vec2::new(700.0, 1000.0);
    let queue = |target| {
        vec![
            move_to(first.x, first.y, false),
            order(cast_on_order(target), true),
            move_to(last.x, last.y, true),
        ]
    };
    let dropped = |events: &[SimEvent]| {
        (events.iter())
            .filter(|e| {
                matches!(
                    e,
                    SimEvent::OrderDropped {
                        unit: CASTER,
                        order: OrderKind::CastOn { .. }
                    }
                )
            })
            .count()
    };
    for case in ["cast", "target died", "energy spent"] {
        let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), None, CastTargets::Own), 60.0);
        sim.remove_objects(&[ENEMY, HIDDEN]);
        assert_eq!(casts(&step(&mut sim, queue(OWN))), [], "{case}: its turn hasn't come");
        match case {
            "target died" => sim.remove_objects(&[OWN]),
            "energy spent" => sim.objects.get_mut(&CASTER).unwrap().energy = Some(energy::units(10.0)),
            _ => {}
        }
        let mut turn = None;
        for _ in 0..600 {
            let events = step(&mut sim, Vec::new());
            if !casts(&events).is_empty() || dropped(&events) > 0 {
                assert!(pos(&sim, CASTER).distance(first) < 32.0, "{case}: after the first Move");
                assert!(turn.is_none(), "{case}: once");
                turn = Some((casts(&events), dropped(&events)));
            }
        }
        let expected = match case {
            "cast" => (vec![(CASTER, OWN)], 0),
            _ => (vec![], 1),
        };
        assert_eq!(turn, Some(expected), "{case}");
        assert!(pos(&sim, CASTER).distance(last) < 32.0, "{case}: the last Move ran");
    }
}

/// A save with a cast under way, the caster closing in, loads with the same state and hash, and goes on alike.
#[test]
fn a_cast_under_way_survives_save_and_load() {
    let (_defs, mut sim) = game(spell(CastCost::Fixed(50.0), Some(2.0), CastTargets::Own), 120.0);
    step(&mut sim, vec![cast(FAR_OWN)]);
    for _ in 0..10 {
        step(&mut sim, Vec::new());
    }
    let current = sim.object(CASTER).unwrap().orders.as_ref().unwrap().current.as_ref();
    assert_eq!(current.unwrap().order.kind, cast_on_order(FAR_OWN));
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.state_hash(), sim.state_hash());
    let (a, b) = (until_cast(&mut sim, 2000), until_cast(&mut loaded, 2000));
    assert_eq!(a, b);
    assert_eq!(loaded.state_hash(), sim.state_hash());
}
