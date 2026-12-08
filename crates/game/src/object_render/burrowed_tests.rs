//! A burrowed unit's outline (`MeshKey::burrowed`): to its owner, and to another player only while it is detected.

use bevy::color::Alpha;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectKind, PlayerId, SpawnAt, Vec2};

use super::{MeshKey, units};
use crate::fog::Sight;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn with(kind: ObjectKind) -> TestSim {
    ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(800.0, 800.0)))
        .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(Vec2::new(860.0, 800.0)))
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
