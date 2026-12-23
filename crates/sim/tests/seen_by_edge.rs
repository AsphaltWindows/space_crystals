//! Objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`): sight measures as Range does,
//! from the eye's centre to the object's edge, so a unit whose SightRange equals its Range sees what it can shoot, with
//! no spotter, though none of its target's tiles is Visible; and an object whose edge leaves every eye's sight stays
//! seen for the fog delay. `TestSim` checks the invariants after every tick, the vision's own included.

use sc_sim::testing::{ScenarioBuilder, TestSim};
const FOG_DELAY_TICKS: sc_sim::Tick = sc_sim::tuning::vision::BUILTIN.fog_delay_ticks;
use sc_sim::{
    Command, DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Shape, SimEvent, SpawnAt, Tick,
    TilePos, Vec2, VisibilityState, gu,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn object(t: &TestSim, id: u32) -> &sc_sim::Object {
    t.sim().object(ObjectId(id)).expect("exists")
}

fn is_visible(t: &TestSim, player: PlayerId, id: u32) -> bool {
    t.sim().is_visible(player, object(t, id))
}

/// `kind`'s SightRange, grid units.
fn sight(kind: ObjectKind) -> f32 {
    kind.def().sight_range
}

/// `kind`'s Range, grid units.
fn range(kind: ObjectKind) -> f32 {
    let unit = kind.def().unit.as_ref().expect("a unit");
    unit.attack.as_ref().expect("an attack").range
}

/// Half the length of `kind`'s Silhouette along its facing, space units: how far its edge lies from its centre
/// straight ahead or behind.
fn half_length(kind: ObjectKind) -> f32 {
    kind.def().silhouette().expect("a Silhouette").x / 2.0
}

/// How far object `target`'s edge lies from object `eye`'s centre, grid units (`Shape::range_to`).
fn edge(t: &TestSim, eye: u32, target: u32) -> f32 {
    Shape::of(object(t, target)).distance_to(object(t, eye).pos) / gu(1.0)
}

/// Whether one of `tiles` is Visible to `player`.
fn any_visible(t: &TestSim, player: PlayerId, tiles: &[TilePos]) -> bool {
    tiles
        .iter()
        .any(|&tile| t.sim().visibility(player, tile) == VisibilityState::Visible)
}

/// What unit `id`'s attack engages.
fn target(t: &TestSim, id: u32) -> Option<ObjectId> {
    object(t, id).attack.as_ref().unwrap().target
}

fn attack(player: PlayerId, unit: u32, target: u32) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units: vec![ObjectId(unit)],
            kind: OrderKind::Attack(ObjectId(target)),
            queue: false,
        },
    }
}

/// Steps until `attacker` hits `target` (`SimEvent::Hit`), at most `ticks` ticks, checking `each` after every tick
/// without the hit; the tick of the hit.
fn until_hit(t: &mut TestSim, attacker: u32, target: u32, ticks: Tick, mut each: impl FnMut(&TestSim)) -> Tick {
    let hit = |t: &TestSim| {
        t.events().iter().find_map(|(tick, e)| match e {
            SimEvent::Hit {
                attacker: a, target: h, ..
            } if *a == ObjectId(attacker) && *h == ObjectId(target) => Some(*tick),
            _ => None,
        })
    };
    let start = t.sim().tick();
    loop {
        if let Some(tick) = hit(t) {
            return tick;
        }
        assert!(t.sim().tick() < start + ticks, "#{attacker} never hit #{target}");
        each(t);
        t.step();
    }
}

/// A Bunker of player 2's on tiles (24, 8) to (25, 9) (`factions/gdo/structures/bunker.md`: 2 × 2): its west edge at
/// x 24 gu, its middle row at y 9 gu.
const BUNKER_TILES: [TilePos; 4] = [
    TilePos::new(24, 8),
    TilePos::new(25, 8),
    TilePos::new(24, 9),
    TilePos::new(25, 9),
];
const BUNKER_WEST_EDGE: f32 = 24.0;
const BUNKER_MIDDLE_ROW: f32 = 9.0;

fn bunker() -> (ObjectKind, Option<PlayerId>, SpawnAt) {
    (ObjectKind::Bunker, Some(P2), SpawnAt::Tile(BUNKER_TILES[0]))
}

