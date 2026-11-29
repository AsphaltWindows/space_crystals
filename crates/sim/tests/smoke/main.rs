//! The Shadebringer's smoke and sight (`factions/syndicate/units/shadebringer.md > Cover (toggle)`, `core/vision.md`,
//! `factions/syndicate/units/prism.md > Sight`), through the gate, one test binary: a wall of smoke hides what is past
//! it until it clears, a unit inside smoke sees nothing, a Prism sees through it and into it, and an attacker firing
//! from behind it is revealed after each hit all the same.
//!
//! Every test runs under the invariants of `TestSim`, the vision's V1 among them.

use sc_sim::command::Ability;
use sc_sim::defs::PatchKind;
use sc_sim::patches::trail_point;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
    VisibilityState,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Shadebringer that lays the wall, driving east along y = 768 with its Cover on from tick 2.
const LAYER: ObjectId = ObjectId(1);
/// Player 1's Laser Battery, south of the wall.
const BATTERY: ObjectId = ObjectId(2);
/// Player 2's Shadebringer north of the wall, 350 su from the Battery: within its SightRange of 6 grid units.
const EYE: ObjectId = ObjectId(4);
/// `core/vision.md > Attacks from outside vision`: 1.5 s.
const REVEAL_TICKS: Tick = 24;

/// The wall's line, and where the Battery and the eye stand across it.
const WALL_Y: f32 = 768.0;
const BATTERY_AT: Vec2 = Vec2::new(800.0, 918.0);
const EYE_AT: Vec2 = Vec2::new(800.0, 568.0);

/// The field, on a flat 64 × 24 map, with `more` spawned after the four, from id 5; tick 1 has run, the layer told
/// to switch its Cover on and drive east in tick 2.
fn field(more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let point = |v: Vec2| SpawnAt::Point(v);
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Shadebringer, Some(P1), point(Vec2::new(200.0, WALL_Y)))
        .spawn(ObjectKind::LaserBattery, Some(P1), point(BATTERY_AT))
        .spawn(ObjectKind::Shadebringer, Some(P1), point(Vec2::new(1000.0, 568.0)))
        .spawn(ObjectKind::Shadebringer, Some(P2), point(EYE_AT));
    let mut t = more(builder).start();
    t.without_auto_targeting();
    t.run_until(1);
    t.at(2, P1, press(LAYER, Ability::Cover { on: true }));
    t.at(2, P1, order(LAYER, move_to(1600.0, WALL_Y)));
    t
}

fn press(unit: ObjectId, ability: Ability) -> Command {
    Command::Ability {
        units: vec![unit],
        ability,
    }
}

fn order(unit: ObjectId, kind: OrderKind) -> Command {
    Command::Order {
        units: vec![unit],
        kind,
        queue: false,
    }
}

fn move_to(x: f32, y: f32) -> OrderKind {
    OrderKind::Move(Target::Point(Vec2::new(x, y)))
}

/// Whether `player` sees object `id` now.
fn sees(t: &TestSim, player: PlayerId, id: ObjectId) -> bool {
    let o = t.sim().object(id).expect("on the map");
    t.sim().vision().sees(player, o)
}

/// How `player` sees the tile at `at`.
fn state(t: &TestSim, player: PlayerId, at: Vec2) -> VisibilityState {
    t.sim().vision().state(player, TilePos::containing(at))
}

/// Runs until the layer has driven past x = 1100, its wall laid from its start to there.
fn walled(t: &mut TestSim) {
    while t.sim().object(LAYER).unwrap().pos.x < 1100.0 {
        assert!(t.sim().tick() < 300, "the layer drives east");
        t.step();
    }
}

/// Runs until the layer has parked at its goal, near it and at rest for 5 ticks (its move order stays on it once it
/// arrives), and gives that tick.
fn park(t: &mut TestSim) -> Tick {
    let mut still = 0;
    while still < 5 {
        assert!(t.sim().tick() < 400, "the layer parks");
        t.step();
        let o = t.sim().object(LAYER).unwrap();
        still = if o.pos.x > 1500.0 && o.pos == o.prev_pos {
            still + 1
        } else {
            0
        };
    }
    t.sim().tick()
}

/// A unit past a wall of smoke is unseen, and the tiles past the wall and in it aren't Visible, while the tiles on the
/// eye's side are; once the wall clears, 12 s after it was laid, the unit is seen again.
#[test]
fn a_unit_behind_a_wall_of_smoke_is_unseen_until_it_clears() {
    let mut t = field(|b| b);
    assert!(sees(&t, P2, BATTERY), "seen before the wall");
    walled(&mut t);
    let laid = t.sim().tick();
    assert!(!sees(&t, P2, BATTERY), "hidden behind the wall");
    assert_eq!(
        state(&t, P2, Vec2::new(800.0, WALL_Y)),
        VisibilityState::Explored,
        "in it"
    );
    assert_eq!(state(&t, P2, BATTERY_AT), VisibilityState::Explored, "behind it");
    assert_eq!(
        state(&t, P2, Vec2::new(800.0, 680.0)),
        VisibilityState::Visible,
        "this side"
    );
    t.run_until(laid + 200);
    assert!(sees(&t, P2, BATTERY), "seen again once the wall clears");
}

