//! The anchor's, the tether's and the disabled look's visibility (`super::anchors`, `super::disables`). No unit of
//! the rules casts either yet, so each look is asked about a state built by hand: an `Anchor` value, and a caster and
//! a target of a sim in which nothing is disabled, whose readers `Sim::anchor_of` and `Sim::disabled_of` give none.

use sc_sim::anchor::Anchor;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectKind, PlayerId, SpawnAt, Vec2};

use super::anchors::{anchor_mark, anchor_marks};
use super::disables::{disabled_mark, disabled_marks, tether, tethers};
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
