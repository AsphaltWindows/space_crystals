//! A shot from the fog: its shooter is revealed for a while to the player whose object it hit, and every shot shows
//! only over the player's Visible tiles, from the fog edge, a revealed shooter's included.

use sc_sim::testing::ScenarioBuilder;
const REVEAL_TICKS: sc_sim::Tick = sc_sim::tuning::vision::BUILTIN.reveal_ticks;
use sc_sim::{GameSetup, OrderKind, Slot};
use space_crystals::combat_effects::{CombatEffects, Tracer, shot_spans, visible_spans};

use super::*;

/// 24 × 5 tiles: level 0 in the west, a ramp on column 12, level 1 from column 13 on.
const STEP: &str = "
    ........................
    ........................
    ........................
    ........................
    ........................

    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
";

/// Where player 1 sees a shot from player 2's Peacekeeper on (14, 2) to its own unit, [`VICTIM_GAP`] grid units west
/// of it, begin: at the east edge of tile (13, 2), the last tile player 1's unit sees that way (5 grid units up to
/// level 1, the tile centres' distance), half a grid unit from the shooter's centre, 0.5 / 5.28 of the way.
const FOG_EDGE: (f32, f32) = (0.5 / VICTIM_GAP, 1.0);

/// The shot spans `got` are `want`, to a few roundings of the fractions (a point is a multiple of a grid unit's 64 su).
fn assert_spans(got: &[(f32, f32)], want: &[(f32, f32)], what: &str) {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    assert!(
        got.len() == want.len() && got.iter().zip(want).all(|(g, w)| near(g.0, w.0) && near(g.1, w.1)),
        "{what}: {got:?}, not {want:?}"
    );
}

/// (`core/vision.md > Attacks from outside vision`): a flash of the unit hit, with no tracer, is not what shows. Player
/// 2's Peacekeeper on the high ground (tile (14, 2), level 1) shoots player 1's victim (a Lancer, SightRange 6) on
/// (9.22, 2.5), [`VICTIM_GAP`] grid units west of it, from beyond player 1's sight (5 grid units up to level 1, to the
/// shooter's edge: 5.28 − 0.19 is over 5) but within its own range (5 grid units down to level 0, to the victim's
/// edge: 5.28 − 0.375 is under 5). The shooter is revealed to player 1, drawn and selectable, until `REVEAL_TICKS`
/// after its last shot: its first, as player 2 stops it then. A revealed attacker's shots appear only from the edge
/// of the player's vision: player 1 sees that shot come out of the fog at the east edge of tile (13, 2), 0.5 / 5.28
/// of the way, though the shooter it came from shows. With the fog off, and to player 2, the shot shows whole.
/// Auto-targeting is off, so that nobody fires on their own.
#[test]
fn a_shot_from_the_fog_reveals_the_shooter_and_shows_only_from_the_fog_edge() {
    let mut app = headless(AppConfig::new(ScenarioBuilder::new(STEP).build()));
    debug(&mut app, DebugCommand::SetAutoTargeting { on: false });
    spawn_victim(&mut app, 9.22);
    shooter(&mut app, P2, 14, 2);
    app.update();
    let (target, attacker) = (ObjectId(1), ObjectId(2));
    {
        let sim = app.world().resource::<SimRes>();
        let unit = |id| sim.object(id).unwrap();
        assert!(!sim.is_visible(P1, unit(attacker)) && sim.is_visible(P2, unit(target)));
    }
    assert!(!drawn(&app, 2));
    assert_eq!(selectable(&app), [1]);
    let order = |kind| Command::Order {
        units: vec![attacker],
        kind,
        queue: false,
    };
    submit(&mut app, P2, order(OrderKind::Attack(target)));
    let ordered = tick(&app);
    while app.world().resource::<CombatEffects>().tracers.is_empty() {
        assert!(tick(&app) < ordered + 20, "player 2 never fired");
        app.update();
    }
    let shot = tick(&app);
    submit(&mut app, P2, order(OrderKind::Stop));
    {
        let world = app.world();
        let sim = world.resource::<SimRes>();
        let tracer = &world.resource::<CombatEffects>().tracers[0];
        assert_eq!((tracer.target, tracer.tick), (Some(target), shot));
        assert!(Sight::new(sim, P1, true).reveals(attacker), "revealed by the shot");
        let spans = |player, fog| {
            shot_spans(
                sim,
                &Sight::new(sim, player, fog),
                tracer,
                &space_crystals::tuning::ClientTuning::BUILTIN,
            )
        };
        assert_spans(
            &spans(P1, true),
            &[FOG_EDGE],
            "from the fog edge, not from the revealed shooter",
        );
        assert_eq!(spans(P1, false), [(0.0, 1.0)], "the fog off");
        assert_eq!(spans(P2, true), [(0.0, 1.0)], "the shooter's own");
    }
    assert!(drawn(&app, 2), "revealed");
    assert_eq!(selectable(&app), [1, 2]);

    run_until(&mut app, shot + space_crystals::tuning::feedback::BUILTIN.tracer_ticks);
    {
        let world = app.world();
        let sim = world.resource::<SimRes>();
        let mut tracers = world.resource::<CombatEffects>().tracers.iter();
        let sight = Sight::new(sim, P1, true);
        assert!(
            tracers.all(|t| shot_spans(sim, &sight, t, &space_crystals::tuning::ClientTuning::BUILTIN).is_empty()),
            "faded"
        );
    }
    run_until(&mut app, shot + REVEAL_TICKS - 1);
    assert!(drawn(&app, 2), "still revealed");
    assert_eq!(selectable(&app), [1, 2]);
    app.update();
    assert!(!drawn(&app, 2), "hidden again");
    assert_eq!(selectable(&app), [1]);
}

