//! Blight Payload (`factions/cults/structures/grease_pit.md > Research`): the Hand of Heaven's second missile
//! (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`) and the patch it lays
//! (`systems/mechanics/blight.md`). The arithmetic of the patch and its timer is the unit tests' (`blight::tests`).

use super::*;
use sc_sim::blight::Payload;
use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Ability, Sim, Target};

const HAND: ObjectKind = ObjectKind::HandOfHeaven;
const MILITANT: ObjectKind = ObjectKind::Militant;
const BLIGHT: Tech = Tech::BlightPayload;

/// Where the Hand of Heaven stands in [`field`], su.
const HAND_AT: Vec2 = Vec2::new(400.0, 708.0);
/// Where the Hand's target stands, su: the centre of a cell (8 su, world-aligned), 404 su (6.3 grid units) from the
/// Hand, inside its range and its sight, outside its minimum range.
const TARGET_AT: Vec2 = Vec2::new(804.0, 708.0);

/// A Storage each in a corner of a 40 × 22 map (1, 2), and the Hand of Heaven (3) of player 1.
fn field() -> (TestSim, ObjectId) {
    field_with(|scenario| scenario)
}

/// [`field`] with `extra` objects added to its scenario.
fn field_with(extra: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> (TestSim, ObjectId) {
    let mut t = started(extra(
        cults(&flat(40, 22))
            .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
            .spawn(ObjectKind::Storage, Some(P2), tile(36, 18)),
    ));
    let hand = spawn(&mut t, HAND, P1, at(HAND_AT));
    (t, hand)
}

/// [`field`], Blight Payload granted to player 1.
fn researched() -> (TestSim, ObjectId) {
    researched_with(|scenario| scenario)
}

/// [`researched`] with `extra` objects added to its scenario.
fn researched_with(extra: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> (TestSim, ObjectId) {
    let (mut t, hand) = field_with(extra);
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, BLIGHT);
    run_checked(&mut t, now);
    (t, hand)
}

fn at(p: Vec2) -> SpawnAt {
    SpawnAt::Point(p)
}

fn payload_command(units: &[ObjectId], blight: bool) -> Command {
    Command::Ability {
        units: units.to_vec(),
        ability: Ability::Payload { blight },
    }
}

/// Player 1's `command` in the next tick, which runs.
fn give(t: &mut TestSim, command: Command) {
    let now = t.sim().tick() + 1;
    t.at(now, P1, command);
    run_checked(t, now);
}

fn toggle(t: &mut TestSim, hand: ObjectId, blight: bool) {
    give(t, payload_command(&[hand], blight));
}

fn attack(unit: ObjectId, target: ObjectId) -> Command {
    Command::Order {
        units: vec![unit],
        kind: OrderKind::Attack(target),
        queue: false,
    }
}

fn payload_of(t: &TestSim, hand: ObjectId) -> Payload {
    t.sim().object(hand).expect("the Hand").payload
}

/// The missiles `hand` has launched so far, as `(where it lands, the tick it lands)`.
fn launched(t: &TestSim, hand: ObjectId) -> Vec<(Vec2, Tick)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter, to, lands_at, ..
            } if shooter == hand => Some((to, lands_at)),
            _ => None,
        })
        .collect()
}

/// Runs until `hand` has launched `n` missiles in all, at most 800 ticks more: the last one's landing point and tick.
fn until_launched(t: &mut TestSim, hand: ObjectId, n: usize) -> (Vec2, Tick) {
    let limit = t.sim().tick() + 800;
    while launched(t, hand).len() < n {
        assert!(
            t.sim().tick() < limit,
            "the Hand launched {} of {n} missiles",
            launched(t, hand).len()
        );
        step_checked(t);
    }
    launched(t, hand)[n - 1]
}

/// The blasts so far.
fn blasts(t: &TestSim) -> usize {
    (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::Blast { .. }))
        .count()
}