/// Verification (a), an Attack order: a lone Demolisher, whose SightRange and Range are both 8
/// (`factions/colonists/units/demolisher.md`), stands on level ground 8 gu west of the Bunker's west edge, on its
/// middle row, with no spotter. The Bunker's nearest tile centres lie half a tile inside its edge and half a tile off
/// that row, √(8.5² + 0.5²) ≈ 8.51 gu away, so none is Visible; the Bunker is seen by its edge, and an Attack on it is
/// accepted and carried out from there.
#[test]
fn a_lone_demolisher_attacks_a_bunker_from_its_range() {
    let demolisher = ObjectKind::Demolisher;
    assert_eq!(sight(demolisher), range(demolisher));
    let at = Vec2::new(gu(BUNKER_WEST_EDGE - range(demolisher)), gu(BUNKER_MIDDLE_ROW));
    let (kind, owner, place) = bunker();
    let mut t = ScenarioBuilder::new(&flat(40, 18))
        .spawn(kind, owner, place) // 1
        .spawn(demolisher, Some(P1), SpawnAt::Point(at)) // 2
        .start();
    t.without_auto_targeting().run_until(1);
    assert_eq!(edge(&t, 2, 1), range(demolisher));
    assert!(is_visible(&t, P1, 1), "seen by its edge");
    assert!(!any_visible(&t, P1, &BUNKER_TILES));
    assert_eq!(t.sim().validate(&attack(P1, 2, 1)), Ok(()));
    t.order_at(2, P1, &[ObjectId(2)], OrderKind::Attack(ObjectId(1)), false);
    until_hit(&mut t, 2, 1, 400, |t| {
        assert!(
            !any_visible(t, P1, &BUNKER_TILES),
            "no tile of the Bunker's in tick {}",
            t.sim().tick()
        );
    });
    assert!(edge(&t, 2, 1) >= range(demolisher) - 0.01, "it fired from its Range");
    let bunker = object(&t, 1);
    assert!(bunker.hp.unwrap() < ObjectKind::Bunker.def().max_hp.unwrap());
}

/// Verification (a), an attack-move: the lone Demolisher starts 6 gu farther west, on the Bunker's middle row, and
/// attack-moves east to 3 gu short of the Bunker's west edge. It takes the Bunker as its target once its centre comes
/// within 8 gu of that edge, its Range and SightRange, and hits it from about there: no tile of the Bunker's is
/// Visible up to the hit (the nearest tile centre needs it within 8 gu of (24.5, 8.5), 7.48 gu from the edge).
#[test]
fn on_attack_move_a_lone_demolisher_attacks_the_bunker_from_its_range() {
    let demolisher = ObjectKind::Demolisher;
    let start = Vec2::new(gu(BUNKER_WEST_EDGE - range(demolisher) - 6.0), gu(BUNKER_MIDDLE_ROW));
    let destination = Vec2::new(gu(BUNKER_WEST_EDGE - 3.0), gu(BUNKER_MIDDLE_ROW));
    let (kind, owner, place) = bunker();
    let mut t = ScenarioBuilder::new(&flat(40, 18))
        .spawn(kind, owner, place) // 1
        .spawn(demolisher, Some(P1), SpawnAt::Point(start)) // 2
        .start();
    t.order_at(1, P1, &[ObjectId(2)], OrderKind::AttackMove(destination), false);
    until_hit(&mut t, 2, 1, 2000, |t| {
        assert!(
            !any_visible(t, P1, &BUNKER_TILES),
            "no tile of the Bunker's in tick {}",
            t.sim().tick()
        );
    });
    assert_eq!(target(&t, 2), Some(ObjectId(1)));
    let gap = edge(&t, 2, 1);
    assert!(
        gap <= range(demolisher) && gap > range(demolisher) - 0.5,
        "it fired from {gap} gu"
    );
}

/// Verification (b): a lone Rocketman, whose SightRange and Range are both 7 (`factions/gdo/units/rocketman.md`),
/// stands 7 gu west of the Bunker's west edge, on its middle row, auto-targeting on. The Bunker's nearest tile centres
/// are ≈ 7.52 gu away (√(7.5² + 0.5²)), none Visible: it sees the Bunker by its edge and attacks it on its own.
#[test]
fn a_lone_rocketman_sees_and_attacks_a_structure_at_its_range() {
    let rocketman = ObjectKind::Rocketman;
    assert_eq!(sight(rocketman), range(rocketman));
    let at = Vec2::new(gu(BUNKER_WEST_EDGE - range(rocketman)), gu(BUNKER_MIDDLE_ROW));
    let (kind, owner, place) = bunker();
    let mut t = ScenarioBuilder::new(&flat(40, 18))
        .spawn(kind, owner, place) // 1
        .spawn(rocketman, Some(P1), SpawnAt::Point(at)) // 2
        .start();
    t.run_until(1);
    assert!(is_visible(&t, P1, 1), "seen by its edge");
    until_hit(&mut t, 2, 1, 400, |t| {
        assert!(
            !any_visible(t, P1, &BUNKER_TILES),
            "no tile of the Bunker's in tick {}",
            t.sim().tick()
        );
    });
    assert_eq!(target(&t, 2), Some(ObjectId(1)));
    assert_eq!(object(&t, 2).pos, at, "from where it stands");
}

/// The Rocketman of (c) and (d): on a tile's west edge, x 10 gu, row 5.
fn rocketman_at() -> Vec2 {
    Vec2::new(gu(10.0), gu(5.5))
}

