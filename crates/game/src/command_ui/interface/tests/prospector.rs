//! The Prospector's panel, read from a game (`factions/gdo/units/prospector.md > Placeholder stats`): its W Reverse,
//! which awaits a point on the ground, where it backs to.

use bevy::math::Vec2;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Faction, PlayerId, SpawnAt};

use super::*;
use crate::command_ui::resolution::{MapTarget, target_order};

const PROSPECTOR: ObjectKind = ObjectKind::Prospector;
const P1: PlayerId = PlayerId(1);

/// The Prospector's DefaultState: Q Move, W Reverse, R Deploy into Outpost (a targeted deploy, which enters
/// placement) and X Stop, and nothing else, unarmed as it is. W awaits a target; a click on the ground gives it a
/// Reverse there, and it backs to the point, its facing kept.
#[test]
fn the_prospectors_w_reverses_it_to_a_clicked_point() {
    use ButtonLook::Common;
    use PanelCommand::{DeployAt, Move, Reverse, Stop};
    let start = Vec2::new(600.0, 600.0);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(P1, Faction::Gdo)
        .spawn(PROSPECTOR, Some(P1), SpawnAt::Point(start))
        .start();
    t.run_until(1);
    let one = Selection::new([(id(1), PROSPECTOR)]);
    let conditions = Conditions::of(t.sim(), P1, &one);
    let shown_panel = panel(&one, InterfaceState::DefaultState, &conditions);
    let c = PanelButton::Command;
    let w = slot(0, 1);
    assert_eq!(
        shown(&shown_panel),
        [
            (slot(0, 0), c(Move), Common),
            (w, c(Reverse), Common),
            (slot(0, 3), c(DeployAt(ObjectKind::Outpost)), Common),
            (slot(2, 1), c(Stop), Common),
        ]
    );
    assert_eq!(press(&shown_panel, w), SlotPress::AwaitTarget(Reverse));
    let behind = start - Vec2::new(256.0, 0.0);
    let order = target_order(Reverse, &MapTarget::ground(behind)).expect("the ground is a Reverse's target");
    assert_eq!(order, OrderKind::Reverse(behind));
    let facing = t.sim().object(id(1)).expect("the Prospector").facing;
    t.order_at(2, P1, &[id(1)], order, false);
    t.run_until(200);
    let o = t.sim().object(id(1)).expect("the Prospector");
    assert!(o.pos.distance(behind) < 8.0, "backed to the point: {}", o.pos);
    assert!(
        (o.facing - facing).abs() < 1e-3,
        "facing kept: {} to {}",
        facing,
        o.facing
    );
}