/// Before the research the toggle to Blight is refused (`factions/cults/structures/grease_pit.md > Research`) and the
/// one back to Smite is allowed; after it the Hand switches, and its orders stay
/// (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
#[test]
fn the_toggle_is_refused_before_the_research_and_keeps_orders_after() {
    let (mut t, hand) = field();
    assert_eq!(payload_of(&t, hand), Payload::Smite);
    let to_blight = payload_command(&[hand], true);
    assert_eq!(validate(&t, to_blight.clone()), Err(Reject::RequiresTech(BLIGHT)));
    assert_eq!(validate(&t, payload_command(&[hand], false)), Ok(()));
    give(&mut t, to_blight.clone());
    assert_eq!(payload_of(&t, hand), Payload::Smite, "refused: still Smite");

    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, BLIGHT);
    let go = Command::Order {
        units: vec![hand],
        kind: OrderKind::Move(Target::Point(HAND_AT + Vec2::new(0.0, 300.0))),
        queue: false,
    };
    t.at(now, P1, go);
    run_checked(&mut t, now);
    let current = |t: &TestSim| {
        let orders = t.sim().object(hand).unwrap().orders.clone().expect("orders");
        orders.current.as_ref().map(|c| c.order.kind)
    };
    let before = current(&t);
    assert!(matches!(before, Some(OrderKind::Move(_))), "{before:?}");

    assert_eq!(validate(&t, to_blight.clone()), Ok(()));
    give(&mut t, to_blight);
    assert_eq!(payload_of(&t, hand), Payload::Blight);
    assert_eq!(current(&t), before, "the order stays");
    toggle(&mut t, hand, false);
    assert_eq!(payload_of(&t, hand), Payload::Smite, "and back");
    assert_eq!(current(&t), before, "the order stays");
}

/// After the switch the Hand's next missile lays a patch where it lands and hits nothing
/// (`systems/mechanics/blight.md > The patch`): the Militant at the landing point loses nothing at once, no `Hit` or
/// `Blast` comes of it, and the patch is the cells of a circle of 96 su round the landing point, its own radius
/// (`BlightDef::radius`), twice the missile's AoERadius of 48 su.
#[test]
fn a_blight_missile_lays_a_patch_and_hits_nothing() {
    let (mut t, hand) = researched();
    let target = spawn(&mut t, MILITANT, P2, at(TARGET_AT));
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, target));
    let (to, lands_at) = until_launched(&mut t, hand, 1);
    run_checked(&mut t, lands_at - 1);
    assert!(t.sim().blights().is_empty(), "no patch the tick before");
    let hp = t.sim().object(target).unwrap().hp.unwrap();
    run_checked(&mut t, lands_at);
    let hp_after = t.sim().object(target).unwrap().hp.unwrap();
    assert_eq!(hp, hp_after, "no poison yet: {hp} to {hp_after}");
    assert_eq!(hits_on(&t, target), [], "no hit");
    assert_eq!(blasts(&t), 0, "no blast");
    let patches = &t.sim().blights().patches;
    assert_eq!(patches.len(), 1);
    let cells: Vec<Vec2> = patches[0].cells().collect();
    let centre = cells.iter().fold(Vec2::ZERO, |a, c| a + *c) / cells.len() as f32;
    assert!(centre.distance(to) < 8.0, "centred on {to}: {centre}");
    assert!(cells.iter().all(|c| c.distance(to) <= 96.0), "within 96 su");
    assert!(
        cells.iter().any(|c| c.distance(to) > 90.0),
        "out to 96 su, not the blast's 48"
    );
    let aoe = HAND.def().unit.as_ref().and_then(|u| u.attack).map(|a| a.target_type);
    let blast = sc_sim::defs::TargetType::AoE {
        radius: 0.75,
        blast: sc_sim::defs::BlastDomain::Attack,
    };
    assert_eq!(aoe, Some(blast), "a blast of 48 su");
    let expected = std::f32::consts::PI * 12.0 * 12.0;
    assert!(
        (cells.len() as f32 - expected).abs() < 40.0,
        "about {expected} cells: {}",
        cells.len()
    );
}