/// A unit inside smoke sees nothing: the layer, parked at its goal with its Cover on, stands in its own smoke, and the
/// tiles round it turn Explored for its owner, no other unit of its seeing there.
#[test]
fn a_unit_inside_smoke_sees_nothing() {
    let mut t = field(|b| b);
    let parked = park(&mut t);
    let at = t.sim().object(LAYER).unwrap().pos;
    assert!(
        t.sim().patches().covers(sc_sim::defs::PatchKind::Smoke, at),
        "in its smoke"
    );
    t.run_until(parked + 20);
    for dx in [-128.0, 0.0, 128.0] {
        assert_eq!(state(&t, P1, at + Vec2::new(dx, 0.0)), VisibilityState::Explored);
    }
    t.at(parked + 21, P1, press(LAYER, Ability::Cover { on: false }));
    t.run_until(parked + 21 + 200);
    assert_eq!(
        state(&t, P1, at),
        VisibilityState::Visible,
        "sees again once its smoke clears"
    );
}

/// Driving with its Cover on, the layer lays each new piece of smoke one smoke radius behind its rear edge, so its
/// centre stays clear of its smoke and it keeps its sight ahead of it.
#[test]
fn a_shadebringer_driving_with_cover_on_keeps_its_sight_ahead_of_it() {
    let mut t = field(|b| b);
    let radius = PatchKind::Smoke.def().radius;
    let (mut last, mut pieces) = (None, 0);
    while t.sim().object(LAYER).unwrap().pos.x < 1100.0 {
        assert!(t.sim().tick() < 300, "the layer drives east");
        t.step();
        let o = t.sim().object(LAYER).unwrap();
        let laid = o.tanks.unwrap().smoke.laid;
        // Past the piece it laid where it stood when switched on.
        if o.pos.x < 260.0 {
            last = laid;
            continue;
        }
        let tick = t.sim().tick();
        assert!(
            !t.sim().patches().covers(PatchKind::Smoke, o.pos),
            "tick {tick}: clear of its smoke"
        );
        if laid != last {
            let at = laid.expect("laying");
            assert!(
                (at.distance(trail_point(o)) - radius).abs() < 1e-3,
                "tick {tick}: {at} one radius behind"
            );
            assert!(at.x < o.pos.x - radius, "tick {tick}: {at} behind it");
            (last, pieces) = (laid, pieces + 1);
        }
    }
    assert!(pieces >= 10, "a wall of {pieces}");
    let at = t.sim().object(LAYER).unwrap().pos;
    assert_eq!(
        state(&t, P1, at + Vec2::new(320.0, 0.0)),
        VisibilityState::Visible,
        "ahead of it, no other unit of its seeing there"
    );
}

/// A unit whose centre is just inside the smoke's edge is seen by a clear tile under it: the layer, parked facing east
/// with its Cover on, has its centre in its last piece, laid at its rear edge, 4 su inside its edge, and player 2's
/// eye north of it sees the tile under its north side, outside the smoke, and so the layer.
#[test]
fn a_unit_with_its_centre_just_inside_the_smoke_is_seen_by_a_clear_tile_under_it() {
    let north_eye = SpawnAt::Point(Vec2::new(1600.0, 568.0));
    let mut t = field(|b| b.spawn(ObjectKind::Shadebringer, Some(P2), north_eye));
    let parked = park(&mut t);
    t.run_until(parked + 5);
    let at = t.sim().object(LAYER).unwrap().pos;
    let smoke = |p: Vec2| t.sim().patches().covers(PatchKind::Smoke, p);
    assert!(smoke(at), "its centre in its smoke");
    // The tile north of its centre, whose south edge is the wall's line: the layer's 40 su width overlaps it.
    let tile = Vec2::new((at.x / 64.0).floor() * 64.0 + 32.0, WALL_Y - 32.0);
    assert!(!smoke(tile), "the tile's sight point {tile} outside the smoke");
    assert_eq!(state(&t, P2, tile), VisibilityState::Visible);
    assert!(sees(&t, P2, LAYER), "seen by that tile");
    assert!(!sees(&t, P1, ObjectId(5)), "while it sees nothing, not even that eye");
}

/// A Prism (a satellite) sees through the wall and into it: beside the eye, player 2 sees the Battery past the wall,
/// and the wall's tiles.
#[test]
fn the_prism_sees_through_the_wall_and_into_the_smoke() {
    let prism = |b: ScenarioBuilder| b.spawn(ObjectKind::Prism, Some(P2), SpawnAt::Point(Vec2::new(760.0, 568.0)));
    let mut t = field(prism);
    walled(&mut t);
    assert!(sees(&t, P2, BATTERY), "through the wall");
    assert_eq!(
        state(&t, P2, Vec2::new(800.0, WALL_Y)),
        VisibilityState::Visible,
        "into it"
    );
}

/// `core/vision.md > Attacks from outside vision` through smoke: a Laser Battery firing from behind the wall at
/// player 2's unit is Visible to player 2 for 1.5 s after each hit, and unseen otherwise.
#[test]
fn a_laser_battery_firing_from_behind_smoke_is_revealed_after_each_hit() {
    let mut t = field(|b| b);
    walled(&mut t);
    let start = t.sim().tick();
    t.at(start + 1, P1, order(BATTERY, OrderKind::Attack(EYE)));
    let mut hits: Vec<Tick> = Vec::new();
    for tick in start + 1..start + 120 {
        t.step();
        hits = (t.events().iter())
            .filter_map(|(at, e)| matches!(*e, SimEvent::Hit { attacker, .. } if attacker == BATTERY).then_some(*at))
            .collect();
        let revealed = hits.last().is_some_and(|&last| tick - last < REVEAL_TICKS);
        assert_eq!(sees(&t, P2, BATTERY), revealed, "tick {tick}, hits {hits:?}");
    }
    assert!(hits.len() >= 2, "it kept firing: {hits:?}");
    assert!(t.sim().patches().count(sc_sim::defs::PatchKind::Smoke) > 0);
}
