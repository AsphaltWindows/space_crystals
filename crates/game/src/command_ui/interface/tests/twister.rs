//! The Twister's panel and its mine's, read from a game (`factions/gdo/units/twister.md > Mines`): what the gate says
//! greys R, Lay Mine, and F, Buy Mine, and when V, Cancel Purchase, shows.

use bevy::math::Vec2;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, DebugCommand, Faction, PlayerId, SpawnAt};

use super::*;
use crate::command_ui::feedback::{MINES_FULL_TEXT, STOCK_EMPTY_TEXT, unavailable_text};

const TWISTER: ObjectKind = ObjectKind::Twister;
const MINE: ObjectKind = ObjectKind::Mine;
const P1: PlayerId = PlayerId(1);
const LAY: PanelCommand = PanelCommand::LayMine;
const BUY: PanelCommand = PanelCommand::Buy(MINE);
const CANCEL: PanelCommand = PanelCommand::CancelPurchase;

/// Player 1's Twister (1) on a flat map, and 1000 Space Crystals; tick 1 has run.
fn field() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(P1, Faction::Gdo)
        .spawn(TWISTER, Some(P1), SpawnAt::Point(Vec2::new(600.0, 600.0)))
        .start();
    let bank = DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, bank);
    t.run_until(1);
    t
}

fn panel_of(t: &TestSim, selection: &Selection) -> Panel {
    let conditions = Conditions::of(t.sim(), P1, selection);
    panel(selection, InterfaceState::DefaultState, &conditions)
}

fn why(panel: &Panel, slot: CommandSlot) -> Option<&'static str> {
    panel.get(slot).and_then(|shown| shown.why).map(unavailable_text)
}

/// With its three mines in stock the Twister's R, Lay Mine, is live and its F, Buy Mine, greyed for the full stock; R
/// awaits a point and queues. With the stock empty (three laid) R is greyed for it and F is live. The mine's panel is
/// empty, and mines group as one type. V, Cancel Purchase, shows only while a purchase runs.
#[test]
fn the_twisters_r_lays_a_mine_and_f_buys_the_next() {
    let mut t = field();
    let one = Selection::new([(id(1), TWISTER)]);
    let (r, f, v) = (slot(0, 3), slot(1, 3), slot(2, 3));
    let start = panel_of(&t, &one);
    assert_eq!(start.get(r).map(|shown| shown.button), Some(PanelButton::Command(LAY)));
    assert_eq!(start.get(f).map(|shown| shown.button), Some(PanelButton::Command(BUY)));
    assert_eq!(why(&start, r), None);
    assert_eq!(why(&start, f), Some(MINES_FULL_TEXT));
    assert!(start.get(v).is_none(), "nothing bought");
    assert_eq!(
        [r, f].map(|at| start.name(at)),
        [Some("Lay Mine".into()), Some("Buy Mine".into())]
    );
    assert!(LAY.needs_target() && LAY.queues() && !BUY.needs_target());
    assert_eq!(BUY.ability(), Some(Ability::Buy));
    let point = Vec2::new(700.0, 640.0);
    for _ in 0..3 {
        let tick = t.sim().tick() + 1;
        let command = Command::Order {
            units: vec![id(1)],
            kind: OrderKind::LayMine(point),
            queue: true,
        };
        t.at(tick, P1, command);
    }
    t.run_until(900);
    let empty = panel_of(&t, &one);
    assert_eq!(why(&empty, r), Some(STOCK_EMPTY_TEXT));
    assert_eq!(why(&empty, f), None);
    assert!(empty.get(v).is_none(), "nothing bought");
    let tick = t.sim().tick() + 1;
    let buy = Command::Ability {
        units: vec![id(1)],
        ability: Ability::Buy,
    };
    t.at(tick, P1, buy);
    t.run_until(tick);
    let buying = panel_of(&t, &one);
    assert_eq!(
        buying.get(v).map(|shown| shown.button),
        Some(PanelButton::Command(CANCEL))
    );
    assert_eq!(buying.name(v), Some("Cancel Purchase".into()));
    assert_eq!(why(&buying, v), None);
    assert_eq!(CANCEL.ability(), Some(Ability::CancelPurchase));
    let mine = Selection::new([(id(2), MINE)]);
    assert!(shown(&panel_of(&t, &mine)).is_empty());
    assert_eq!(Selection::new([(id(2), MINE), (id(3), MINE)]).groups().len(), 1);
}