/// A missile keeps the payload it launched with (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and
/// Blight`): a Smite missile in flight when the toggle is pressed lands with its blast and no patch; the next
/// missile launched lays one.
#[test]
fn a_missile_in_flight_keeps_its_payload() {
    let (mut t, hand) = researched();
    let target = spawn(&mut t, MILITANT, P2, at(TARGET_AT));
    give(&mut t, attack(hand, target));
    let (_, lands_at) = until_launched(&mut t, hand, 1);
    assert!(t.sim().tick() < lands_at - 1, "still in flight");
    toggle(&mut t, hand, true);
    run_checked(&mut t, lands_at);
    assert_eq!(blasts(&t), 1, "the first lands with its blast");
    assert!(!hits_on(&t, target).is_empty(), "and its hit");
    assert!(t.sim().blights().is_empty(), "no patch");
    let (_, second) = until_launched(&mut t, hand, 2);
    run_checked(&mut t, second);
    assert_eq!(blasts(&t), 1, "the second blasts nothing");
    assert_eq!(t.sim().blights().patches.len(), 1, "it lays a patch");
}

/// [`researched`] with the Blight payload switched on and a player 2 `kind` at `TARGET_AT`, which the Hand fires at:
/// the hand, the target and the tick the missile lands in, which has not run yet.
fn aimed(kind: ObjectKind) -> (TestSim, ObjectId, ObjectId, Tick) {
    let (mut t, hand) = researched();
    let target = spawn(&mut t, kind, P2, at(TARGET_AT));
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, target));
    let (_, lands_at) = until_launched(&mut t, hand, 1);
    (t, hand, target, lands_at)
}

fn hp_of(t: &TestSim, o: ObjectId) -> f32 {
    t.sim().object(o).unwrap().hp.unwrap()
}

/// The ticks `o`'s blight timer has left.
fn timer(t: &TestSim, o: ObjectId) -> f32 {
    t.sim().object(o).unwrap().blight.map_or(0.0, |b| b.ticks())
}

/// Runs until `o`'s timer is out, at most 2000 ticks more: the HP it lost meanwhile.
fn lost_until_clean(t: &mut TestSim, o: ObjectId) -> f32 {
    let (limit, hp) = (t.sim().tick() + 2000, hp_of(t, o));
    while timer(t, o) > 0.0 {
        assert!(t.sim().tick() < limit, "{o:?} poisoned for 2000 ticks");
        step_checked(t);
    }
    hp - hp_of(t, o)
}

/// A Militant in the circle at the landing is poisoned for its cells' share of the patch's lifetime
/// (`systems/mechanics/blight.md > Picking it up`): its 9 cells give 9/64 of 12 s, 54 ticks of the 32 a second, less
/// the landing tick's; it loses 3 HP at the 24th and the 48th tick of its timer and 6/24 of 3 as the timer runs out,
/// 6.75 HP in all (`systems/mechanics/blight.md > Poisoned`). A Colonists unit with Shields beside it
/// (`systems/combat.md > Shields`) keeps its Shields while its HP drops.
#[test]
fn a_unit_in_the_circle_at_the_landing_is_poisoned_for_its_cells_share() {
    let (mut t, _, militant, lands_at) = aimed(MILITANT);
    let sabre = spawn(
        &mut t,
        ObjectKind::SabreLegionnaire,
        P2,
        at(TARGET_AT + Vec2::new(40.0, 40.0)),
    );
    assert!(t.sim().tick() < lands_at, "the missile is still in flight");
    let shields = t.sim().object(sabre).unwrap().shields.expect("shields");
    assert!(shields > 0.0);
    let (hp, sabre_hp) = (hp_of(&t, militant), hp_of(&t, sabre));
    run_checked(&mut t, lands_at);
    assert_eq!(hits_on(&t, militant), [], "no hit");
    let left = timer(&t, militant);
    assert!((left - 53.0).abs() < 1.0, "9/64 of 12 s, a tick gone: {left} ticks");
    assert!(timer(&t, sabre) > 0.0, "the Sabre Legionnaire is poisoned too");
    let lost = lost_until_clean(&mut t, militant);
    assert!((lost - 6.75).abs() < 1e-3, "3 HP every 24 ticks for 54 ticks: {lost}");
    // The Sabre Legionnaire, its timer the longer, has had its pulses at 24 and 48 ticks too.
    let o = t.sim().object(sabre).unwrap();
    assert_eq!(o.shields, Some(shields), "Shields kept");
    assert!(o.hp.unwrap() < sabre_hp, "HP lost: {sabre_hp} to {}", o.hp.unwrap());
    assert!(hp_of(&t, militant) < hp, "the Militant lost HP");
}