/// Where an enemy Peacekeeper stands whose west edge lies `edge` gu east of `eye`'s centre (its half length along the
/// row, its Silhouette facing east, `factions/gdo/units/peacekeeper.md`).
fn peacekeeper_east_of(eye: Vec2, edge: f32) -> Vec2 {
    eye + Vec2::new(gu(edge) + half_length(ObjectKind::Peacekeeper), 0.0)
}

/// Verification (c): the Rocketman fires at an enemy Peacekeeper whose west edge lies 7 gu east, its full Range. The
/// Peacekeeper stands on tile (17, 5), whose centre lies 7.5 gu from the Rocketman: never Visible. Its missile hits.
/// Auto-targeting is off, so that the Peacekeeper stays where it is.
#[test]
fn a_rocketman_hits_a_peacekeeper_at_its_full_range() {
    let rocketman = ObjectKind::Rocketman;
    let at = rocketman_at();
    let pk = peacekeeper_east_of(at, range(rocketman));
    let pk_tile = TilePos::containing(pk);
    assert_eq!(pk_tile, TilePos::new(17, 5));
    let mut t = ScenarioBuilder::new(&flat(30, 12))
        .spawn(rocketman, Some(P1), SpawnAt::Point(at)) // 1
        .spawn(ObjectKind::Peacekeeper, Some(P2), SpawnAt::Point(pk)) // 2
        .start();
    t.without_auto_targeting().run_until(1);
    assert!((edge(&t, 1, 2) - range(rocketman)).abs() < 1e-3);
    assert!(is_visible(&t, P1, 2), "seen by its edge");
    assert_eq!(t.sim().validate(&attack(P1, 1, 2)), Ok(()));
    t.order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
    until_hit(&mut t, 1, 2, 400, |t| {
        assert!(!any_visible(t, P1, &[pk_tile]), "its tile in tick {}", t.sim().tick());
    });
    assert!(!any_visible(&t, P1, &[pk_tile]));
    assert_eq!(object(&t, 1).pos, at, "from where it stands");
    assert!(object(&t, 2).hp.unwrap() < ObjectKind::Peacekeeper.def().max_hp.unwrap());
}

/// Verification (d): the Rocketman attacks the Peacekeeper of (c), which is moved back and forth across the edge of
/// its sight: its west edge 16 su inside the Rocketman's 7 gu for 3 ticks, then 16 su beyond for 3 (fewer than
/// `FOG_DELAY_TICKS`), four times, each place taken from where the Rocketman stands then (it closes in while its
/// target is out of range). The Peacekeeper stays seen and targeted with no gap. Then it is moved 2 gu beyond: it is
/// seen to the end of the `FOG_DELAY_TICKS`-th tick after the last whose end found its edge within 7 gu, and no
/// longer from the next, which ends the attack.
#[test]
fn back_and_forth_across_the_edge_it_stays_seen_then_drops_out_after_the_fog_delay() {
    let rocketman = ObjectKind::Rocketman;
    let sight = sight(rocketman);
    let mut t = ScenarioBuilder::new(&flat(40, 12))
        .spawn(rocketman, Some(P1), SpawnAt::Point(rocketman_at())) // 1
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P2),
            SpawnAt::Point(peacekeeper_east_of(rocketman_at(), sight - 16.0 / gu(1.0))),
        ) // 2
        .start();
    t.without_auto_targeting().run_until(1);
    t.order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
    t.run_until(2);
    let mut last_reached = t.sim().tick();
    let move_to = |t: &mut TestSim, edge: f32| {
        let pos = peacekeeper_east_of(object(t, 1).pos, edge);
        let tick = t.sim().tick() + 1;
        t.debug_at(tick, DebugCommand::SetPosition { id: ObjectId(2), pos });
    };
    let out = sight + 16.0 / gu(1.0);
    let inside = sight - 16.0 / gu(1.0);
    for _ in 0..4 {
        for edge_at in [out, inside] {
            move_to(&mut t, edge_at);
            for _ in 0..3 {
                t.step();
                let tick = t.sim().tick();
                if edge(&t, 1, 2) <= sight {
                    last_reached = tick;
                }
                assert!(is_visible(&t, P1, 2), "seen in tick {tick}");
                assert_eq!(target(&t, 1), Some(ObjectId(2)), "targeted in tick {tick}");
            }
        }
    }
    move_to(&mut t, sight + 2.0);
    loop {
        t.step();
        let tick = t.sim().tick();
        assert!(tick < last_reached + 4 * FOG_DELAY_TICKS, "never dropped out");
        if edge(&t, 1, 2) <= sight {
            last_reached = tick;
        }
        let seen = tick - last_reached <= FOG_DELAY_TICKS;
        assert_eq!(
            is_visible(&t, P1, 2),
            seen,
            "in tick {tick}, {} after its edge left",
            tick - last_reached
        );
        if !seen {
            break;
        }
        assert_eq!(target(&t, 1), Some(ObjectId(2)), "targeted in tick {tick}");
    }
    t.step();
    assert_eq!(target(&t, 1), None, "the attack ends with its target out of sight");
}
