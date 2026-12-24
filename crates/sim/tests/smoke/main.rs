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
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SU_PER_GU, SimEvent, SpawnAt, Target,
    Tick, TilePos, Vec2, VisibilityState,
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
const REVEAL_TICKS: Tick = 48;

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
        assert!(t.sim().tick() < 600, "the layer drives east");
        t.step();
    }
}

/// Runs until the layer has parked at its goal, near it and at rest for 10 ticks (its move order stays on it once it
/// arrives), and gives that tick.
fn park(t: &mut TestSim) -> Tick {
    let mut still = 0;
    while still < 10 {
        assert!(t.sim().tick() < 800, "the layer parks");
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
/// eye's side are; once the wall clears, 15 s after it was laid, the unit is seen again.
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
    t.run_until(laid + 480);
    assert!(sees(&t, P2, BATTERY), "seen again once the wall clears");
}

/// A unit inside smoke sees nothing: the layer, parked at its goal with its Cover on, stands in its own smoke, laid
/// where it stands, and the tiles round it turn Explored for its owner, no other unit of its seeing there; switched
/// off, its smoke clears 15 s after it was last laid, and it sees again.
#[test]
fn a_unit_inside_smoke_sees_nothing() {
    let mut t = field(|b| b);
    let parked = park(&mut t);
    let at = t.sim().object(LAYER).unwrap().pos;
    assert!(
        t.sim().patches().covers(sc_sim::defs::PatchKind::Smoke, at),
        "in its smoke"
    );
    t.run_until(parked + 40);
    for dx in [-128.0, 0.0, 128.0] {
        assert_eq!(state(&t, P1, at + Vec2::new(dx, 0.0)), VisibilityState::Explored);
    }
    t.at(parked + 41, P1, press(LAYER, Ability::Cover { on: false }));
    t.run_until(parked + 41 + 480);
    assert_eq!(
        state(&t, P1, at),
        VisibilityState::Visible,
        "sees again once its smoke clears"
    );
}

/// Parked with its Cover on, the layer lays where it stands (`factions/syndicate/units/shadebringer.md > Trail rules`):
/// its centre is in its smoke and, 40 ticks on, it sees nothing, not even the clear tiles beside it
/// (`factions/syndicate/units/shadebringer.md > Cover (toggle)`). Driving off east, its trail's head goes back behind
/// it, one smoke radius behind its rear edge, the piece where it stood staying on the ground as it was last laid; 320
/// su on, its centre long clear of the smoke, it sees ahead of it again.
#[test]
fn parked_with_cover_on_it_is_blind_in_its_smoke_and_driving_off_it_lays_behind_it() {
    let mut t = field(|b| b);
    let parked = park(&mut t);
    t.run_until(parked + 40);
    let at = t.sim().object(LAYER).unwrap().pos;
    let smoke = |t: &TestSim, p: Vec2| t.sim().patches().covers(PatchKind::Smoke, p);
    assert!(smoke(&t, at), "its centre in its smoke");
    let laid = t.sim().object(LAYER).unwrap().tanks.unwrap().smoke.laid;
    assert_eq!(laid, Some(at), "laid where it stands");
    let beside = at + Vec2::new(128.0, 0.0);
    assert!(!smoke(&t, beside));
    assert_eq!(state(&t, P1, beside), VisibilityState::Explored, "blind");
    t.at(parked + 41, P1, order(LAYER, move_to(2400.0, WALL_Y)));
    let radius = PatchKind::Smoke.def().radius;
    let mut kept = None;
    while t.sim().object(LAYER).unwrap().pos.x < at.x + 320.0 {
        assert!(t.sim().tick() < parked + 300, "it drives off");
        let stood = t.sim().patches().iter().find(|p| p.centre == at).map(|p| p.until);
        t.step();
        let tick = t.sim().tick();
        let o = t.sim().object(LAYER).unwrap();
        if o.pos == at {
            continue;
        }
        let kept = *kept.get_or_insert(stood.expect("the piece where it stood"));
        let now = t.sim().patches().iter().find(|p| p.centre == at).map(|p| p.until);
        assert_eq!(
            now,
            Some(kept),
            "tick {tick}: the piece where it stood, as it was last laid"
        );
        let head = o.tanks.unwrap().smoke.laid.expect("laying");
        assert!(
            (head.distance(trail_point(o)) - radius).abs() < 1e-3,
            "tick {tick}: {head}"
        );
        assert!(head.x < o.pos.x - radius, "tick {tick}: {head} behind it");
    }
    let o = t.sim().object(LAYER).unwrap();
    assert!(!smoke(&t, o.pos), "clear of its smoke");
    assert_eq!(
        state(&t, P1, o.pos + Vec2::new(320.0, 0.0)),
        VisibilityState::Visible,
        "sees again"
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

/// A unit whose centre is inside the smoke is seen by a clear tile under it: the layer, parked facing east with its
/// Cover on, has its centre in its last piece, laid where it stands, and player 2's eye north of it sees the tile
/// under its north side, outside the smoke, and so the layer.
#[test]
fn a_unit_with_its_centre_inside_the_smoke_is_seen_by_a_clear_tile_under_it() {
    let north_eye = SpawnAt::Point(Vec2::new(1600.0, 568.0));
    let mut t = field(|b| b.spawn(ObjectKind::Shadebringer, Some(P2), north_eye));
    let parked = park(&mut t);
    t.run_until(parked + 10);
    let at = t.sim().object(LAYER).unwrap().pos;
    let smoke = |p: Vec2| t.sim().patches().covers(PatchKind::Smoke, p);
    assert!(smoke(at), "its centre in its smoke");
    // The tile north of its centre, whose south edge is the wall's line: the layer's 60 su width overlaps it.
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
    for tick in start + 1..start + 240 {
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

/// A wall across the whole map with a one-tile gap, its smoke laid over the gap by a Shadebringer of player 2's that
/// drives through it, and then a Missile Turret of player 2's put in the gap, which no unit of player 1 sees: a Militant
/// of player 1's ordered through the gap bumps into the turret, learns nothing from that, plans straight through it again
/// and bumps again until its re-plans run out, and its Move fails, 208 ticks after its first bump (measured here from the
/// order, which the first bump follows by about 40 ticks: 250 in all). Its box never overlaps the turret's tile
/// (`systems/controls/behaviors.md > PathKnowledge`).
///
/// The Militant sent is the one put 100 su west of the gap with the turret, the fourth object; the one the scenario
/// starts with stands 700 su off, and would reach the gap only after the smoke has gone.
#[test]
fn a_unit_bumping_into_a_structure_it_cannot_see_replans_into_it_and_its_move_fails() {
    const WALL_X: usize = 20;
    const GAP_ROW: usize = 11;
    let rows: Vec<String> = (0..24)
        .map(|y| {
            (0..64)
                .map(|x| if x == WALL_X && y != GAP_ROW { 'M' } else { '.' })
                .collect()
        })
        .collect();
    let row_y = (GAP_ROW as f32 + 0.5) * 64.0;
    let wall_x = WALL_X as f32 * 64.0;
    let (layer, militant, turret) = (ObjectId(1), ObjectId(4), ObjectId(3));
    let mut t = ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::Shadebringer,
            Some(P2),
            SpawnAt::Point(Vec2::new(wall_x - 200.0, row_y)),
        )
        .spawn(
            ObjectKind::Militant,
            Some(P1),
            SpawnAt::Point(Vec2::new(wall_x - 700.0, row_y)),
        )
        .start();
    t.without_auto_targeting();
    t.run_until(1);
    t.at(2, P2, press(layer, Ability::Cover { on: true }));
    t.at(2, P2, order(layer, move_to(wall_x + 300.0, row_y)));
    t.run_until(2);
    while t.sim().object(layer).unwrap().pos.x < wall_x + 150.0 {
        assert!(t.sim().tick() < 800, "the layer drives through the gap");
        t.step();
    }
    // The turret and a Militant of player 1's appear in the smoke, and the Militant is sent through at once.
    let at = t.sim().tick() + 1;
    t.debug_at(
        at,
        DebugCommand::Spawn {
            kind: ObjectKind::MissileTurret,
            owner: Some(P2),
            at: SpawnAt::Tile(TilePos::new(WALL_X as i32, GAP_ROW as i32)),
            orientation: Default::default(),
        },
    );
    t.debug_at(
        at,
        DebugCommand::Spawn {
            kind: ObjectKind::Militant,
            owner: Some(P1),
            at: SpawnAt::Point(Vec2::new(wall_x - 100.0, row_y)),
            orientation: Default::default(),
        },
    );
    let ordered = at + 1;
    t.at(ordered, P1, order(militant, move_to(wall_x + 600.0, row_y)));
    t.run_until(ordered);
    assert_eq!(t.sim().object(turret).unwrap().kind, ObjectKind::MissileTurret);
    assert!(
        t.sim()
            .patches()
            .covers(PatchKind::Smoke, t.sim().object(turret).unwrap().pos),
        "in smoke"
    );

    // The tile's bounds, and the Militant's half-extents.
    let (lo, hi) = (
        Vec2::new(wall_x, GAP_ROW as f32 * 64.0),
        Vec2::new(wall_x + 64.0, (GAP_ROW + 1) as f32 * 64.0),
    );
    let half = t
        .sim()
        .object(militant)
        .unwrap()
        .def()
        .half_extents()
        .expect("a unit has a box");
    let mut failed = None;
    for tick in ordered..ordered + 1000 {
        t.step();
        let p = t.sim().object(militant).unwrap().pos;
        assert!(
            !(p.x - half.x < hi.x && p.x + half.x > lo.x && p.y - half.y < hi.y && p.y + half.y > lo.y),
            "tick {tick}: its box overlaps the turret's tile: unit at {p} (half {half}), tile {lo} to {hi}"
        );
        assert!(
            !sees(&t, P1, turret),
            "tick {tick} (ordered {ordered}): the turret is seen: unit at {p}, covered {}, layer {}",
            t.sim()
                .patches()
                .covers(PatchKind::Smoke, t.sim().object(turret).unwrap().pos),
            t.sim().object(layer).unwrap().pos
        );
        failed = (t.events().iter())
            .find_map(|(at, e)| matches!(*e, SimEvent::MoveFailed { unit } if unit == militant).then_some(*at));
        if failed.is_some() {
            break;
        }
    }
    let failed = failed.expect("its Move fails");
    assert!(
        (180..=260).contains(&(failed - ordered)),
        "about 208 ticks: {}",
        failed - ordered
    );
}

/// Whether `player` sees a haze on the tile at `at`: under smoke one of their objects would see but for it
/// (`systems/mechanics/energy_and_effects.md > Ground fields`).
fn in_haze(t: &TestSim, player: PlayerId, at: Vec2) -> bool {
    let vision = t.sim().vision().player(player).expect("in the game");
    vision.in_haze(TilePos::containing(at))
}

/// The smoke between the two sides shows to both as a haze where their sight meets it: the wall's tiles between the
/// Battery and the eye, under smoke.
#[test]
fn both_sides_see_the_haze_where_their_sight_meets_the_wall() {
    let mut t = field(|b| b);
    walled(&mut t);
    let between = Vec2::new(800.0, WALL_Y);
    assert!(t.sim().patches().covers(PatchKind::Smoke, between));
    assert_ne!(state(&t, P2, between), VisibilityState::Visible);
    for player in [P1, P2] {
        assert!(in_haze(&t, player, between), "{player:?} sees the haze");
    }
}

/// Smoke out of a player's sight shows nothing to them: every tile of player 2's haze lies within its one eye's
/// reach, and the wall's start, far west of it, is under smoke and not in it.
#[test]
fn smoke_out_of_a_players_sight_is_not_in_their_haze() {
    let mut t = field(|b| b);
    walled(&mut t);
    let start = Vec2::new(300.0, WALL_Y);
    assert!(t.sim().patches().covers(PatchKind::Smoke, start));
    assert!(!in_haze(&t, P2, start), "out of its sight");
    let reach = (6.0 + 2.0) * SU_PER_GU;
    let mut hazed = 0;
    for y in 0..24 {
        for x in 0..64 {
            let centre = (Vec2::new(x as f32, y as f32) + 0.5) * SU_PER_GU;
            if in_haze(&t, P2, centre) {
                hazed += 1;
                assert!(centre.distance(EYE_AT) <= reach, "({x}, {y}) out of the eye's reach");
            }
        }
    }
    assert!(hazed > 0);
}

/// The owner of a Shadebringer parked in its smoke, blind there, sees the haze round it, over the trail behind it;
/// the enemy, far off, doesn't.
#[test]
fn the_owner_sees_the_haze_round_its_shadebringer_parked_in_its_smoke() {
    let mut t = field(|b| b);
    let parked = park(&mut t);
    t.run_until(parked + 40);
    let at = t.sim().object(LAYER).unwrap().pos;
    for dx in [-256.0, -128.0, 0.0] {
        let tile = at + Vec2::new(dx, 0.0);
        assert!(t.sim().patches().covers(PatchKind::Smoke, tile), "{dx}");
        assert_eq!(state(&t, P1, tile), VisibilityState::Explored);
        assert!(in_haze(&t, P1, tile), "{dx}");
        assert!(!in_haze(&t, P2, tile), "{dx}");
    }
}