/// A player 2 Militant spawned at `from`, walked to `to`: it and the ticks it was poisoned for (those it spent with a
/// timer running, and what was left of it on arrival).
fn walk(t: &mut TestSim, from: Vec2, to: Vec2) -> (ObjectId, f32) {
    let walker = spawn(t, MILITANT, P2, at(from));
    let now = t.sim().tick() + 1;
    let go = Command::Order {
        units: vec![walker],
        kind: OrderKind::Move(Target::Point(to)),
        queue: false,
    };
    t.at(now, P2, go);
    let limit = now + 600;
    let mut ticks = 0.0;
    loop {
        step_checked(t);
        ticks += if timer(t, walker) > 0.0 { 1.0 } else { 0.0 };
        if t.pos(walker.0).distance(to) < 4.0 {
            break;
        }
        assert!(t.sim().tick() < limit, "{walker:?} never arrived");
    }
    (walker, ticks + timer(t, walker))
}

/// A Militant walking 3 grid units through the fresh patch picks up the cells its shape newly covers
/// (`systems/mechanics/blight.md > Picking it up`): it is poisoned for about 10 s (see the walk through the centre for
/// a fresh patch's). A second following its track finds the cells cleaned and picks up at most an edge cell; a third
/// crossing beside the track picks up its own.
#[test]
fn a_walker_picks_up_cleaned_ground_once() {
    let (mut t, _, _, lands_at) = aimed(MILITANT);
    run_checked(&mut t, lands_at);
    let off = Vec2::new(0.0, 48.0);
    let (from, to) = (
        TARGET_AT + off - Vec2::new(96.0, 0.0),
        TARGET_AT + off + Vec2::new(96.0, 0.0),
    );
    let (_, first) = walk(&mut t, from, to);
    let (_, second) = walk(&mut t, from, to);
    let (_, third) = walk(&mut t, from - off * 2.0, to - off * 2.0);
    eprintln!(
        "poisoned for {} s, {} s, {} s",
        first / 32.0,
        second / 32.0,
        third / 32.0
    );
    assert!(
        (8.0..13.5).contains(&(first / 32.0)),
        "about 10 s of a chord 48 su off the centre: {} s",
        first / 32.0
    );
    assert!(
        second <= 6.0,
        "the second finds the track clean but for one edge cell (6 ticks at most): {second}"
    );
    assert!(
        third / 32.0 > 3.0,
        "the third, beside the track, picks up (the patch older): {} s",
        third / 32.0
    );
}

/// An aircraft over the patch is untouched, and a building in the circle at the landing is poisoned for its
/// footprint's share (`systems/mechanics/blight.md > Picking it up`): a Sparrow hovering at the landing point is never
/// poisoned and loses no HP, while a Storage the Hand fires at has a timer many times a Militant's 54 ticks and loses
/// HP meanwhile.
#[test]
fn aircraft_are_untouched_and_a_building_is_poisoned_for_its_footprint() {
    let (mut t, hand) = researched();
    let storage = spawn(&mut t, ObjectKind::Storage, P2, tile(12, 10));
    let centre = t.pos(storage.0);
    let sparrow = spawn(&mut t, ObjectKind::Sparrow, P2, at(centre + Vec2::new(0.0, 60.0)));
    let (storage_hp, sparrow_hp) = (hp_of(&t, storage), hp_of(&t, sparrow));
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, storage));
    let (to, lands_at) = until_launched(&mut t, hand, 1);
    assert!(to.distance(centre) < 8.0, "aimed at the building: {to} {centre}");
    run_checked(&mut t, lands_at);
    assert_eq!(t.sim().blights().patches.len(), 1);
    let left = timer(&t, storage);
    assert!(
        left > 100.0,
        "the footprint's share, far over a unit's 54 ticks: {left}"
    );
    assert_eq!(timer(&t, sparrow), 0.0, "the aircraft is not poisoned");
    run_for(&mut t, 800);
    assert_eq!(timer(&t, sparrow), 0.0, "nor later, over the patch");
    assert_eq!(hp_of(&t, sparrow), sparrow_hp, "no HP lost");
    assert!(
        hp_of(&t, storage) < storage_hp,
        "the building lost HP: {storage_hp} to {}",
        hp_of(&t, storage)
    );
}

