//! Burrow and Surface (`factions/syndicate/units/subterranean_transport.md > Burrow (ability)`, `> Surface
//! (ability)`), the vehicle deploy pair, and the underground layer between them (`sc_sim::underground`): hidden from
//! the enemy, passing through everything, and Surface's check on the tile.

use super::*;

/// `> Placeholder stats`: Burrow and Surface take 2 s each.
pub(super) const FRAMES: Tick = secs(2.0);

pub(super) fn burrow() -> OrderKind {
    OrderKind::VehicleDeploy { into: BURROWED }
}

pub(super) fn surface() -> OrderKind {
    OrderKind::VehicleDeploy { into: TRANSPORT }
}

/// Gives player 1's `command` in the next tick, which runs; the gate takes it. That tick.
pub(super) fn give(t: &mut TestSim, command: Command) -> Tick {
    assert_eq!(gate(t, P1, command.clone()), Ok(()), "{command:?}");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.step();
    tick
}

fn kind(t: &TestSim, n: u32) -> ObjectKind {
    object(t, id(n)).kind
}

/// Whether `player` neither sees object `n` nor keeps a record of it.
fn unknown_to(t: &TestSim, player: PlayerId, n: u32) -> bool {
    let vision = t.sim().vision().player(player).expect("in the game");
    !t.sim().is_visible(player, object(t, id(n))) && vision.record(id(n)).is_none() && {
        vision.remembered_record(id(n)).is_none()
    }
}

/// The orders of unit `n` dropped so far.
pub(super) fn dropped(t: &TestSim, n: u32) -> Vec<OrderKind> {
    let drop = |(_, e): &(Tick, SimEvent)| match *e {
        SimEvent::OrderDropped { unit, order } if unit == id(n) => Some(order),
        _ => None,
    };
    t.events().iter().filter_map(drop).collect()
}

/// Burrow takes 48 frames, a Stop given meanwhile held and the burrowing going on; then player 2 neither sees nor
/// records the Transport (1), and player 1 sees it. Player 2's Peacekeeper (2) can't be ordered to attack it, but its
/// Grenadier's (3) Attack Ground on it hurts it.
#[test]
fn burrowed_it_is_hidden_from_the_enemy_and_only_a_blast_hurts_it() {
    let mut t = started(
        field()
            .spawn(TRANSPORT, Some(P1), point(600.0, 600.0))
            .spawn(ObjectKind::Peacekeeper, Some(P2), point(800.0, 600.0))
            .spawn(ObjectKind::Grenadier, Some(P2), point(600.0, 780.0)),
    );
    assert!(t.sim().is_visible(P2, object(&t, id(1))), "seen above ground");
    let given = give(&mut t, order(&[id(1)], burrow()));
    t.run(20);
    give(&mut t, order(&[id(1)], OrderKind::Stop));
    t.run_until(given + FRAMES - 1);
    assert_eq!(kind(&t, 1), TRANSPORT, "the frames are not done");
    t.step();
    assert_eq!(kind(&t, 1), BURROWED, "a Stop doesn't cancel it");
    t.run(10);
    assert!(unknown_to(&t, P2, 1), "hidden from the enemy");
    assert!(t.sim().is_visible(P1, object(&t, id(1))), "its owner sees it");
    let attack = order(&[id(2)], OrderKind::Attack(id(1)));
    assert!(gate(&t, P2, attack).is_err(), "not a target");
    let at = object(&t, id(1)).pos;
    let blast = order(&[id(3)], OrderKind::AttackGround(at));
    assert_eq!(gate(&t, P2, blast.clone()), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P2, blast);
    // Till the first blast that lands: its box, 128 × 88, takes so much of each that a few more destroy it.
    step_until(&mut t, 400, "a blast hurts it", |t| object(t, id(1)).hp < Some(MAX_HP));
    assert!(unknown_to(&t, P2, 1), "and it stays hidden");
}

