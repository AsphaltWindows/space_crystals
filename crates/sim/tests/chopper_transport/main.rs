//! The Supply Chopper as a Landing carrier (`systems/mechanics/carrying.md > Landing carrier`,
//! `factions/gdo/units/supply_chopper.md > Unit Transport`; `crate::carry`), through the gate: an Enter lands it where
//! it is, four Peacekeepers board and not a fifth, and it takes off; its Load lands it beside an own unit, which walks
//! in; its targeted Unload All flies it across the map, lands it at the free spot nearest the point and lets everyone
//! out round it, those with no free spot staying aboard; one vehicle fills it; everyone aboard dies with it; each
//! carrier takes its own archetype's orders. Every test runs under the invariants of `TestSim`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent, SpawnAt,
    Tick, TilePos, Vec2,
};

mod kinds;
mod landed;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const CHOPPER: ObjectKind = ObjectKind::SupplyChopper;
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
/// `factions/gdo/units/supply_chopper.md > Cargo`: "Up to 4 infantry units".
const CAPACITY: usize = 4;
/// Where the Chopper hovers at the start.
const HOVER: Vec2 = Vec2::new(600.0, 600.0);

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Both players play the GDO on `map`, auto-targeting off, tick 1 run.
fn started(map: &str, spawn: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario = ScenarioBuilder::new(map)
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo);
    let mut t = spawn(scenario).start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

/// A flat 40 × 24 map.
fn flat() -> String {
    vec![".".repeat(40); 24].join("\n")
}

/// Player 1's Chopper (1) hovering at [`HOVER`], and `n` of player 1's `kind` units in a column west of it, the k-th
/// (from 0) at (400, 520 + 60 k), ids 2 on.
fn chopper_and(kind: ObjectKind, n: u32) -> TestSim {
    started(&flat(), |mut scenario| {
        scenario = scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y));
        for k in 0..n {
            scenario = scenario.spawn(kind, Some(P1), point(400.0, 520.0 + 60.0 * k as f32));
        }
        scenario
    })
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn object(t: &TestSim, id: ObjectId) -> &Object {
    t.sim().object(id).unwrap_or_else(|| panic!("{id:?} is on the map"))
}

fn aboard(t: &TestSim, carrier: ObjectId) -> Vec<ObjectId> {
    t.sim().passengers(carrier).iter().map(|held| held.object.id).collect()
}

fn unloaded(t: &TestSim, carrier: ObjectId) -> Vec<ObjectId> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Unloaded { unit, carrier: from } if from == carrier => Some(unit),
            _ => None,
        })
        .collect()
}

fn is_idle(t: &TestSim, id: ObjectId) -> bool {
    object(t, id).orders.as_ref().is_some_and(|orders| orders.is_idle())
}

/// Where carrier `id` is landed in the field, landing or down.
fn field_spot(t: &TestSim, id: ObjectId) -> Option<Vec2> {
    object(t, id).landing.and_then(|landing| landing.at.field())
}

/// Whether carrier `id` is in the air, risen from its spot.
fn flying(t: &TestSim, id: ObjectId) -> bool {
    let o = object(t, id);
    o.landing.is_none() && o.mover.as_ref().is_some_and(|mover| mover.rise.is_none())
}

fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}\n{}", t.ascii(None));
        t.step();
    }
}

/// `units` sent onto `carrier` in the next tick, run until all are aboard and it has taken off again.
fn board(t: &mut TestSim, units: &[ObjectId], carrier: ObjectId) {
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(units, OrderKind::Enter(carrier)));
    step_until(t, 400, "they board", |t| {
        units.iter().all(|unit| aboard(t, carrier).contains(unit))
    });
    step_until(t, 60, "it takes off", |t| flying(t, carrier));
}