/// [`researched`] with the Blight payload switched on, a player 2 Militant at `TARGET_AT` that the Hand fires at, the
/// objects `extra` (kind, offset from `TARGET_AT`) of player 2 beside it, and the target ordered out of the circle
/// once the missile is away, so that it has left before the landing: the hand, the target and the landing's tick,
/// which has not run yet.
fn aimed_clear(extra: &[(ObjectKind, Vec2)]) -> (TestSim, ObjectId, ObjectId, Tick) {
    let (mut t, hand) = researched();
    for &(kind, offset) in extra {
        spawn(&mut t, kind, P2, at(TARGET_AT + offset));
    }
    let target = spawn(&mut t, MILITANT, P2, at(TARGET_AT));
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, target));
    let (_, lands_at) = until_launched(&mut t, hand, 1);
    let now = t.sim().tick() + 1;
    let away = Command::Order {
        units: vec![target],
        kind: OrderKind::Move(Target::Point(TARGET_AT + Vec2::new(0.0, 400.0))),
        queue: false,
    };
    t.at(now, P2, away);
    run_checked(&mut t, lands_at - 1);
    let off = t.pos(target.0).distance(TARGET_AT);
    assert!(off > 120.0, "the target left the circle before the landing: {off} su");
    (t, hand, target, lands_at)
}

/// A Militant walking 3 grid units through the centre of a fresh patch is poisoned for about 13 s, a little less as
/// the patch ages while it walks (`systems/mechanics/blight.md > Picking it up`). The patch's target steps out of the
/// circle while the missile is in flight, so that the lane is clear.
#[test]
fn a_walker_through_the_centre_is_poisoned_for_about_13_seconds() {
    let (mut t, _, target, lands_at) = aimed_clear(&[]);
    run_checked(&mut t, lands_at);
    assert_eq!(timer(&t, target), 0.0, "the target picked nothing up");
    let (from, to) = (TARGET_AT - Vec2::new(96.0, 0.0), TARGET_AT + Vec2::new(96.0, 0.0));
    let (_, ticks) = walk(&mut t, from, to);
    eprintln!("through the centre: poisoned for {} s", ticks / 32.0);
    assert!((11.5..14.5).contains(&(ticks / 32.0)), "about 13 s: {} s", ticks / 32.0);
}

/// The ticks of blight time `passenger`, held in `carrier`, has left.
fn held_timer(t: &TestSim, carrier: ObjectId, passenger: ObjectId) -> f32 {
    let held = t.sim().passengers(carrier);
    let held = held.iter().find(|h| h.object.id == passenger).expect("aboard");
    held.object.blight.map_or(0.0, |b| b.ticks())
}

/// Runs until `passenger` is aboard `carrier`, at most 600 ticks more.
fn until_aboard(t: &mut TestSim, carrier: ObjectId, passenger: ObjectId) {
    let limit = t.sim().tick() + 600;
    while !t.sim().passengers(carrier).iter().any(|h| h.object.id == passenger) {
        assert!(t.sim().tick() < limit, "{passenger:?} never boarded");
        step_checked(t);
    }
}

/// The id of the first object of `kind` in `t`.
fn first_of(t: &TestSim, kind: ObjectKind) -> ObjectId {
    t.sim().objects().find(|o| o.kind == kind).expect("one of the kind").id
}

