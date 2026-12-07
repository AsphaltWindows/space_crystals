//! Detection through the whole sim (`systems/mechanics/stealth_and_detection.md`), with test types
//! (`defs::test_defs`): a Peacekeeper made always invisible and unarmed, and a Guard made a detector. No type of the
//! design is either yet.

use glam::Vec2;

use crate::command::{Command, PlayerCommand};
use crate::defs::ObjectKind;
use crate::defs::test_defs::TestDef;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::OrderKind;
use crate::popup;
use crate::scenario::SpawnAt;
use crate::sim::{Reject, Sim};
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{TilePos, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Guard, the detector once [`detector`] makes it one.
const AT: Vec2 = Vec2::new(640.0, 512.0);
/// The invisible type.
const INVISIBLE: ObjectKind = ObjectKind::Peacekeeper;
/// The detector's DetectionRadius, grid units: within the Guard's sight.
const RADIUS: f32 = 4.0;

/// 32 × 16 open tiles.
fn open() -> String {
    "................................\n".repeat(16)
}

/// The Peacekeeper always invisible, unarmed (so that it fights nobody) and hard to kill.
fn invisible() -> TestDef {
    let mut def = INVISIBLE.def().clone();
    def.always_invisible = true;
    def.max_hp = Some(10_000.0);
    def.unit.as_mut().expect("a unit").attack = None;
    TestDef::set(def)
}

/// The Guard a detector, of [`RADIUS`].
fn detector() -> TestDef {
    let mut def = ObjectKind::Guard.def().clone();
    assert!(def.sight_range > RADIUS);
    def.detection_radius = RADIUS;
    TestDef::set(def)
}

/// The newest object of `kind` that `owner` owns.
fn find(t: &TestSim, kind: ObjectKind, owner: Option<PlayerId>) -> ObjectId {
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == owner)
        .last()
        .map(|o| o.id)
        .expect("spawned")
}

fn attack(player: PlayerId, unit: ObjectId, target: ObjectId) -> PlayerCommand {
    let command = Command::Order {
        units: vec![unit],
        kind: OrderKind::Attack(target),
        queue: false,
    };
    PlayerCommand { player, command }
}

fn hidden(sim: &Sim, id: ObjectId, player: PlayerId) -> bool {
    let o = sim.object(id).expect("alive");
    sim.hidden_from(o, player) && !sim.is_visible(player, o)
}

fn seen(sim: &Sim, id: ObjectId, player: PlayerId) -> bool {
    let o = sim.object(id).expect("alive");
    !sim.hidden_from(o, player) && sim.is_visible(player, o)
}

/// Player 2's invisible unit is hidden from player 1, even inside its Guard's sight: no idle scan takes it and an
/// Attack on it is refused. Its owner sees it, and a Grenadier's blast on the ground under it still hurts it.
#[test]
fn an_invisible_unit_is_hidden_from_the_enemy_but_not_from_area_damage() {
    let _invisible = invisible();
    let mut t = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(AT))
        .spawn(
            ObjectKind::Grenadier,
            Some(P1),
            SpawnAt::Point(AT - Vec2::new(0.0, 96.0)),
        )
        .spawn(INVISIBLE, Some(P2), SpawnAt::Point(AT + Vec2::new(gu(2.0), 0.0)))
        .start();
    let (guard, grenadier) = (
        find(&t, ObjectKind::Guard, Some(P1)),
        find(&t, ObjectKind::Grenadier, Some(P1)),
    );
    let unit = find(&t, INVISIBLE, Some(P2));
    t.run(30);
    let tile = TilePos::containing(t.sim().object(unit).unwrap().pos);
    assert_eq!(t.sim().visibility(P1, tile), crate::vision::VisibilityState::Visible);
    assert!(hidden(t.sim(), unit, P1) && seen(t.sim(), unit, P2));
    assert!(!t.events().iter().any(|(_, e)| matches!(e, SimEvent::Attacked { .. })));
    assert!(
        t.sim()
            .object(guard)
            .unwrap()
            .orders
            .as_ref()
            .is_none_or(|o| o.is_idle())
    );
    assert_eq!(
        t.sim().validate(&attack(P1, guard, unit)),
        Err(Reject::NotVisible(unit))
    );
    let at = t.sim().object(unit).unwrap().pos;
    t.order_at(31, P1, &[grenadier], OrderKind::AttackGround(at), false);
    t.run(150);
    let hp = t.sim().object(unit).unwrap().hp.unwrap();
    assert!(hp < 10_000.0, "the blasts hurt it: {hp}");
}

