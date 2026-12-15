//! The Relay on the panels, read from a game (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed
//! only)`, `factions/syndicate/units/prism.md > Panel`): the highlights, the click, the relaying Battery's panel and
//! the armed and the unarmed Prism's.

use bevy::math::Vec2;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, OrderKind, PlayerId, Reject, SU_PER_GU, SpawnAt};

use super::*;
use crate::command_ui::CursorTarget;
use crate::command_ui::indicators::relay::highlights;
use crate::command_ui::resolution::{
    MapTarget, PointerDisplay, capabilities, pointer_display_reaching, relay_reach, target_order,
};

const BATTERY: ObjectKind = ObjectKind::LaserBatteryDeployed;
const PRISM: ObjectKind = ObjectKind::Prism;
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const Y: f32 = 600.0;

fn scenario() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(48); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
}

fn awaiting() -> InterfaceState {
    InterfaceState::AwaitingTarget {
        pending: PanelCommand::Relay,
        queued: false,
    }
}

/// The deployed Battery's weapon Range, grid units: its reach, measured edge to edge (`crate::relay`'s in the sim).
fn range() -> f32 {
    let unit = BATTERY.def().unit.as_ref().expect("a unit");
    unit.attack.expect("its laser").range
}

/// Battery (1), a Prism (2) whose centre is its Range away (nearer, edge to edge), one (3) whose centre is 2 grid units
/// beyond that (beyond it, edge to edge) and one (4) its link range beyond the first, chained to it: the Relay's
/// highlights are the sim's own set (`Sim::relay_targets`), and only while the Relay awaits.
#[test]
fn the_highlights_are_the_prisms_the_sim_reaches_edge_to_edge() {
    let gu = SU_PER_GU;
    let link = PRISM
        .def()
        .unit
        .as_ref()
        .and_then(|unit| unit.relay)
        .expect("its relay part")
        .link_range;
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let mut t = scenario()
        .spawn(BATTERY, Some(P1), at(600.0, Y))
        .spawn(PRISM, Some(P1), at(600.0 + range() * gu, Y))
        .spawn(PRISM, Some(P1), at(600.0, Y + (range() + 2.0) * gu))
        .spawn(PRISM, Some(P1), at(600.0 + (range() + link) * gu, Y))
        .start();
    t.run_until(1);
    let selection = Selection::new([(id(1), BATTERY)]);
    let shown = highlights(t.sim(), P1, &selection, awaiting());
    assert_eq!(shown, t.sim().relay_targets(P1, &[id(1)]));
    assert_eq!(
        shown,
        [id(2), id(4)],
        "within the Range edge to edge yes, beyond it no, and the one chained to the first"
    );
    assert_eq!(highlights(t.sim(), P1, &selection, InterfaceState::DefaultState), []);
}

/// A click on a highlighted Prism gives `Relay { prism }`; any other target is invalid.
#[test]
fn a_click_on_a_highlighted_prism_gives_the_relay() {
    let on = |n| MapTarget {
        target: CursorTarget::FriendlyObject(id(n)),
        ..MapTarget::ground(Vec2::ZERO)
    };
    let reachable = [id(2)];
    assert!(relay_reach(PanelCommand::Relay, &on(2), &reachable));
    assert_eq!(
        target_order(PanelCommand::Relay, &on(2)),
        Some(OrderKind::Relay { prism: id(2) })
    );
    assert!(
        !relay_reach(PanelCommand::Relay, &on(3), &reachable),
        "a Prism out of reach"
    );
    assert!(!relay_reach(
        PanelCommand::Relay,
        &MapTarget::ground(Vec2::ZERO),
        &reachable
    ));
    assert!(
        relay_reach(PanelCommand::Move, &on(3), &reachable),
        "other commands are unjudged"
    );
    assert_eq!(target_order(PanelCommand::Relay, &MapTarget::ground(Vec2::ZERO)), None);
    assert!(PanelCommand::Relay.needs_target() && !PanelCommand::Relay.queues());
}

/// While the Relay awaits, the pointer shows Move over a Prism the Battery reaches and Inactive over one it doesn't,
/// from the sim's own set (`Sim::relay_targets`).
#[test]
fn the_pointer_shows_move_over_a_reachable_prism_and_inactive_over_another() {
    let gu = SU_PER_GU;
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let mut t = scenario()
        .spawn(BATTERY, Some(P1), at(600.0, Y))
        .spawn(PRISM, Some(P1), at(600.0 + range() * gu, Y))
        .spawn(PRISM, Some(P1), at(600.0, Y + (range() + 2.0) * gu))
        .start();
    t.run_until(1);
    let selection = Selection::new([(id(1), BATTERY)]);
    let units: Vec<_> = capabilities(&selection, &Modes::default())
        .into_iter()
        .map(|(_, u)| u)
        .collect();
    let reachable = highlights(t.sim(), P1, &selection, awaiting());
    assert_eq!(reachable, [id(2)]);
    let over = |n| MapTarget {
        target: CursorTarget::FriendlyObject(id(n)),
        ..MapTarget::ground(Vec2::ZERO)
    };
    let shown = |target: &MapTarget| pointer_display_reaching(awaiting(), &units, target, &reachable);
    assert_eq!(shown(&over(2)), PointerDisplay::Relay);
    assert_eq!(shown(&over(3)), PointerDisplay::Inactive, "a Prism out of reach");
    assert_eq!(shown(&over(1)), PointerDisplay::Inactive, "the Battery itself");
}