/// A 60 × 24 map whose column of cliffs at x 30 no ground path crosses; player 2 plays the Syndicate.
fn walled() -> ScenarioBuilder {
    let row = format!("{}c{}", ".".repeat(30), ".".repeat(29));
    ScenarioBuilder::new(&vec![row; 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
}

/// Underground, the Transport (1) drives east along row 9 under player 2's Vehicle Assembly (2), through player 2's
/// Hideout (3) and its own burrowed Transport (4), and under the column of cliffs, to the far side, which no ground
/// path reaches; its own Transport isn't pushed.
#[test]
fn underground_it_drives_under_buildings_and_cliffs_and_through_expansions_and_its_own() {
    let mut t = started(
        walled()
            .spawn(BURROWED, Some(P1), point(200.0, 608.0))
            .spawn(ObjectKind::VehicleAssembly, Some(P2), tile(10, 8))
            .spawn(ObjectKind::Hideout, Some(P2), tile(22, 9))
            .spawn(BURROWED, Some(P1), point(1700.0, 608.0)),
    );
    let parked = object(&t, id(4)).pos;
    let goal = Vec2::new(2600.0, 608.0);
    give(&mut t, order(&[id(1)], OrderKind::Move(Target::Point(goal))));
    let mut lowest = f32::MAX;
    for _ in 0..1800 {
        t.step();
        lowest = lowest.min((object(&t, id(1)).pos.y - 608.0).abs());
        if object(&t, id(1)).pos.distance(goal) < 8.0 {
            break;
        }
    }
    let pos = object(&t, id(1)).pos;
    assert!(pos.distance(goal) < 8.0, "it got there: {pos}");
    assert!(lowest < 8.0, "straight along the row");
    assert_eq!(object(&t, id(4)).pos, parked, "nothing pushes its own");
    assert_eq!(kind(&t, 1), BURROWED);
}

/// A burrowed Transport (1) of player 1 at (`x`, `y`) on `map` with `more` after it; player 2 plays the GDO.
pub(super) fn burrowed_on(map: &str, x: f32, y: f32, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario = ScenarioBuilder::new(map)
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(BURROWED, Some(P1), point(x, y));
    started(more(scenario))
}

/// Surface is refused where its Silhouette would lie, one length ahead of it (`> Burrowing and surfacing drive it
/// forward one length`), on a building, on Rugged ground or over a unit standing there, and it stays underground; a
/// Surface Shift-queued after a move to a building is dropped there as it starts, the Transport staying underground
/// where it stopped.
#[test]
fn surface_is_refused_over_a_building_rugged_ground_and_a_unit() {
    let flat = flat(40, 24);
    let mut t = burrowed_on(&flat, 736.0, 608.0, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), tile(10, 8))
    });
    assert_eq!(
        gate(&t, P1, order(&[id(1)], surface())),
        Err(Reject::Blocked),
        "on a building"
    );
    let mut rugged = vec![".".repeat(40); 24];
    rugged[9] = format!("{}rrr{}", ".".repeat(10), ".".repeat(27));
    let r = burrowed_on(&rugged.join("\n"), 736.0, 608.0, |b| b);
    assert_eq!(
        gate(&r, P1, order(&[id(1)], surface())),
        Err(Reject::Blocked),
        "on Rugged ground"
    );
    let g = burrowed_on(&flat, 736.0, 608.0, |b| b.spawn(GUARD, Some(P2), point(880.0, 608.0)));
    assert_eq!(
        gate(&g, P1, order(&[id(1)], surface())),
        Err(Reject::Occupied(id(2))),
        "over a unit"
    );
    // Shift-queued behind a move onto the Factory: dropped as it starts.
    let under = Vec2::new(736.0, 560.0);
    let mut away = burrowed_on(&flat, 200.0, 560.0, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), tile(10, 8))
    });
    give(&mut away, order(&[id(1)], OrderKind::Move(Target::Point(under))));
    give(&mut away, queued(&[id(1)], surface()));
    away.run(800);
    assert_eq!(dropped(&away, 1), [surface()], "dropped");
    assert_eq!(kind(&away, 1), BURROWED, "it stays underground");
    assert!(object(&away, id(1)).pos.distance(under) < 8.0, "where it stopped");
    t.run(FRAMES + 10);
    assert_eq!(kind(&t, 1), BURROWED);
}

/// Surface is allowed over an expansion, its own Hideout (2), and on a plateau ringed by cliffs that no ground path
/// reaches, driven in underground; surfaced, it is a ground unit again, which crushes, collides and carries: a Guard
/// boards it.
#[test]
fn it_surfaces_over_an_expansion_and_on_a_plateau_as_a_ground_unit() {
    let mut t = burrowed_on(&flat(40, 24), 736.0, 608.0, |b| {
        b.spawn(ObjectKind::Hideout, Some(P1), tile(11, 9))
    });
    let given = give(&mut t, order(&[id(1)], surface()));
    t.run_until(given + FRAMES - 1);
    assert_eq!(kind(&t, 1), BURROWED);
    t.step();
    assert_eq!(kind(&t, 1), TRANSPORT, "over its Hideout");
    // A plateau, tiles (20, 8) to (26, 14), behind a ring of cliffs.
    let mut rows = vec![".".repeat(40); 24];
    for (y, row) in rows.iter_mut().enumerate().take(16).skip(6) {
        let inner = if (7..15).contains(&y) {
            format!("c{}c", ".".repeat(7))
        } else {
            "c".repeat(9)
        };
        *row = format!("{}{inner}{}", ".".repeat(19), ".".repeat(12));
    }
    let mut p = burrowed_on(&rows.join("\n"), 600.0, 736.0, |b| {
        b.spawn(GUARD, Some(P1), point(600.0, 300.0))
    });
    // Driven east to one length short of it, it comes up one length ahead, on it.
    let top = Vec2::new(1500.0, 736.0);
    let short = top - Vec2::new(2.0 * HALF.x, 0.0);
    give(&mut p, order(&[id(1)], OrderKind::Move(Target::Point(short))));
    give(&mut p, queued(&[id(1)], surface()));
    p.run(800 + FRAMES);
    assert_eq!(kind(&p, 1), TRANSPORT, "on the plateau");
    assert!(object(&p, id(1)).pos.distance(top) < 8.0);
    let unit = object(&p, id(1)).def().unit.as_ref().expect("a unit");
    assert_eq!(unit.domain(), sc_sim::defs::Domain::Ground, "collides as a ground unit");
    assert!(unit.crushes(), "and crushes");
    // A Guard of its own boards it where it stands next to it: put it there.
    let mut g = burrowed_on(&flat(40, 24), 736.0, 608.0, |b| {
        b.spawn(GUARD, Some(P1), point(600.0, 608.0))
    });
    let given = give(&mut g, order(&[id(1)], surface()));
    g.run_until(given + FRAMES);
    assert_eq!(kind(&g, 1), TRANSPORT);
    give(&mut g, order(&[id(2)], OrderKind::Enter(id(1))));
    g.run(300);
    assert_eq!(g.sim().passengers(id(1)).len(), 1, "it carries");
}