/// The real Observer (always invisible, in the air) of player 2 beside player 1's Guard and Grenadier: no scan takes it
/// and an Attack on it is refused, but a Grenadier's blast (made to hit air) on the ground beside it hurts it.
#[test]
fn an_observer_is_hurt_by_area_damage_that_hits_air() {
    let _blast = TestDef::unit(ObjectKind::Grenadier, |unit| {
        unit.attack.as_mut().expect("armed").target_domain = crate::defs::TargetDomain::Universal;
    });
    let mut t = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(AT))
        .spawn(
            ObjectKind::Grenadier,
            Some(P1),
            SpawnAt::Point(AT - Vec2::new(0.0, 96.0)),
        )
        .spawn(
            ObjectKind::Observer,
            Some(P2),
            SpawnAt::Point(AT + Vec2::new(gu(2.0), 0.0)),
        )
        .start();
    let (guard, grenadier) = (
        find(&t, ObjectKind::Guard, Some(P1)),
        find(&t, ObjectKind::Grenadier, Some(P1)),
    );
    let observer = find(&t, ObjectKind::Observer, Some(P2));
    t.run(30);
    assert!(hidden(t.sim(), observer, P1) && seen(t.sim(), observer, P2));
    assert!(!t.events().iter().any(|(_, e)| matches!(e, SimEvent::Attacked { .. })));
    assert_eq!(
        t.sim().validate(&attack(P1, guard, observer)),
        Err(Reject::NotVisible(observer))
    );
    let o = t.sim().object(observer).unwrap();
    let (hp, shields) = (o.hp.unwrap(), o.shields.unwrap_or(0.0));
    let at = o.pos;
    t.order_at(31, P1, &[grenadier], OrderKind::AttackGround(at), false);
    t.run(150);
    let o = t.sim().object(observer);
    assert!(
        o.is_none_or(|o| o.hp.unwrap() < hp || o.shields.unwrap_or(0.0) < shields),
        "the blasts hurt it"
    );
}

/// What player 2 hides in each way there is, `kind` spawned 2 grid units or so from player 1's Guard: hidden, then
/// revealed once the Guard is a detector (visible and no longer refused as unseen), and hidden again once it isn't.
fn revealed_by_a_detector(kind: ObjectKind, at: SpawnAt) {
    let _invisible = invisible();
    let mut builder = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(AT))
        .spawn(kind, Some(P2), at);
    if kind == ObjectKind::LaserTurret {
        // Its Tunnel, whose area it stands in: there it lowers.
        builder = builder.spawn(ObjectKind::Tunnel, Some(P2), SpawnAt::Tile(TilePos::new(14, 6)));
    }
    let mut t = builder.start();
    t.without_auto_targeting();
    let (guard, hidden_one) = (find(&t, ObjectKind::Guard, Some(P1)), find(&t, kind, Some(P2)));
    t.run(20);
    if kind == ObjectKind::LaserTurret {
        assert!(popup::is_lowered(t.sim().object(hidden_one).unwrap()));
    }
    assert!(hidden(t.sim(), hidden_one, P1), "{kind:?}");
    assert_eq!(
        t.sim().validate(&attack(P1, guard, hidden_one)),
        Err(Reject::NotVisible(hidden_one))
    );
    {
        let _detector = detector();
        t.step();
        assert!(seen(t.sim(), hidden_one, P1), "{kind:?} revealed");
        assert_eq!(t.sim().vision().player(P1).unwrap().detected(), [hidden_one]);
        assert_ne!(
            t.sim().validate(&attack(P1, guard, hidden_one)),
            Err(Reject::NotVisible(hidden_one))
        );
        // Saved and loaded mid-reveal: the same revealed objects, the same hash.
        let loaded: Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
        assert_eq!(loaded.vision().player(P1).unwrap().detected(), [hidden_one]);
        assert_eq!(loaded.state_hash(), t.sim().state_hash());
    }
    t.step();
    assert!(hidden(t.sim(), hidden_one, P1), "{kind:?} hidden again");
    assert!(t.sim().vision().player(P1).unwrap().record(hidden_one).is_none());
}