/// "Select 4 Peacekeepers, right-click a hovering Chopper: it lands, they walk in and vanish one by one, it takes off.
/// A fifth Peacekeeper stays outside" (design change 0442, Verification): it lands where it hovers, in its 16 frames;
/// four board, the fifth's Enter ends, full, and it idles outside; the Chopper takes off by itself.
#[test]
fn an_enter_lands_it_where_it_is_four_board_a_fifth_stays_out_and_it_takes_off() {
    let mut t = chopper_and(PEACEKEEPER, 5);
    let chopper = id(1);
    let pks: Vec<ObjectId> = (2..7).map(id).collect();
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&pks, OrderKind::Enter(chopper)));
    step_until(&mut t, 30, "it lands", |t| field_spot(t, chopper).is_some());
    let spot = field_spot(&t, chopper).expect("in the field");
    assert!(spot.distance(HOVER) < 1.0, "where it is: {spot}");
    let landed = t.sim().tick();
    step_until(&mut t, 400, "four aboard", |t| aboard(t, chopper).len() == CAPACITY);
    assert!(t.sim().tick() >= landed + 16, "down first, in its 16 frames");
    step_until(&mut t, 200, "it takes off", |t| flying(t, chopper));
    let outside: Vec<ObjectId> = pks.iter().copied().filter(|&pk| t.sim().object(pk).is_some()).collect();
    assert_eq!(outside.len(), 1, "a fifth outside");
    step_until(&mut t, 200, "the fifth idles", |t| is_idle(t, outside[0]));
    let full = (t.events().iter()).any(|(_, e)| {
        matches!(*e, SimEvent::EnterFailed { unit, target, full: true } if unit == outside[0] && target == chopper)
    });
    assert!(full, "its Enter ended for want of room");
    assert_eq!(aboard(&t, chopper).len(), CAPACITY);
    assert!(is_idle(&t, chopper));
}

/// `systems/mechanics/carrying.md > Landing carrier`: "**Load** (optional input): it flies to the unit, lands beside
/// it, and the unit walks in", then it takes off by itself.
#[test]
fn a_load_flies_to_an_own_unit_lands_beside_it_and_the_unit_walks_in() {
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y))).spawn(PEACEKEEPER, Some(P1), point(1800.0, 1000.0))
    });
    let (chopper, pk) = (id(1), id(2));
    assert_eq!(gate(&t, order(&[chopper], OrderKind::Load(pk))), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[chopper], OrderKind::Load(pk)));
    step_until(&mut t, 400, "it lands", |t| field_spot(t, chopper).is_some());
    let spot = field_spot(&t, chopper).expect("in the field");
    let beside = spot.distance(object(&t, pk).pos);
    assert!(beside > 30.0 && beside < 120.0, "beside it, not on it: {beside}");
    step_until(&mut t, 200, "it walks in", |t| aboard(t, chopper) == [pk]);
    step_until(&mut t, 60, "it takes off", |t| flying(t, chopper));
    assert!(is_idle(&t, chopper), "the Load over");
}

/// "F, click a spot across the map: it flies there, lands, all four appear around it, it takes off" (design change
/// 0442, Verification).
#[test]
fn a_targeted_unload_all_flies_across_the_map_lands_lets_everyone_out_round_it_and_takes_off() {
    let mut t = chopper_and(PEACEKEEPER, 4);
    let chopper = id(1);
    let pks: Vec<ObjectId> = (2..6).map(id).collect();
    board(&mut t, &pks, chopper);
    let to = Vec2::new(2200.0, 1200.0);
    assert_eq!(gate(&t, order(&[chopper], OrderKind::UnloadAllAt(to))), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[chopper], OrderKind::UnloadAllAt(to)));
    step_until(&mut t, 600, "they come out", |t| aboard(t, chopper).is_empty());
    let at = object(&t, chopper).pos;
    assert!(at.distance(to) < 8.0, "landed at the point: {at}");
    let mut out = unloaded(&t, chopper);
    out.sort_unstable();
    assert_eq!(out, pks, "all four");
    for &pk in &pks {
        let d = object(&t, pk).pos.distance(at);
        assert!(d < 120.0, "{pk:?} round it: {d}");
        assert!(is_idle(&t, pk));
    }
    step_until(&mut t, 60, "it takes off", |t| flying(t, chopper));
    assert!(is_idle(&t, chopper), "the order over");
}