/// A neutral Peacekeeper on the centre of tile (`x`, `y`), in the next tick.
fn spawn_neutral(app: &mut App, x: i32, y: i32) {
    let at = SpawnAt::Point(centre(x, y));
    let kind = ObjectKind::Peacekeeper;
    let orientation = Default::default();
    debug(
        app,
        DebugCommand::Spawn {
            kind,
            owner: None,
            at,
            orientation,
        },
    );
}

/// `core/vision.md > Attacks from outside vision`. Player 2's Peacekeeper on the high ground (14, 2) shoots a neutral
/// one on (10, 2), which player 1's victim on (9.22, 2.5) sees: an attack on a neutral object reveals its attacker to
/// nobody (`sc_sim::vision::reveal`), so player 1 sees the shot come out of the fog at the east edge of tile (13, 2),
/// an eighth of the way from the shooter, which stays hidden; player 2 sees the whole shot.
#[test]
fn a_shot_from_an_attacker_not_revealed_shows_from_the_fog_edge() {
    let mut app = headless(AppConfig::new(ScenarioBuilder::new(STEP).build()));
    debug(&mut app, DebugCommand::SetAutoTargeting { on: false });
    spawn_victim(&mut app, 9.22);
    shooter(&mut app, P2, 14, 2);
    spawn_neutral(&mut app, 10, 2);
    app.update();
    let (attacker, target) = (ObjectId(2), ObjectId(3));
    {
        let sim = app.world().resource::<SimRes>();
        let unit = |id| sim.object(id).unwrap();
        assert_eq!(unit(target).owner, None);
        assert!(!sim.is_visible(P1, unit(attacker)) && sim.is_visible(P1, unit(target)));
    }
    let order = |kind| Command::Order {
        units: vec![attacker],
        kind,
        queue: false,
    };
    submit(&mut app, P2, order(OrderKind::Attack(target)));
    let ordered = tick(&app);
    while app.world().resource::<CombatEffects>().tracers.is_empty() {
        assert!(tick(&app) < ordered + 20, "player 2 never fired");
        app.update();
    }
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let tracer = &world.resource::<CombatEffects>().tracers[0];
    assert_eq!((tracer.attacker, tracer.target), (attacker, Some(target)));
    let sight = Sight::new(sim, P1, true);
    assert!(
        !sight.reveals(attacker),
        "a neutral object's attacker is revealed to nobody"
    );
    assert_eq!(
        shot_spans(sim, &sight, tracer, &space_crystals::tuning::ClientTuning::BUILTIN),
        [(0.125, 1.0)],
        "from the fog edge"
    );
    assert_eq!(
        shot_spans(
            sim,
            &Sight::new(sim, P2, true),
            tracer,
            &space_crystals::tuning::ClientTuning::BUILTIN
        ),
        [(0.0, 1.0)],
        "the shooter's own"
    );
    assert!(!drawn(&app, 2), "the shooter stays hidden");
}

