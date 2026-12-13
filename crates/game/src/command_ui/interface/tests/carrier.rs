//! The Carrier's panel as plain data, read from a game (`factions/colonists/units/carrier.md > Placeholder stats`): its
//! F, Launch Talons, in place of a carrier's Unload All, greyed while no Talon is aboard.

use bevy::math::Vec2;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, PlayerId, SpawnAt};

use super::*;
use crate::command_ui::feedback::{NOTHING_INSIDE_TEXT, unavailable_text};

const CARRIER: ObjectKind = ObjectKind::Carrier;
const P1: PlayerId = PlayerId(1);
const LAUNCH: PanelCommand = PanelCommand::LaunchTalons;

/// Player 1's Carriers (1 and 2) and Talon (3) on a flat map; tick 1 has run.
fn field() -> TestSim {
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(32); 32].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(CARRIER, Some(P1), point(600.0, 600.0))
        .spawn(CARRIER, Some(P1), point(1200.0, 600.0))
        .spawn(ObjectKind::Talon, Some(P1), point(600.0, 800.0))
        .start();
    t.run_until(1);
    t
}

/// `selection`'s DefaultState panel in `t`.
fn panel_of(t: &TestSim, selection: &Selection) -> Panel {
    let conditions = Conditions::of(t.sim(), P1, selection);
    panel(selection, InterfaceState::DefaultState, &conditions)
}

/// The Carrier's DefaultState: the BasicCombatUnit's with no attack command (its W Reverse not offered, a
/// HoverCraft) and F Launch Talons, `Launch`. Empty, F is greyed as the gate would refuse it (`Reject::NothingInside`),
/// which pressing it says; with a Talon aboard, F awaits a target, an order that Shift queues, to every Carrier of the
/// ActiveGroup.
#[test]
fn the_carriers_f_launches_its_talons_greyed_while_it_is_empty() {
    use ButtonLook::{Common, Disabled, Unavailable};
    use PanelCommand::{HoldPosition, Move, Patrol, Reverse, Stop};
    let mut t = field();
    let one = Selection::new([(id(1), CARRIER)]);
    let empty = panel_of(&t, &one);
    let c = PanelButton::Command;
    let f = slot(1, 3);
    assert_eq!(
        shown(&empty),
        [
            (slot(0, 0), c(Move), Common),
            (slot(0, 1), c(Reverse), Unavailable),
            (slot(0, 2), c(HoldPosition), Common),
            (slot(1, 1), c(Patrol), Common),
            (f, c(LAUNCH), Disabled),
            (slot(2, 1), c(Stop), Common),
        ]
    );
    let greyed = empty.get(f).unwrap();
    assert_eq!(greyed.why.map(unavailable_text), Some(NOTHING_INSIDE_TEXT));
    assert_eq!(
        (greyed.label(), empty.name(f)),
        ("Launch", Some("Launch Talons".into()))
    );
    assert_eq!(press(&empty, f), SlotPress::Nothing);

    let enter = Command::Order {
        units: vec![id(3)],
        kind: OrderKind::Enter(id(1)),
        queue: false,
    };
    t.at(2, P1, enter);
    for _ in 0..400 {
        if !t.sim().passengers(id(1)).is_empty() {
            break;
        }
        t.step();
    }
    assert_eq!(t.sim().passengers(id(1)).len(), 1, "the Talon boarded");
    let loaded = panel_of(&t, &one);
    assert_eq!(loaded.get(f).map(|shown| (shown.look, shown.why)), Some((Common, None)));
    assert_eq!(press(&loaded, f), SlotPress::AwaitTarget(LAUNCH));
    assert!(LAUNCH.needs_target() && LAUNCH.queues() && !LAUNCH.instance_only());
    let two = Selection::new([(id(1), CARRIER), (id(2), CARRIER)]);
    assert_eq!(recipients(&two, LAUNCH), [id(1), id(2)]);
}

/// The Star Portal's W trains the Carrier (`factions/colonists/structures/star_portal.md > Produces:`), its Unit
/// Prerequisite a Navigation Spire (`factions/colonists/units/carrier.md`'s header): player 1's Star Portal (1), its
/// crystals banked, shows W greyed with `Requires a Navigation Spire` until one stands, then ready.
#[test]
fn the_star_portals_w_awaits_a_navigation_spire() {
    use sc_sim::{DebugCommand, ProductionCommand, TilePos};
    let start = |spire: bool| {
        let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
        let mut b = ScenarioBuilder::new(&vec![".".repeat(50); 24].join("\n"))
            .faction(P1, Faction::Colonists)
            .spawn(ObjectKind::StarPortal, Some(P1), tile(12, 6))
            .spawn(ObjectKind::EgressNode, Some(P1), tile(1, 1))
            .spawn(ObjectKind::EgressNode, Some(P1), tile(1, 6));
        if spire {
            b = b.spawn(ObjectKind::NavigationSpire, Some(P1), tile(30, 6));
        }
        let mut t = b.start();
        let bank = DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        };
        t.debug_at(1, bank);
        t.run_until(3);
        t
    };
    let portal = Selection::new([(id(1), ObjectKind::StarPortal)]);
    let w = slot(0, 1);
    let shown = |t: &TestSim| {
        let panel = panel_of(t, &portal);
        let shown = panel.get(w).expect("W");
        (shown.look, shown.why.map(unavailable_text), press(&panel, w))
    };
    assert_eq!(
        shown(&start(false)),
        (
            ButtonLook::Disabled,
            Some("Requires a Navigation Spire"),
            SlotPress::Nothing
        )
    );
    let train = SlotPress::Produce(PanelCommand::Train(CARRIER), ProductionCommand::Train(CARRIER));
    assert_eq!(shown(&start(true)), (ButtonLook::Common, None, train));
}
