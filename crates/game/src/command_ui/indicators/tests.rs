//! The indicators' colours (`systems/controls/hud.md > Color language`;'s gathering markers).

use super::*;
use sc_sim::Target;
use sc_sim::tech_effects::TechEffects;

#[test]
fn indicator_colours_follow_the_colour_language() {
    let p = Vec2::new(10.0, 20.0);
    assert_eq!(order_color(OrderKind::Move(Target::Point(p))), Some(MOVE_COLOR));
    assert_eq!(
        order_color(OrderKind::Move(Target::Object(ObjectId(3)))),
        Some(MOVE_COLOR)
    );
    assert_eq!(order_color(OrderKind::Attack(ObjectId(3))), Some(ATTACK_COLOR));
    assert_eq!(order_color(OrderKind::AttackGround(p)), Some(ATTACK_COLOR));
    assert_eq!(order_color(OrderKind::AttackMove(p)), Some(AGGRESSIVE_COLOR));
    assert_eq!(order_color(OrderKind::Patrol(p)), Some(AGGRESSIVE_COLOR));
    assert_eq!(order_color(OrderKind::Hold), None);
    assert_eq!(order_color(OrderKind::Stop), None);
    assert_eq!(order_color(OrderKind::Gather(ObjectId(3))), Some(GATHER_COLOR));
    assert_eq!(order_color(OrderKind::DropOff(ObjectId(3))), Some(RETURN_COLOR));
}

/// A thrown grenade (a Sonic Grenade's or an EMP Grenade's throw) is marked at its point in Attack Ground's red, and
/// its pointer is Attack Ground's (`systems/controls/hud.md > Indicator assignments`).
#[test]
fn a_grenade_throw_has_attack_grounds_indicator_and_pointer() {
    let at = Vec2::new(10.0, 20.0);
    let throw = OrderKind::ThrowGrenade { at };
    let ground = OrderKind::AttackGround(at);
    assert_eq!(order_color(throw), Some(ATTACK_COLOR));
    assert_eq!(order_color(throw), order_color(ground));
    let look = orders::indicator_of(throw).expect("a throw has an indicator");
    assert!(matches!(look.mark, orders::Mark::At), "marked at its point");
    assert_eq!(orders::row(throw).pointer, orders::row(ground).pointer);
    assert_eq!(
        orders::row(throw).pointer,
        crate::command_ui::resolution::PointerDisplay::AttackGround
    );
}

/// A queued Inspire, cast round its caster wherever it stands at its turn, has no mark and no leg of a route; a queued
/// Suppress, aimed at its point, has a Move's (`super::orders::indicator_of`).
#[test]
fn a_queued_inspire_has_no_mark_and_a_suppress_has_one() {
    use sc_sim::AreaAbility::{Inspire, Suppress};
    let at = Vec2::new(10.0, 20.0);
    let toward = |ability| OrderKind::CastToward { ability, at };
    assert_eq!(order_color(toward(Inspire)), None);
    assert_eq!(order_color(toward(Suppress)), Some(MOVE_COLOR));
}

/// A route's leg ends at the point an order aimed at the ground is aimed at, its marker's: an Attack Ground's, a queued
/// Suppress's, an anchor's launch; a Move's goes by its unit's destination instead (`Order::destination`).
#[test]
fn legs_end_at_the_point_a_ground_order_is_aimed_at() {
    use sc_sim::AreaAbility::Suppress;
    let at = Vec2::new(10.0, 20.0);
    assert_eq!(aimed_at(OrderKind::AttackGround(at)), Some(at));
    assert_eq!(aimed_at(OrderKind::CastToward { ability: Suppress, at }), Some(at));
    assert_eq!(aimed_at(OrderKind::PhaseAnchor { at }), Some(at));
    assert_eq!(aimed_at(OrderKind::Move(Target::Point(at))), None);
}

/// Each gathering marker has a colour none of the others has, the colour language's (`systems/controls/hud.md > Color
/// language`) included; their shapes are the drawing's own (`gathering::draw`).
#[test]
fn the_gathering_markers_have_colours_of_their_own() {
    let mut colors: Vec<[u8; 4]> = GatheringMarker::ALL
        .map(|m| m.color().to_srgba().to_u8_array())
        .to_vec();
    colors.extend([MOVE_COLOR, ATTACK_COLOR, AGGRESSIVE_COLOR].map(|c| c.to_srgba().to_u8_array()));
    let distinct: BTreeSet<[u8; 4]> = colors.iter().copied().collect();
    assert_eq!(distinct.len(), colors.len(), "{colors:?}");
}