/// Orders `attacker`, of `player`, to attack `target`, and runs until its shot at it takes effect: that shot.
fn shoot(app: &mut App, player: PlayerId, attacker: ObjectId, target: ObjectId) -> Tracer {
    let order = Command::Order {
        units: vec![attacker],
        kind: OrderKind::Attack(target),
        queue: false,
    };
    submit(app, player, order);
    let ordered = tick(app);
    loop {
        app.update();
        assert!(tick(app) < ordered + 60, "{attacker:?} never fired at {target:?}");
        let tracers = &app.world().resource::<CombatEffects>().tracers;
        let shot = |t: &&Tracer| t.attacker == attacker && t.target == Some(target) && t.tick > ordered;
        if let Some(tracer) = tracers.iter().find(shot) {
            return tracer.clone();
        }
    }
}

/// A revealed attacker's shots show alike at the player's own unit and at a neutral one, whoever fires them and at
/// whatever. Player 2's Peacekeeper on the high ground (14, 2) shoots player 1's victim on (9.22, 2.5), from beyond
/// player 1's sight, and is revealed to player 1: that shot shows from the fog edge, 0.5 / 5.28 of the way, not whole.
/// Then, revealed
/// still, it shoots a neutral Peacekeeper on (10, 2), which player 1 sees: that shot shows from the fog edge too, an
/// eighth of the way, as one from an attacker not revealed
/// ([`a_shot_from_an_attacker_not_revealed_shows_from_the_fog_edge`]), and whole to player 2.
#[test]
fn a_revealed_attackers_shots_show_from_the_fog_edge_at_your_unit_and_at_a_neutral() {
    let mut app = headless(AppConfig::new(ScenarioBuilder::new(STEP).build()));
    debug(&mut app, DebugCommand::SetAutoTargeting { on: false });
    spawn_victim(&mut app, 9.22);
    shooter(&mut app, P2, 14, 2);
    spawn_neutral(&mut app, 10, 2);
    app.update();
    let (own, attacker, neutral) = (ObjectId(1), ObjectId(2), ObjectId(3));
    let first = shoot(&mut app, P2, attacker, own);
    {
        let sim = app.world().resource::<SimRes>();
        let sight = Sight::new(sim, P1, true);
        assert!(sight.reveals(attacker));
        assert_spans(
            &shot_spans(sim, &sight, &first, &space_crystals::tuning::ClientTuning::BUILTIN),
            &[FOG_EDGE],
            "at player 1's own unit",
        );
    }
    let second = shoot(&mut app, P2, attacker, neutral);
    assert!(second.tick < first.tick + REVEAL_TICKS);
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let sight = Sight::new(sim, P1, true);
    assert!(sight.reveals(attacker), "revealed still");
    assert!(drawn(&app, 2), "and drawn");
    assert_eq!(
        shot_spans(sim, &sight, &second, &space_crystals::tuning::ClientTuning::BUILTIN),
        [(0.125, 1.0)],
        "at the neutral"
    );
    assert_eq!(
        shot_spans(
            sim,
            &Sight::new(sim, P2, true),
            &second,
            &space_crystals::tuning::ClientTuning::BUILTIN
        ),
        [(0.0, 1.0)],
        "the shooter's own"
    );
}

/// [`STEP`] with three rows more: 24 × 8 tiles.
const STEP_TALL: &str = "
    ........................
    ........................
    ........................
    ........................
    ........................
    ........................
    ........................
    ........................

    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
    0000000000000111111111111
";

const P3: PlayerId = PlayerId(3);

