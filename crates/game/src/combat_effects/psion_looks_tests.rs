//! The anchor's, the tether's and the disabled look's visibility (`super::anchors`, `super::disables`). No unit of
//! the rules casts either yet, so each look is asked about a state built by hand: an `Anchor` value, and a caster and
//! a target of a sim in which nothing is disabled, whose readers `Sim::anchor_of` and `Sim::disabled_of` give none.

use sc_sim::anchor::Anchor;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    AreaAbility, BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerId, SpawnAt, TilePos,
    Vec2,
};

use super::anchors::{anchor_mark, anchor_marks};
use super::disables::{DisabledMark, disabled_mark, disabled_marks, disabled_shape, tether, tethers};
use crate::fog::Sight;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const NEAR: Vec2 = Vec2::new(800.0, 800.0);
const FAR: Vec2 = Vec2::new(2800.0, 1800.0);

/// Player 1's Shield Battery at [`NEAR`] and player 2's Disciple at [`FAR`], each seeing only its own surroundings.
fn game() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::ShieldBattery, Some(P1), SpawnAt::Point(NEAR))
        .spawn(ObjectKind::Disciple, Some(P2), SpawnAt::Point(FAR))
        .start();
    t.run_until(10);
    t
}

fn sight(t: &TestSim, player: u8) -> Sight<'_> {
    Sight::new(t.sim(), PlayerId(player), true)
}

/// An anchor in flight from `from` to `to`, launched this tick.
fn anchor(t: &TestSim, from: Vec2, to: Vec2) -> Anchor {
    let now = t.sim().tick();
    Anchor {
        from,
        to,
        launched: now,
        lands_at: now + 100,
    }
}

/// An anchor over a tile the viewer sees is drawn at its position; over a fogged one, not; and none the sim holds, none.
#[test]
fn an_anchor_is_drawn_over_a_seen_tile_only() {
    let t = game();
    let over_near = anchor(&t, NEAR, NEAR + Vec2::new(200.0, 0.0));
    let sim = t.sim();
    assert!(anchor_mark(sim, &sight(&t, 1), 1.0, &over_near).is_some(), "seen");
    assert!(
        anchor_mark(sim, &sight(&t, 2), 1.0, &over_near).is_none(),
        "fogged for the foe"
    );
    assert!(
        anchor_mark(sim, &sight(&t, 3), 1.0, &over_near).is_none(),
        "fogged for a third"
    );
    let unfogged = Sight::new(sim, PlayerId(3), false);
    assert!(
        anchor_mark(sim, &unfogged, 1.0, &over_near).is_some(),
        "no fog, no hiding"
    );
    assert!(
        anchor_marks(sim, &sight(&t, 1), 1.0).is_empty(),
        "no anchor in the sim: none"
    );
}

/// A tether shows to a player who sees either end, not to one who sees neither.
#[test]
fn a_tether_is_seen_from_either_end() {
    let t = game();
    let sim = t.sim();
    let find = |kind| sim.objects().find(|o| o.kind == kind).unwrap();
    let (caster, target) = (find(ObjectKind::ShieldBattery), find(ObjectKind::Disciple));
    let tuning = &ClientTuning::BUILTIN;
    let seen = |player| tether(sim, &sight(&t, player), 1.0, tuning, caster, target).is_some();
    assert!(seen(1), "the caster's end");
    assert!(seen(2), "the target's end");
    assert!(!seen(3), "neither end");
    assert!(
        tethers(sim, &sight(&t, 1), 1.0, tuning).is_empty(),
        "no Disable lasting: no tether"
    );
}

/// The disabled look is on the target for whoever sees the target.
#[test]
fn the_disabled_look_is_on_the_target_for_whoever_sees_it() {
    let t = game();
    let sim = t.sim();
    let target = sim.objects().find(|o| o.kind == ObjectKind::Disciple).unwrap();
    let tuning = &ClientTuning::BUILTIN;
    let mark = |player| disabled_mark(sim, &sight(&t, player), 1.0, tuning, target);
    assert!(mark(2).is_some(), "its own side");
    assert!(mark(1).is_none(), "the foe, who sees only the other end");
    assert!(
        disabled_marks(sim, &sight(&t, 2), 1.0, tuning).is_empty(),
        "none disabled: no look"
    );
}

/// A Raptor of player 2's disabled by a Grenadier's EMP Grenade (a timed disable;
/// `factions/syndicate/units/grenadier.md > EMP Grenade (ability)`) shows its owner a timer shrinking as the seconds go
/// (`systems/mechanics/disabled.md > Shown`); player 1, the thrower, sees the look without it.
#[test]
fn the_disabled_vehicles_owner_sees_its_timer_shrink() {
    let at = Vec2::new(392.0, 320.0);
    let mut t = ScenarioBuilder::new(&"........................\n".repeat(12)).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Grenadier, P1, Vec2::new(200.0, 320.0));
    t.spawn_unit_at(1, ObjectKind::Raptor, P2, at);
    t.debug_at(
        1,
        DebugCommand::Spawn {
            kind: ObjectKind::Vault,
            owner: Some(P1),
            at: SpawnAt::Tile(TilePos::new(0, 0)),
            orientation: BuildingOrientation::default(),
        },
    );
    let cast = Command::Cast {
        casters: vec![ObjectId(1)],
        ability: AreaAbility::EmpGrenade,
        at,
    };
    t.at(2, P1, cast);
    let tuning = &ClientTuning::BUILTIN;
    let marks =
        |t: &TestSim, player| disabled_marks(t.sim(), &Sight::new(t.sim(), PlayerId(player), false), 1.0, tuning);
    for _ in 0..100 {
        if t.sim().disabled_of(ObjectId(2)).is_some() {
            break;
        }
        t.step();
    }
    assert!(
        t.sim().disabled_of(ObjectId(2)).is_some(),
        "the burst disabled the Raptor in 100 ticks"
    );
    let seconds = |t: &TestSim| {
        let (own, foe) = (marks(t, 2), marks(t, 1));
        assert_eq!((own.len(), foe.len()), (1, 1), "no fog: both see the look");
        assert_eq!(foe[0].seconds, None, "without the timer");
        assert_eq!(
            foe[0],
            DisabledMark {
                seconds: None,
                ..own[0]
            },
            "and nothing else differs"
        );
        own[0].seconds.expect("the owner's timer")
    };
    let first = seconds(&t);
    assert!(first > 0.0, "time left");
    let vertices = |mark| {
        let mut mesh = crate::shapes::ColorMesh::triangles();
        disabled_shape(&mut mesh, mark, 0.0);
        mesh.vertex_count()
    };
    assert!(vertices(marks(&t, 2)[0]) > vertices(marks(&t, 1)[0]), "the timer's bar");
    t.run(10);
    let later = seconds(&t);
    assert!(later < first && later > 0.0, "shrinking: {first} then {later}");
    for _ in 0..200 {
        if t.sim().disabled_of(ObjectId(2)).is_none() {
            break;
        }
        t.step();
    }
    assert!(marks(&t, 2).is_empty(), "released: no look, no timer");
}