#[test]
fn a_detector_reveals_an_invisible_unit() {
    revealed_by_a_detector(INVISIBLE, SpawnAt::Point(AT + Vec2::new(gu(2.5), 0.0)));
}

#[test]
fn a_detector_reveals_a_mine() {
    revealed_by_a_detector(ObjectKind::Mine, SpawnAt::Point(AT + Vec2::new(gu(2.5), 0.0)));
}

#[test]
fn a_detector_reveals_an_expansion() {
    revealed_by_a_detector(ObjectKind::Hideout, SpawnAt::Tile(TilePos::new(12, 7)));
}

#[test]
fn a_detector_reveals_a_lowered_turret() {
    revealed_by_a_detector(ObjectKind::LaserTurret, SpawnAt::Tile(TilePos::new(12, 8)));
}

#[test]
fn a_detector_reveals_a_burrowed_transport() {
    revealed_by_a_detector(
        ObjectKind::SubterraneanTransportBurrowed,
        SpawnAt::Point(AT + Vec2::new(gu(3.0), 0.0)),
    );
}

/// Whether player 2's Hideout is revealed to player 1's detector standing `gap` space units beyond its radius west of
/// the Hideout's west edge, level with its centre.
fn revealed_at(gap: f32) -> bool {
    let _detector = detector();
    let mut t = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Hideout, Some(P2), SpawnAt::Tile(TilePos::new(16, 7)))
        .start();
    t.without_auto_targeting();
    let hideout = find(&t, ObjectKind::Hideout, Some(P2));
    let (lo, hi) = crate::combat::object_box(t.sim().object(hideout).unwrap());
    let at = Vec2::new(lo.x - gu(RADIUS) - gap, (lo.y + hi.y) / 2.0);
    t.spawn_unit_at(1, ObjectKind::Guard, P1, at);
    t.run(5);
    let guard = find(&t, ObjectKind::Guard, Some(P1));
    assert_eq!(t.sim().object(guard).unwrap().pos, at, "it stands");
    t.sim().vision().player(P1).unwrap().detects(hideout)
}

/// The radius is measured from the detector's centre to the hidden object's edge, its end included.
#[test]
fn the_radius_reaches_the_hidden_object_s_edge() {
    assert!(revealed_at(-0.5), "just inside");
    assert!(revealed_at(0.0), "on the radius");
    assert!(!revealed_at(0.5), "just outside");
}