/// Nothing in stasis, underground or inside a carrier picks up from a landing in the circle
/// (`systems/mechanics/blight.md > Picking it up`, its Who), while a Militant beside them does.
#[test]
fn a_unit_in_stasis_underground_or_aboard_a_carrier_picks_up_nothing() {
    let battery_at = TARGET_AT + Vec2::new(0.0, 160.0);
    let (mut t, hand) = researched_with(|s| s.spawn(ObjectKind::ShieldBattery, Some(P2), at(battery_at)));
    let now = t.sim().tick() + 1;
    t.grant_at(now, P2, Tech::StasisShield);
    run_checked(&mut t, 2220);
    let battery = first_of(&t, ObjectKind::ShieldBattery);
    let target = spawn(&mut t, MILITANT, P2, at(TARGET_AT));
    let frozen = spawn(&mut t, MILITANT, P2, at(TARGET_AT + Vec2::new(0.0, 56.0)));
    let mole = spawn(
        &mut t,
        ObjectKind::SubterraneanTransportBurrowed,
        P2,
        at(TARGET_AT + Vec2::new(-56.0, 0.0)),
    );
    let bastion = spawn(&mut t, ObjectKind::Bastion, P2, at(TARGET_AT + Vec2::new(0.0, -120.0)));
    let rider = spawn(&mut t, ObjectKind::Recruit, P2, at(TARGET_AT + Vec2::new(0.0, -230.0)));
    let now = t.sim().tick() + 1;
    t.at(now, P2, enter(&[rider], bastion));
    run_checked(&mut t, now);
    until_aboard(&mut t, bastion, rider);
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, target));
    let (_, lands_at) = until_launched(&mut t, hand, 1);
    let now = t.sim().tick() + 1;
    let freeze = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: frozen,
        },
    };
    t.at(now, P2, freeze);
    run_checked(&mut t, lands_at);
    let until = t
        .sim()
        .object(frozen)
        .unwrap()
        .stasis
        .expect("in stasis at the landing");
    assert!(
        until > lands_at + 2,
        "its stasis outlasts the landing: {until} {lands_at}"
    );
    assert_eq!(t.sim().blights().patches.len(), 1);
    assert!(timer(&t, target) > 0.0, "the Militant beside them is poisoned");
    assert_eq!(timer(&t, frozen), 0.0, "none in stasis");
    assert_eq!(timer(&t, mole), 0.0, "none underground");
    assert_eq!(held_timer(&t, bastion, rider), 0.0, "none aboard");
    assert!(timer(&t, bastion) > 0.0, "the carrier is poisoned itself");
    run_for(&mut t, 40);
    assert_eq!(held_timer(&t, bastion, rider), 0.0, "nor later");
}

/// A poisoned unit that boards a carrier keeps its timer running and keeps losing HP inside
/// (`systems/mechanics/blight.md > Poisoned`): a Militant walking through the centre of a patch boards a Bastion
/// beside it and loses HP aboard.
#[test]
fn a_poisoned_unit_aboard_a_carrier_keeps_losing_hp() {
    let (mut t, _, _, lands_at) = aimed_clear(&[(ObjectKind::Bastion, Vec2::new(0.0, 136.0))]);
    run_checked(&mut t, lands_at);
    let bastion = first_of(&t, ObjectKind::Bastion);
    let (from, to) = (TARGET_AT - Vec2::new(96.0, 0.0), TARGET_AT + Vec2::new(96.0, 0.0));
    let walker = spawn(&mut t, ObjectKind::Recruit, P2, at(from));
    let now = t.sim().tick() + 1;
    let go = Command::Order {
        units: vec![walker],
        kind: OrderKind::Move(Target::Point(to)),
        queue: false,
    };
    t.at(now, P2, go);
    run_checked(&mut t, now + 80);
    assert!(timer(&t, walker) > 200.0, "a long timer: {}", timer(&t, walker));
    let now = t.sim().tick() + 1;
    t.at(now, P2, enter(&[walker], bastion));
    until_aboard(&mut t, bastion, walker);
    let (left, hp) = (
        held_timer(&t, bastion, walker),
        t.sim().passengers(bastion)[0].object.hp.unwrap(),
    );
    assert!(left > 20.0, "still poisoned as it boards: {left} ticks");
    run_for(&mut t, 40);
    let aboard = t.sim().passengers(bastion)[0].object.clone();
    assert!(
        aboard.hp.unwrap() < hp,
        "HP lost aboard: {hp} to {}",
        aboard.hp.unwrap()
    );
    assert!(aboard.blight.map_or(0.0, |b| b.ticks()) < left, "its timer runs aboard");
}