/// Two Drone Operators of player 1 (1 at (1280, 1280), 2 at (300, 300)) and a Peacekeeper (3), operator 1's drone
/// (4) launched in tick 2: the game at the end of that tick.
fn launched() -> sc_sim::testing::TestSim {
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Command, Faction, ObjectKind, PlayerId, SpawnAt};

    let (p1, operator) = (PlayerId(1), ObjectKind::DroneOperator);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 40].join("\n"))
        .faction(p1, Faction::Gdo)
        .spawn(operator, Some(p1), SpawnAt::Point(Vec2::new(1280.0, 1280.0)))
        .spawn(operator, Some(p1), SpawnAt::Point(Vec2::new(300.0, 300.0)))
        .spawn(
            ObjectKind::Peacekeeper,
            Some(p1),
            SpawnAt::Point(Vec2::new(1280.0, 1380.0)),
        )
        .start();
    let launch = Command::Order {
        units: vec![ObjectId(1)],
        kind: OrderKind::Launch,
        queue: false,
    };
    t.at(2, p1, launch);
    t.run_until(2);
    t
}

/// The leash ring: a selected drone, or its selected operator, or both, show its leash once, round the operator;
/// a Peacekeeper, or an operator whose drone is in stock, none, and another player's selection none. Every point of the
/// ring is where the drone's Silhouette would be its leash from the operator's centre, 8 grid units
/// (`sc_sim::tether::past_leash`): just inside it the drone flies on, just outside it falls.
#[test]
fn the_leash_ring_runs_where_the_drone_meets_its_leash() {
    use sc_sim::{ObjectKind, PlayerId, tether};

    use crate::selection::Selection;
    let p1 = PlayerId(1);
    let t = launched();
    let drone = ObjectId(4);
    let sim = t.sim();
    assert_eq!(sim.object(drone).map(|o| o.kind), Some(ObjectKind::OperatorDrone));
    let held = leash::Leash {
        operator: ObjectId(1),
        drone,
    };
    let of = |ids: &[u32]| {
        let kind = |n: u32| sim.object(ObjectId(n)).expect("in the game").kind;
        let selection = Selection::new(ids.iter().map(|&n| (ObjectId(n), kind(n))));
        leash::leashes(sim, &selection, p1)
    };
    assert_eq!([of(&[4]), of(&[1]), of(&[1, 4])], [vec![held], vec![held], vec![held]]);
    assert_eq!([of(&[3]), of(&[2])], [vec![], vec![]], "no drone out");
    let theirs = Selection::new([(drone, ObjectKind::OperatorDrone)]);
    assert_eq!(leash::leashes(sim, &theirs, PlayerId(2)), []);

    let ring = leash::ring(sim, held, 1.0, &TechEffects::NONE).expect("a leash");
    assert_eq!(ring.first(), ring.last(), "closed");
    let centre = sim.object(ObjectId(1)).expect("the operator").pos;
    let half = sim
        .object(ObjectId(4))
        .expect("out")
        .kind
        .def()
        .half_extents()
        .expect("a square");
    let gap = |p: Vec2| ((p - centre).abs() - half).max(Vec2::ZERO).length();
    for &p in &ring {
        assert!((gap(p) - 512.0).abs() < 0.01, "{p}: {}", gap(p));
    }
    let operator = sim.object(ObjectId(1)).expect("the operator");
    let mut flown = sim.object(drone).expect("out").clone();
    let east = ring[0];
    flown.pos = east - Vec2::new(1.0, 0.0);
    assert!(!tether::past_leash(&flown, operator, &TechEffects::NONE), "inside");
    flown.pos = east + Vec2::new(1.0, 0.0);
    assert!(tether::past_leash(&flown, operator, &TechEffects::NONE), "outside");
}

/// The ring follows its owner's research: with a test effect lengthening the Operator Drone's leash by 2 grid units,
/// every point lies 10 grid units from the operator's centre to the drone's Silhouette, where the drone falls with the
/// effect.
#[test]
fn the_leash_ring_follows_a_researched_leash() {
    use sc_sim::defs::Effect;
    use sc_sim::{ObjectKind, PlayerId, tether};

    let t = launched();
    let sim = t.sim();
    let longer = Effect::Leash {
        kinds: &[ObjectKind::OperatorDrone],
        gu: 2.0,
    };
    let effects = TechEffects::from_effects([(PlayerId(1), longer)]);
    let held = leash::Leash {
        operator: ObjectId(1),
        drone: ObjectId(4),
    };
    let ring = leash::ring(sim, held, 1.0, &effects).expect("a leash");
    let centre = sim.object(ObjectId(1)).expect("the operator").pos;
    let half = sim
        .object(ObjectId(4))
        .expect("out")
        .kind
        .def()
        .half_extents()
        .expect("a square");
    let gap = |p: Vec2| ((p - centre).abs() - half).max(Vec2::ZERO).length();
    for &p in &ring {
        assert!((gap(p) - 640.0).abs() < 0.01, "{p}: {}", gap(p));
    }
    let operator = sim.object(ObjectId(1)).expect("the operator");
    let mut flown = sim.object(ObjectId(4)).expect("out").clone();
    flown.pos = ring[0] - Vec2::new(1.0, 0.0);
    assert!(!tether::past_leash(&flown, operator, &effects), "inside");
    flown.pos = ring[0] + Vec2::new(1.0, 0.0);
    assert!(tether::past_leash(&flown, operator, &effects), "outside");
}
