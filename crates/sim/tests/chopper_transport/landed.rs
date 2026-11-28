//! A Chopper landed in the field blocks ground units (`systems/mechanics/aircraft_landing.md > Landed aircraft (every
//! archetype)`: "Blocks ground units while landed"; `sc_sim::landing::blocks_ground`), and an Enter interrupts a busy
//! Landing carrier (`systems/mechanics/carrying.md > Landing carrier`).

use sc_sim::{Shape, SpawnSettings, Target, landing};

use super::*;

/// The Chopper (1) down in the field where it hovered, landed for Peacekeeper 2's Enter, which then walks back to
/// where it started, so that the Chopper stays down.
fn land_it(t: &mut TestSim, chopper: ObjectId, pk: ObjectId) -> Vec2 {
    let home = object(t, pk).pos;
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Enter(chopper)));
    step_until(t, 200, "it lands", |t| field_spot(t, chopper).is_some());
    // While it lands, ground units pass under it.
    while !landing::down(object(t, chopper)) {
        assert!(
            !landing::blocks_ground(object(t, chopper)),
            "landing, it blocks nothing"
        );
        t.step();
    }
    assert!(
        landing::blocks_ground(object(t, chopper)),
        "down in the field, it blocks"
    );
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Move(Target::Point(home))));
    t.run_until(tick + 1);
    object(t, chopper).pos
}

fn overlaps(t: &TestSim, a: ObjectId, b: ObjectId) -> bool {
    Shape::of(object(t, a)).overlaps(&Shape::of(object(t, b)))
}

/// 0495's Verification: infantry ordered through a Chopper landed in the open walk round it; told to Enter, they board
/// from its edge; once it has taken off, units cross its former spot.
#[test]
fn infantry_walk_round_a_landed_chopper_board_it_from_its_edge_and_cross_its_spot_once_it_is_gone() {
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y)))
            .spawn(PEACEKEEPER, Some(P1), point(400.0, 520.0))
            .spawn(PEACEKEEPER, Some(P1), point(HOVER.x, 300.0))
    });
    let (chopper, pk, walker) = (id(1), id(2), id(3));
    let spot = land_it(&mut t, chopper, pk);
    let goal = Vec2::new(spot.x, 900.0);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[walker], OrderKind::Move(Target::Point(goal))));
    step_until(&mut t, 600, "it walks round the Chopper", |t| {
        assert!(
            !overlaps(t, walker, chopper),
            "it never walks through it\n{}",
            t.ascii(None)
        );
        object(t, walker).pos.distance(goal) < 1.0
    });
    assert_eq!(object(&t, chopper).pos, spot, "the Chopper never moved");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[walker], OrderKind::Enter(chopper)));
    let mut last = Shape::of(object(&t, walker));
    let end = t.sim().tick() + 400;
    while !aboard(&t, chopper).contains(&walker) {
        assert!(t.sim().tick() < end, "it boards\n{}", t.ascii(None));
        assert!(
            !overlaps(&t, walker, chopper),
            "it stops at the edge\n{}",
            t.ascii(None)
        );
        last = Shape::of(object(&t, walker));
        t.step();
    }
    let gap = last.gap(&Shape::of(object(&t, chopper)));
    assert!((0.0..8.0).contains(&gap), "it boarded from the edge, {gap} su off it");
    step_until(&mut t, 60, "it takes off", |t| flying(t, chopper));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Move(Target::Point(spot))));
    step_until(&mut t, 400, "a unit crosses its former spot", |t| {
        object(t, pk).pos.distance(spot) < 1.0
    });
}