/// Battery (1), Prisms (2, 3) 7.5 GU apart, an enemy Peacekeeper (4) in the last one's Range; the Battery relays to the
/// last one from tick 2, and `until` has run.
fn relaying(until: u32) -> TestSim {
    let gu = SU_PER_GU;
    let at = |x: f32| SpawnAt::Point(Vec2::new(x, Y));
    let mut t = scenario()
        .spawn(BATTERY, Some(P1), at(600.0))
        .spawn(PRISM, Some(P1), at(600.0 + 7.5 * gu))
        .spawn(PRISM, Some(P1), at(600.0 + 15.0 * gu))
        .spawn(ObjectKind::Peacekeeper, Some(P2), at(600.0 + 20.0 * gu))
        .start();
    t.run_until(1);
    t.at(
        2,
        P1,
        Command::Order {
            units: vec![id(1)],
            kind: OrderKind::Relay { prism: id(3) },
            queue: false,
        },
    );
    t.run_until(until);
    t
}

fn panel_of(t: &TestSim, n: u32, kind: ObjectKind) -> Panel {
    let selection = Selection::new([(id(n), kind)]);
    let conditions = Conditions::of(t.sim(), P1, &selection);
    panel(&selection, InterfaceState::DefaultState, &conditions)
}

/// A Battery that doesn't relay offers Relay in C and no Stop Relaying; one that does adds Stop Relaying in V, which
/// gives a Stop, and its Amplify is live while the armed Prism has a target.
#[test]
fn the_relaying_batterys_panel_offers_stop_relaying_relay_and_amplify() {
    let mut idle = scenario()
        .spawn(BATTERY, Some(P1), SpawnAt::Point(Vec2::new(600.0, Y)))
        .start();
    idle.run_until(1);
    let shown = panel_of(&idle, 1, BATTERY);
    let (c, v) = (slot(2, 2), slot(2, 3));
    assert_eq!(
        shown.get(c).map(|s| s.button),
        Some(PanelButton::Command(PanelCommand::Relay))
    );
    assert_eq!(press(&shown, c), SlotPress::AwaitTarget(PanelCommand::Relay));
    assert_eq!(shown.get(v).map(|s| s.button), None, "not relaying: no Stop Relaying");
    let t = relaying(20);
    assert!(
        (t.sim().object(id(3)).unwrap().attack.as_ref()).is_some_and(|a| a.target.is_some()),
        "the armed Prism has a target"
    );
    let shown = panel_of(&t, 1, BATTERY);
    assert_eq!(
        shown.get(v).map(|s| s.button),
        Some(PanelButton::Command(PanelCommand::StopRelaying))
    );
    assert_eq!(shown.name(v).as_deref(), Some("Stop Relaying"));
    assert_eq!(shown.get(v).map(|s| s.label()), Some("Cancel"));
    assert_eq!(shown.get(v).map(|s| s.look), Some(ButtonLook::Common));
    assert_eq!(
        press(&shown, v),
        SlotPress::Issue(PanelCommand::StopRelaying, OrderKind::Stop)
    );
    assert_eq!(
        shown.get(slot(1, 3)).map(|s| s.look),
        Some(ButtonLook::Common),
        "Amplify is live"
    );
    assert_eq!(
        shown.get(c).map(|s| s.look),
        Some(ButtonLook::Common),
        "Relay picks another"
    );
}

/// Amplify is greyed with the gate's reason while the armed Prism has no target.
#[test]
fn amplify_is_greyed_while_the_armed_prism_has_no_target() {
    let mut t = relaying(1);
    t.at(2, P1, Command::Debug(sc_sim::DebugCommand::Remove { id: id(4) }));
    t.run_until(12);
    let shown = panel_of(&t, 1, BATTERY);
    let f = slot(1, 3);
    assert_eq!(shown.get(f).map(|s| s.look), Some(ButtonLook::Disabled));
    assert_eq!(
        shown.get(f).and_then(|s| s.why),
        Some(WhyUnavailable::Refused(Reject::NoRelayTarget))
    );
}

/// The armed Prism's panel has A Attack, which the unarmed one's lacks: Q Move, R Thrust, X Stop either way.
#[test]
fn the_armed_prism_has_a_attack_and_the_unarmed_one_has_not() {
    let t = relaying(20);
    let attack = slot(1, 0);
    let armed = panel_of(&t, 3, PRISM);
    assert_eq!(
        armed.get(attack).map(|s| s.button),
        Some(PanelButton::Command(PanelCommand::Attack))
    );
    assert_eq!(press(&armed, attack), SlotPress::AwaitTarget(PanelCommand::Attack));
    let unarmed = panel_of(&t, 2, PRISM);
    assert_eq!(unarmed.get(attack).map(|s| s.button), None, "chained, not armed");
    for shown in [&armed, &unarmed] {
        let q = (shown.get(slot(0, 0)), shown.get(slot(0, 3)), shown.get(slot(2, 1)));
        assert_eq!(
            [q.0, q.1, q.2].map(|s| s.map(|s| s.button)),
            [PanelCommand::Move, PanelCommand::Thrust, PanelCommand::Stop].map(|c| Some(PanelButton::Command(c)))
        );
    }
}