/// `systems/mechanics/carrying.md > Landing carrier`: "a blocked spot means the nearest free spot": a Peacekeeper of
/// its own stands on the point; it lands beside it and unloads there.
#[test]
fn an_unload_all_on_a_blocked_point_lands_at_the_nearest_free_one() {
    let blocked = Vec2::new(1600.0, 600.0);
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y)))
            .spawn(PEACEKEEPER, Some(P1), point(400.0, 600.0))
            .spawn(PEACEKEEPER, Some(P1), point(blocked.x, blocked.y))
    });
    let (chopper, rider, blocker) = (id(1), id(2), id(3));
    board(&mut t, &[rider], chopper);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[chopper], OrderKind::UnloadAllAt(blocked)));
    step_until(&mut t, 400, "it lands", |t| field_spot(t, chopper).is_some());
    let spot = field_spot(&t, chopper).expect("in the field");
    let off = spot.distance(object(&t, blocker).pos);
    assert!(off >= 30.0 + 12.0, "clear of the Peacekeeper on the point: {off}");
    assert!(spot.distance(blocked) < 160.0, "the nearest free spot: {spot}");
    step_until(&mut t, 60, "it unloads", |t| aboard(t, chopper).is_empty());
    assert_eq!(unloaded(&t, chopper), [rider]);
}

/// A pocket of open ground of two tiles, (4, 2) and (5, 2), x 256..384 and y 128..192, in cliffs, with open ground
/// east of column 9.
const POCKET: [&str; 8] = [
    "cccccccccc......",
    "cccccccccc......",
    "cccc..cccc......",
    "cccccccccc......",
    "cccccccccc......",
    "cccccccccc......",
    "cccccccccc......",
    "cccccccccc......",
];

/// `systems/mechanics/carrying.md > Unloading`: "**Crowded**: passengers with no free spot **stay aboard**": four
/// Guards
/// aboard, its Unload All into [`POCKET`]'s west tile lets out those the pocket has room for, the rest stay aboard,
/// and it takes off, the order over.
#[test]
fn a_crowded_unload_leaves_the_rest_aboard() {
    let mut t = started(&POCKET.join("\n"), |mut scenario| {
        scenario = scenario.spawn(CHOPPER, Some(P1), point(800.0, 300.0));
        for k in 0..4 {
            scenario = scenario.spawn(ObjectKind::Guard, Some(P1), point(700.0 + 60.0 * k as f32, 420.0));
        }
        scenario
    });
    let chopper = id(1);
    let guards: Vec<ObjectId> = (2..6).map(id).collect();
    board(&mut t, &guards, chopper);
    let tick = t.sim().tick() + 1;
    t.at(
        tick,
        P1,
        order(&[chopper], OrderKind::UnloadAllAt(Vec2::new(288.0, 160.0))),
    );
    step_until(&mut t, 400, "it unloads", |t| !unloaded(t, chopper).is_empty());
    let (out, still) = (unloaded(&t, chopper), aboard(&t, chopper));
    assert!(!still.is_empty(), "no free spot: aboard still ({out:?} out)");
    assert_eq!(out.len() + still.len(), guards.len());
    for &guard in &out {
        assert!(
            TilePos::containing(object(&t, guard).pos).y == 2,
            "{guard:?} in the pocket"
        );
    }
    step_until(&mut t, 60, "it takes off", |t| flying(t, chopper));
    assert!(is_idle(&t, chopper), "the order over");
    assert_eq!(aboard(&t, chopper), still);
}