/// Two patches over one Storage, the second landing while the first is still there: each is gone 12 s after its own
/// landing, and the building picked up from each, the amounts adding (`systems/mechanics/blight.md > The patch`,
/// `systems/mechanics/blight.md > Poisoned`).
#[test]
fn overlapping_patches_expire_separately_and_their_amounts_add() {
    let (mut t, hand) = researched();
    let storage = spawn(&mut t, ObjectKind::Storage, P2, tile(12, 10));
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, storage));
    let (_, first) = until_launched(&mut t, hand, 1);
    run_checked(&mut t, first);
    let one = timer(&t, storage);
    assert!(one > 200.0, "a building's footprint: {one}");
    let (_, second) = until_launched(&mut t, hand, 2);
    give(
        &mut t,
        Command::Order {
            units: vec![hand],
            kind: OrderKind::Stop,
            queue: false,
        },
    );
    let life = 12 * 32;
    assert!(
        second < first + life,
        "the second lands while the first lasts: {first} {second}"
    );
    run_checked(&mut t, second - 1);
    let before = timer(&t, storage);
    run_checked(&mut t, second);
    assert_eq!(t.sim().blights().patches.len(), 2);
    let added = timer(&t, storage) - before;
    assert!(
        (added - one).abs() < 6.0,
        "the second's pickup adds about the first's: {added} and {one}"
    );
    run_checked(&mut t, first + life);
    assert_eq!(t.sim().blights().patches.len(), 1, "the first is gone after its 12 s");
    run_checked(&mut t, second + life - 1);
    assert_eq!(t.sim().blights().patches.len(), 1, "the second lasts its own 12 s");
    run_checked(&mut t, second + life);
    assert_eq!(t.sim().blights().patches.len(), 0, "and is gone");
}

/// The landing reveals the Hand of Heaven to the player whose objects pick up Blight there, and to no other
/// (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`): player 2's Militant picks up and player 2
/// sees the Hand; with only an aircraft of player 2's in the circle, no one picks up and nothing is revealed.
#[test]
fn the_landing_reveals_the_hand_to_the_players_whose_objects_pick_up() {
    // The Hand first backs off to 100 su, 700 su (10.9 grid units) from the Militant: with sight 7 the Militant sees it
    // from where it stands in `field`, and a shot from inside vision reveals nothing
    // (`core/vision.md > Attacks from outside vision`).
    let (mut t, hand) = researched();
    give(
        &mut t,
        Command::Order {
            units: vec![hand],
            kind: OrderKind::Move(Target::Point(Vec2::new(100.0, 708.0))),
            queue: false,
        },
    );
    while t.sim().object(hand).unwrap().pos.x > 101.0 {
        assert!(t.sim().tick() < 400, "the Hand backing off");
        step_checked(&mut t);
    }
    // Player 1's Field Engineer (sight 5, unarmed) 250 su west of the Militant spots it for the Hand, whose own sight
    // of 7 grid units doesn't reach it from there; the Militant holds position, in the circle.
    spawn(
        &mut t,
        ObjectKind::FieldEngineer,
        P1,
        at(TARGET_AT - Vec2::new(250.0, 0.0)),
    );
    let target = spawn(&mut t, MILITANT, P2, at(TARGET_AT));
    let now = t.sim().tick() + 1;
    t.order_at(now, P2, &[target], OrderKind::Hold, false);
    run_checked(&mut t, now);
    toggle(&mut t, hand, true);
    give(&mut t, attack(hand, target));
    let (_, lands_at) = until_launched(&mut t, hand, 1);
    let revealed = |t: &TestSim| t.sim().vision().player(P2).unwrap().is_revealed(hand);
    run_checked(&mut t, lands_at - 1);
    assert!(!revealed(&t), "not before the landing");
    run_checked(&mut t, lands_at);
    assert!(revealed(&t), "revealed to player 2, whose Militant picked up");
    let (mut t, hand, _, lands_at) = aimed_clear(&[(ObjectKind::Sparrow, Vec2::new(20.0, 20.0))]);
    run_checked(&mut t, lands_at + 2);
    assert_eq!(t.sim().blights().patches.len(), 1);
    assert!(
        !t.sim().vision().player(P2).unwrap().is_revealed(hand),
        "nothing of player 2's picked up"
    );
}

/// A game saved with a live patch and a poisoned unit loads into the same game and goes on alike.
#[test]
fn a_save_with_a_live_patch_and_a_poisoned_unit_goes_on_alike() {
    let (mut t, _, militant, lands_at) = aimed(MILITANT);
    run_checked(&mut t, lands_at + 3);
    assert!(timer(&t, militant) > 0.0 && t.sim().blights().patches.len() == 1);
    let saved = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.blights().patches.len(), 1);
    for _ in 0..260 {
        step_checked(&mut t);
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert_eq!(
        loaded.blights().patches.len(),
        t.sim().blights().patches.len(),
        "the same patches after it"
    );
}
