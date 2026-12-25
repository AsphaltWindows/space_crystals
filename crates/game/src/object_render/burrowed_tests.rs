//! A burrowed unit's outline (`MeshKey::burrowed`): to its owner, and to another player only while it is detected. A
//! refracting unit's looks (`systems/mechanics/refract.md > Rules`): its outline to its owner, a refraction to the
//! others it is hidden from, and its cast's shimmer.

use bevy::color::Alpha;
use sc_sim::defs::{OnSelfEffect, Tech};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Faction, ObjectId, ObjectKind, PlayerId, SpawnAt, Vec2};

use super::{MeshKey, units};
use crate::combat_effects::shimmers::{REFRACT_SHIMMER_TICKS, shimmers};
use crate::fog::Sight;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// Player 1's unit of `kind` at (800, 800), and player 2's Guard beside it, north of it, clear of a surfaced
/// Transport's box.
fn with(kind: ObjectKind) -> TestSim {
    ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(800.0, 800.0)))
        .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(Vec2::new(800.0, 720.0)))
        .start()
}

/// A burrowed Transport's key is the outline's, drawn in the blending material, and a surfaced one's is not.
#[test]
fn a_burrowed_transport_is_drawn_as_an_outline() {
    let key = |kind| {
        let t = with(kind);
        let o = t.sim().objects().find(|o| o.owner == Some(P1)).unwrap();
        MeshKey::of_object(o, P1)
    };
    let burrowed = key(ObjectKind::SubterraneanTransportBurrowed);
    assert!(burrowed.burrowed && burrowed.underground());
    let surfaced = key(ObjectKind::SubterraneanTransport);
    assert!(!surfaced.burrowed && !surfaced.underground());
    assert_ne!(burrowed, surfaced);
}

/// Its owner sees it burrowed, and a player whose Guard stands beside it does not, the fog applying.
#[test]
fn only_its_owner_sees_a_burrowed_transport() {
    let t = with(ObjectKind::SubterraneanTransportBurrowed);
    let sim = t.sim();
    let o = sim.objects().find(|o| o.owner == Some(P1)).unwrap();
    assert!(Sight::new(sim, P1, true).sees(o));
    assert!(!Sight::new(sim, P2, true).sees(o));
}

/// An always invisible unit (the Observer) is an outline to its owner alone: another player who sees or detects it has
/// it drawn as it is.
#[test]
fn an_observer_is_an_outline_to_its_owner_alone() {
    let t = with(ObjectKind::Observer);
    let o = t.sim().objects().find(|o| o.owner == Some(P1)).unwrap();
    let own = MeshKey::of_object(o, P1);
    assert!(own.burrowed && own.underground());
    let other = MeshKey::of_object(o, P2);
    assert!(!other.burrowed && !other.underground());
}

/// An enemy's undetected Observer on a tile the viewer sees is a refraction, its owner's never, and a Guard never.
#[test]
fn only_an_enemys_undetected_invisible_unit_refracts() {
    let t = with(ObjectKind::Observer);
    let sim = t.sim();
    let o = sim.objects().find(|o| o.owner == Some(P1)).unwrap();
    let guard = sim.objects().find(|o| o.owner == Some(P2)).unwrap();
    assert!(Sight::new(sim, P2, true).refracts(o) && !Sight::new(sim, P2, true).sees(o));
    assert!(!Sight::new(sim, P1, true).refracts(o), "its owner sees it");
    assert!(!Sight::new(sim, P2, false).refracts(o), "the fog off shows it as it is");
    assert!(!Sight::new(sim, P1, true).refracts(guard));
}

/// A burrowed Transport's tag is as faint as its outline's fill, and a surfaced one's is opaque.
#[test]
fn a_burrowed_units_tag_is_faint() {
    let alpha = |kind| {
        let t = with(kind);
        let o = t.sim().objects().find(|o| o.owner == Some(P1)).unwrap();
        units::tag_color(MeshKey::of_object(o, P1).burrowed).alpha()
    };
    assert_eq!(
        alpha(ObjectKind::SubterraneanTransportBurrowed),
        super::structures::UNDERGROUND_FILL_ALPHA
    );
    assert_eq!(alpha(ObjectKind::SubterraneanTransport), 1.0);
}

/// Player 1's Shadebringer (1), beside player 2's Guard (2), refracted in tick 2, its Refract researched, and player
/// 2's Prism (3), a detector, at `prism` if any; tick 2 has run.
fn refracted(prism: Option<Vec2>) -> TestSim {
    let mut t = with(ObjectKind::Shadebringer);
    if let Some(at) = prism {
        t.spawn_unit_at(1, ObjectKind::Prism, P2, at);
    }
    t.grant_at(1, P1, Tech::Refract);
    let cast = Ability::CastSelf {
        spell: OnSelfEffect::Refract,
    };
    t.ability_at(2, P1, &[ObjectId(1)], cast).run_until(2);
    assert!(
        t.sim().object(ObjectId(1)).is_some_and(sc_sim::refract::holds),
        "refracted"
    );
    t
}

/// A refracting Shadebringer is an outline to its owner, who sees it, and a refraction to the player whose Guard
/// stands beside it, who doesn't; to that player it is drawn as it is once their Prism detects it.
#[test]
fn a_refracting_unit_is_an_outline_to_its_owner_and_a_refraction_to_an_enemy_without_detection() {
    let t = refracted(None);
    let sim = t.sim();
    let o = sim.object(ObjectId(1)).unwrap();
    let own = MeshKey::of_object(o, P1);
    assert!(own.burrowed && own.underground());
    assert!(Sight::new(sim, P1, true).sees(o) && !Sight::new(sim, P1, true).refracts(o));
    assert!(Sight::new(sim, P2, true).refracts(o) && !Sight::new(sim, P2, true).sees(o));
    let detected = refracted(Some(Vec2::new(860.0, 900.0)));
    let sim = detected.sim();
    let o = sim.object(ObjectId(1)).unwrap();
    assert!(Sight::new(sim, P2, true).sees(o), "the Prism detects it");
    assert!(!Sight::new(sim, P2, true).refracts(o));
    assert!(!MeshKey::of_object(o, P2).burrowed, "drawn as it is");
}

/// At its cast, the refracting Shadebringer shimmers for its owner and for the player shown its refraction, the ring
/// at its brightest, fading; it is gone once the shimmer's time has passed, the Shadebringer still refracting.
#[test]
fn a_refracts_cast_shimmers_for_everyone_who_sees_the_unit() {
    let mut t = refracted(None);
    let shimmering = |t: &TestSim, player| {
        let sight = Sight::new(t.sim(), player, true);
        (shimmers(t.sim(), &sight, 0.0, &ClientTuning::BUILTIN).into_iter())
            .map(|shimmer| (shimmer.id, shimmer.alpha))
            .collect::<Vec<_>>()
    };
    let start = shimmering(&t, P1);
    assert_eq!(start.len(), 1);
    assert_eq!(start[0].0, ObjectId(1));
    assert_eq!(shimmering(&t, P2), start, "the enemy shown its refraction");
    t.step();
    let later = shimmering(&t, P1);
    assert!(later.len() == 1 && later[0].1 < start[0].1, "fading: {later:?}");
    t.run_until(2 + REFRACT_SHIMMER_TICKS);
    assert_eq!(shimmering(&t, P1), [], "gone");
    assert!(
        t.sim().object(ObjectId(1)).is_some_and(sc_sim::refract::holds),
        "still refracted"
    );
}