/// In a three-player game, a revealed enemy shoots a third player's unit hidden in the fog, and only the part of the
/// shot inside the player's vision is drawn. Player 2's Peacekeeper on the high ground (15, 2) shoots player 1's victim
/// on (10.22, 2.5), from beyond player 1's sight, and is revealed to player 1: player 1 sees that shot from the fog
/// edge, the east edge of tile (14, 2), 0.5 / 5.28 of the way. Then it shoots player 3's unit on the high ground, 4 su
/// south of the centre of tile (14, 6), which player 1 doesn't see: its edge lies 5.5 grid units from player 1's
/// unit, up to level 1, beyond its 5 (`core/vision.md > Visible > Objects seen by their edge`: the eye to the centre
/// 5.86 less the 0.36 of its half-size along that line). Player 1 sees the shot only over tile (14, 4), the
/// one tile of its path that player 1's unit sees (4.67 grid units), from half of the way (where the path, 260 su
/// south over its length, crosses into column 14, half a grid unit west of the shooter) to 8/13 (where it leaves row 4,
/// 160 su south of the shooter), neither where the shooter stands nor where the target does. Player 3, whose unit sees
/// the shooter, sees the whole shot.
#[test]
fn a_revealed_attackers_shot_at_a_third_players_hidden_unit_shows_only_over_your_vision() {
    let mut scenario = ScenarioBuilder::new(STEP_TALL).build();
    scenario.map.slots.push(Slot::new(TilePos::new(20, 6)));
    scenario.setup = GameSetup::default_for(&scenario.map);
    let mut app = headless(AppConfig::new(scenario));
    debug(&mut app, DebugCommand::SetAutoTargeting { on: false });
    spawn_victim(&mut app, 10.22);
    shooter(&mut app, P2, 15, 2);
    let third_at = SpawnAt::Point(centre(14, 6) + Vec2::new(0.0, 4.0));
    debug(
        &mut app,
        DebugCommand::Spawn {
            kind: VICTIM,
            owner: Some(P3),
            at: third_at,
            orientation: Default::default(),
        },
    );
    app.update();
    let (own, attacker, third) = (ObjectId(1), ObjectId(2), ObjectId(3));
    {
        let sim = app.world().resource::<SimRes>();
        assert_eq!(sim.players().len(), 3, "three players");
        let unit = |id| sim.object(id).unwrap();
        assert_eq!(unit(third).owner, Some(P3));
        assert!(!sim.is_visible(P1, unit(attacker)) && !sim.is_visible(P1, unit(third)));
    }
    let first = shoot(&mut app, P2, attacker, own);
    {
        let sim = app.world().resource::<SimRes>();
        let sight = Sight::new(sim, P1, true);
        assert_spans(
            &shot_spans(sim, &sight, &first, &space_crystals::tuning::ClientTuning::BUILTIN),
            &[FOG_EDGE],
            "at player 1's own unit",
        );
    }
    let second = shoot(&mut app, P2, attacker, third);
    assert!(second.tick < first.tick + REVEAL_TICKS);
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let sight = Sight::new(sim, P1, true);
    assert!(sight.reveals(attacker), "revealed still");
    assert!(!sim.is_visible(P1, sim.object(third).unwrap()), "the target hidden");
    let spans = shot_spans(sim, &sight, &second, &space_crystals::tuning::ClientTuning::BUILTIN);
    assert_eq!(spans, visible_spans(&sight, second.from, second.to));
    assert_eq!(spans.len(), 1, "{spans:?}");
    let (start, end) = spans[0];
    assert!(
        (start - 0.5).abs() < 1e-6 && (end - 8.0 / 13.0).abs() < 1e-6,
        "over tile (14, 4) only: {spans:?}"
    );
    assert_eq!(
        shot_spans(
            sim,
            &Sight::new(sim, P3, true),
            &second,
            &space_crystals::tuning::ClientTuning::BUILTIN
        ),
        [(0.0, 1.0)],
        "player 3 sees it all"
    );
}

/// The shooter of [`a_shot_from_the_fog_reveals_the_shooter_and_shows_only_from_the_fog_edge`] fires on until player
/// 1's Peacekeeper dies, revealed to player 1 all the while, and each of its shots, the one that kills the unit too,
/// shows to player 1 only from the fog edge.
#[test]
fn a_revealed_attackers_shots_at_your_unit_all_show_from_the_fog_edge() {
    let mut app = headless(AppConfig::new(ScenarioBuilder::new(STEP).build()));
    debug(&mut app, DebugCommand::SetAutoTargeting { on: false });
    spawn_victim(&mut app, 9.22);
    shooter(&mut app, P2, 14, 2);
    app.update();
    let (own, attacker) = (ObjectId(1), ObjectId(2));
    shoot(&mut app, P2, attacker, own);
    let mut shots = 1;
    loop {
        // A bound that is a measure: the Lancer's 80 HP and 20 Shields fall to a Peacekeeper's shots at about 2.7 a
        // shot (19 shots took 52 of them in 600 ticks), so 37 shots, at a shot every 30 ticks: about 1100 ticks, and
        // 1600 leaves room.
        assert!(tick(&app) < 1600, "the unit never died");
        app.update();
        let world = app.world();
        let sim = world.resource::<SimRes>();
        let sight = Sight::new(sim, P1, true);
        let tracers = &world.resource::<CombatEffects>().tracers;
        let Some(tracer) = tracers.iter().find(|t| t.tick == sim.tick()) else {
            continue;
        };
        shots += 1;
        assert!(sight.reveals(attacker), "shot {shots}");
        assert_spans(
            &shot_spans(sim, &sight, tracer, &space_crystals::tuning::ClientTuning::BUILTIN),
            &[FOG_EDGE],
            "shot {shots}",
        );
        if sim.object(own).is_none() {
            break;
        }
    }
    assert!(shots >= 3, "{shots} shots");
}