/// `factions/gdo/units/supply_chopper.md > Cargo`: "A single vehicle", "any one vehicle fits": a Raptor boards and
/// fills it; a Peacekeeper's Enter after it ends, full.
#[test]
fn one_vehicle_boards_alone() {
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y)))
            .spawn(ObjectKind::Raptor, Some(P1), point(400.0, 600.0))
            .spawn(PEACEKEEPER, Some(P1), point(400.0, 800.0))
    });
    let (chopper, raptor, pk) = (id(1), id(2), id(3));
    board(&mut t, &[raptor], chopper);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Enter(chopper)));
    step_until(&mut t, 400, "the Peacekeeper's Enter ends", |t| is_idle(t, pk));
    assert_eq!(aboard(&t, chopper), [raptor], "the vehicle alone");
}

/// "Shoot it down loaded: the passengers die" (design change 0442, Verification): player 2's Raptors, which hit air,
/// shoot it down in flight with two aboard; both die with it.
#[test]
fn shot_down_while_loaded_everyone_aboard_dies() {
    let mut t = chopper_and(PEACEKEEPER, 2);
    let chopper = id(1);
    let pks = [id(2), id(3)];
    board(&mut t, &pks, chopper);
    let held = t.sim().held().map(|held| held.object.id.0);
    let first = (t.sim().objects().map(|o| o.id.0)).chain(held).max().unwrap_or(0) + 1;
    let now = t.sim().tick();
    let raptors: Vec<ObjectId> = (first..first + 4).map(id).collect();
    for k in 0..4 {
        let at = SpawnAt::Point(Vec2::new(900.0, 450.0 + 80.0 * k as f32));
        t.debug_at(
            now + 1,
            sc_sim::DebugCommand::Spawn {
                kind: ObjectKind::Raptor,
                owner: Some(P2),
                at,
                orientation: Default::default(),
            },
        );
    }
    t.at(now + 2, P2, order(&raptors, OrderKind::Attack(chopper)));
    step_until(&mut t, 900, "it is shot down", |t| t.sim().object(chopper).is_none());
    let died: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Died { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    for unit in [chopper, pks[0], pks[1]] {
        assert!(died.contains(&unit), "{unit:?} died: {died:?}");
    }
    assert!(
        pks.iter().all(|&pk| t.sim().held_unit(pk).is_none()),
        "none left aboard"
    );
}

/// Each archetype takes its own orders (`carry::unloads_at_a_point`, `carry::loads_by_order`): the Chopper's Unload
/// All is targeted and a Transport's isn't; only the Chopper takes a Load, on an own unit its hold takes; a Chopper
/// with no one aboard has nothing to unload.
#[test]
fn each_carrier_takes_its_own_archetype_s_orders() {
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y)))
            .spawn(PEACEKEEPER, Some(P1), point(400.0, 600.0))
            .spawn(ObjectKind::SubterraneanTransport, Some(P1), point(1200.0, 600.0))
            .spawn(ObjectKind::Hornet, Some(P1), point(1400.0, 600.0))
            .spawn(PEACEKEEPER, Some(P2), point(1600.0, 600.0))
    });
    let (chopper, pk, transport, hornet, theirs) = (id(1), id(2), id(3), id(4), id(5));
    let at = Vec2::new(1000.0, 1000.0);
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::UnloadAllAt(at))),
        Err(Reject::NothingInside)
    );
    assert_eq!(
        gate(&t, order(&[transport], OrderKind::UnloadAllAt(at))),
        Err(Reject::LacksAbility)
    );
    assert_eq!(
        gate(&t, order(&[transport], OrderKind::Load(pk))),
        Err(Reject::LacksAbility)
    );
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::Load(hornet))),
        Err(Reject::NotAccepted(hornet))
    );
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::Load(theirs))),
        Err(Reject::NotOwned(theirs))
    );
    board(&mut t, &[pk], chopper);
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::UnloadAll)),
        Err(Reject::LacksAbility)
    );
    assert_eq!(gate(&t, order(&[chopper], OrderKind::UnloadAllAt(at))), Ok(()));
}