/// Player 1's Guard attacks the invisible unit that its detector reveals; the unit walks out of the radius, hides from
/// that step on, and the Guard loses it as a target lost from vision: its Attack completes and it fires no more.
#[test]
fn leaving_the_radius_hides_it_and_the_attacker_loses_it() {
    let _invisible = invisible();
    let mut def = ObjectKind::Recruit.def().clone();
    def.detection_radius = RADIUS;
    def.sight_range = def.sight_range.max(RADIUS + 1.0);
    let _detector = TestDef::set(def);
    let mut t = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(AT))
        .spawn(
            ObjectKind::Guard,
            Some(P1),
            SpawnAt::Point(AT - Vec2::new(0.0, gu(1.0))),
        )
        .spawn(INVISIBLE, Some(P2), SpawnAt::Point(AT + Vec2::new(gu(2.0), 0.0)))
        .start();
    t.without_auto_targeting();
    let (guard, unit) = (find(&t, ObjectKind::Guard, Some(P1)), find(&t, INVISIBLE, Some(P2)));
    let detector = find(&t, ObjectKind::Recruit, Some(P1));
    t.order_at(1, P1, &[detector], OrderKind::Hold, false);
    t.run(3);
    assert!(seen(t.sim(), unit, P1));
    assert_eq!(t.sim().validate(&attack(P1, guard, unit)), Ok(()));
    t.order_at(4, P1, &[guard], OrderKind::Attack(unit), false);
    t.run(40);
    let shots = |t: &TestSim| {
        (t.events().iter())
            .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } if *attacker == guard))
            .count()
    };
    assert!(shots(&t) > 0, "it fires at the revealed unit");
    let away = AT + Vec2::new(gu(12.0), 0.0);
    t.order_at(
        45,
        P2,
        &[unit],
        OrderKind::Move(crate::orders::Target::Point(away)),
        false,
    );
    let mut hid = None;
    for _ in 0..400 {
        t.step();
        if !t.sim().vision().player(P1).unwrap().detects(unit) {
            hid = Some(t.sim().tick());
            break;
        }
        assert!(seen(t.sim(), unit, P1));
    }
    let hid = hid.expect("it leaves the radius");
    assert!(hidden(t.sim(), unit, P1), "hidden from the step it leaves on");
    t.step();
    let orders = t.sim().object(guard).unwrap().orders.as_ref();
    assert!(orders.is_none_or(|o| o.is_idle()), "the Attack completed");
    let fired = shots(&t);
    t.run(60);
    assert_eq!(shots(&t), fired, "no more shots after tick {hid}");
}

/// A detector reveals nothing of its own owner's, and nothing a neutral object's own rule hides from nobody.
#[test]
fn nothing_of_its_own_owner_s_and_nothing_neutral() {
    let (_invisible, _detector) = (invisible(), detector());
    let mut t = ScenarioBuilder::new(&open())
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(AT))
        .spawn(INVISIBLE, Some(P1), SpawnAt::Point(AT + Vec2::new(gu(2.0), 0.0)))
        .spawn(ObjectKind::Hideout, None, SpawnAt::Tile(TilePos::new(9, 10)))
        .start();
    t.without_auto_targeting();
    t.run(5);
    let own = find(&t, INVISIBLE, Some(P1));
    let neutral = find(&t, ObjectKind::Hideout, None);
    assert!(seen(t.sim(), own, P1) && t.sim().hidden_from(t.sim().object(own).unwrap(), P2));
    assert!(seen(t.sim(), neutral, P1) && !t.sim().hidden_from(t.sim().object(neutral).unwrap(), P2));
    for p in t.sim().vision().players() {
        assert_eq!(p.detected(), [], "player {:?}", p.player());
    }
}

/// `Ruleset::structural_diff`: whether a type is always invisible is structure; a DetectionRadius is a number, which
/// applies live.
#[test]
fn invisibility_is_structure_and_the_detection_radius_a_number() {
    use crate::ruleset::Ruleset;
    let builtin = Ruleset::builtin();
    let mut rules = Ruleset::builtin();
    rules.defs.get_mut(ObjectKind::Guard).detection_radius = 3.0;
    assert_eq!(builtin.structural_diff(&rules).map(|at| at.field), None);
    rules.defs.get_mut(ObjectKind::Guard).always_invisible = true;
    assert_eq!(
        builtin.structural_diff(&rules).map(|at| at.field),
        Some("always_invisible")
    );
}