/// A Chopper landed in a narrow pass blocks it, as a standing ground unit would, and doesn't step aside for an own
/// unit that asks it to; once it has taken off, the unit goes through.
#[test]
fn a_chopper_landed_in_a_narrow_pass_blocks_it_and_never_steps_aside() {
    let (chopper_half, pk_half) = (CHOPPER.def().half_extents(), PEACEKEEPER.def().half_extents());
    let (chopper_half, pk_half) = (chopper_half.expect("a Silhouette"), pk_half.expect("a Silhouette"));
    // A wall across the map, rows 11 and 12, with a pass just wider than the Chopper, from column 18.
    let tiles = ((2.0 * chopper_half.x + 1.0) / SU).ceil() as usize;
    assert!(
        tiles as f32 * SU - 2.0 * chopper_half.x < 2.0 * pk_half.x,
        "no room beside it"
    );
    let wall = format!("{}{}{}", "M".repeat(18), ".".repeat(tiles), "M".repeat(22 - tiles));
    let rows: Vec<String> = (0..24)
        .map(|y| {
            if y == 11 || y == 12 {
                wall.clone()
            } else {
                ".".repeat(40)
            }
        })
        .collect();
    let centre = Vec2::new(18.0 * SU + tiles as f32 * SU / 2.0, 12.0 * SU);
    let mut t = started(&rows.join("\n"), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(centre.x, centre.y)))
            .spawn(PEACEKEEPER, Some(P1), point(centre.x, 400.0))
            .spawn(PEACEKEEPER, Some(P1), point(centre.x, 300.0))
    });
    let (chopper, pk, walker) = (id(1), id(2), id(3));
    let spot = land_it(&mut t, chopper, pk);
    assert!(
        (spot.x - chopper_half.x >= 18.0 * SU) && (spot.y - centre.y).abs() < SU,
        "down in the pass: {spot}"
    );
    let goal = Vec2::new(centre.x, 1300.0);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[walker], OrderKind::Move(Target::Point(goal))));
    for _ in 0..600 {
        t.step();
        let (o, c) = (object(&t, walker), object(&t, chopper));
        assert!(o.pos.y < c.pos.y, "it never gets through\n{}", t.ascii(None));
        assert_eq!(c.pos, spot, "the Chopper never moves");
        assert!(
            c.mover.as_ref().is_some_and(|mover| mover.sidestep.is_none()),
            "nor steps aside"
        );
    }
    let tick = t.sim().tick() + 1;
    t.at(
        tick,
        P1,
        order(&[chopper], OrderKind::Move(Target::Point(Vec2::new(centre.x, 300.0)))),
    );
    t.at(tick + 1, P1, order(&[walker], OrderKind::Move(Target::Point(goal))));
    step_until(&mut t, 900, "once it is gone, it goes through", |t| {
        object(t, walker).pos.distance(goal) < 1.0
    });
}

const SU: f32 = 64.0;

/// 0496's Verification: a Chopper busy with its own order, infantry right-clicked onto it mid-flight: it stops, lands
/// at the nearest free spot, takes them aboard, and doesn't take up its order again.
fn interrupted(busy: OrderKind, settings: Option<SpawnSettings>) {
    let mut t = started(&flat(), |scenario| {
        let scenario = (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y))).spawn(
            PEACEKEEPER,
            Some(P1),
            point(400.0, 520.0),
        );
        match settings {
            Some(settings) => scenario.spawn_with(settings, SpawnAt::Tile(TilePos::new(35, 9))),
            None => scenario,
        }
    });
    let (chopper, pk) = (id(1), id(2));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[chopper], busy));
    t.run_until(tick + 30);
    let flown = object(&t, chopper).pos;
    assert!(flown.x > HOVER.x + 10.0, "it is on its way");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Enter(chopper)));
    step_until(&mut t, 200, "it lands", |t| field_spot(t, chopper).is_some());
    let spot = field_spot(&t, chopper).expect("landed in the field");
    assert!(
        spot.distance(flown) < 4.0 * SU,
        "it landed where it was, at {spot}, not {flown}"
    );
    assert!(is_idle(&t, chopper), "its orders are dropped");
    step_until(&mut t, 400, "it takes the Peacekeeper aboard", |t| {
        aboard(t, chopper).contains(&pk)
    });
    step_until(&mut t, 60, "it takes off", |t| flying(t, chopper));
    t.run_until(t.sim().tick() + 200);
    assert!(is_idle(&t, chopper), "it doesn't take its order up again");
    assert!(object(&t, chopper).pos.distance(spot) < SU, "it stays where it landed");
}

#[test]
fn an_enter_interrupts_a_long_move_it_lands_takes_them_aboard_and_does_not_go_on() {
    interrupted(OrderKind::Move(Target::Point(Vec2::new(2400.0, 600.0))), None);
}

#[test]
fn an_enter_interrupts_a_supply_run_it_lands_takes_them_aboard_and_does_not_go_on() {
    let station = SpawnSettings::SupplyDeliveryStation {
        starting_supplies: 4,
        delivery_size: 4,
        delivery_interval: 960,
    };
    interrupted(OrderKind::PickUpSupplies(id(3)), Some(station));
}
