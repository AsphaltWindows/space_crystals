//! The Pilgrim's panel and the Airstrip's W (`factions/cults/units/pilgrim.md > Carrying`, `> Placeholder stats`): R
//! Drop (targeted, queueable, greyed only for a unit with no Paradrop), F Unload All (greyed while the gate refuses it:
//! nothing aboard, not docked), and the Airstrip's W, "Build Pilgrim", greyed without a Scrap Hangar.

use bevy::math::Vec2;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, PlayerId, RecruitKind, SpawnAt, TilePos};

use super::*;
use crate::command_ui::feedback::{NOT_DOCKED_TEXT, unavailable_text};

const P1: PlayerId = PlayerId(1);
const PILGRIM: ObjectKind = ObjectKind::Pilgrim;

/// Player 1's Airstrip (1) on tiles (12, 10) to (15, 11), a Storage (2), a Pilgrim (3) in the air, two Militants (4, 5)
/// by the runway, two Recruits (6, 7), and, with `hangar`, a Scrap Hangar (8); tick 1 has run.
fn field(hangar: bool) -> TestSim {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut scenario = ScenarioBuilder::new(&vec![".".repeat(30); 22].join("\n"))
        .faction(P1, Faction::Cults)
        .faction(PlayerId(2), Faction::Cults)
        .spawn(ObjectKind::Airstrip, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(PILGRIM, Some(P1), SpawnAt::Point(Vec2::new(1400.0, 300.0)))
        .spawn(ObjectKind::Militant, Some(P1), SpawnAt::Point(Vec2::new(1150.0, 700.0)))
        .spawn(ObjectKind::Militant, Some(P1), SpawnAt::Point(Vec2::new(1150.0, 740.0)))
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(1150.0, 660.0)))
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(1150.0, 780.0)));
    if hangar {
        scenario = scenario.spawn(ObjectKind::ScrapHangar, Some(P1), tile(2, 8));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    let bank = sc_sim::DebugCommand::SetResources {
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

fn order(t: &mut TestSim, units: &[u32], kind: OrderKind) {
    let tick = t.sim().tick() + 1;
    let units = units.iter().map(|&n| id(n)).collect();
    t.at(
        tick,
        P1,
        Command::Order {
            units,
            kind,
            queue: false,
        },
    );
    t.run_until(tick);
}

fn panel_of(t: &TestSim, selection: &Selection, state: InterfaceState) -> Panel {
    panel(selection, state, &Conditions::of(t.sim(), P1, selection))
}

/// The Pilgrim's DefaultState: Q Move, E Hold Position, R Drop (awaits a point, queueable), F Unload All, X Stop. R is
/// live even with nothing aboard; F is greyed while nothing is aboard, and, loaded and in flight, "Not docked".
#[test]
fn the_pilgrims_panel_drops_anywhere_and_unloads_only_while_docked() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{Drop, HoldPosition, Move, Stop, UnloadAll};
    let mut t = field(false);
    let one = Selection::new([(id(3), PILGRIM)]);
    let c = PanelButton::Command;
    let (r, f) = (slot(0, 3), slot(1, 3));
    let empty = panel_of(&t, &one, InterfaceState::DefaultState);
    assert_eq!(
        shown(&empty),
        [
            (slot(0, 0), c(Move), Common),
            (slot(0, 2), c(HoldPosition), Common),
            (r, c(Drop), Common),
            (f, c(UnloadAll), Disabled),
            (slot(2, 1), c(Stop), Common),
        ]
    );
    assert_eq!(InterfaceTemplate::of(PILGRIM), Some(InterfaceTemplate::Pilgrim));
    assert_eq!(press(&empty, r), SlotPress::AwaitTarget(Drop));
    assert!(Drop.needs_target() && Drop.queues());
    assert_eq!(empty.name(r).as_deref(), Some("Paradrop"));
    // Docked with two Militants aboard: F is live.
    order(&mut t, &[3], OrderKind::Land(id(1)));
    while !t.sim().object(id(3)).is_some_and(sc_sim::landing::down) {
        assert!(t.sim().tick() < 3000, "it lands");
        t.step();
    }
    order(&mut t, &[4, 5], OrderKind::Enter(id(3)));
    while t.sim().passengers(id(3)).len() < 2 {
        assert!(t.sim().tick() < 3000, "they board");
        t.step();
    }
    let docked = panel_of(&t, &one, InterfaceState::DefaultState);
    assert_eq!(docked.get(f).map(|b| b.look), Some(Common));
    assert_eq!(docked.get(r).map(|b| b.look), Some(Common));
    // In flight again, loaded: F is greyed "Not docked", R still live.
    order(
        &mut t,
        &[3],
        OrderKind::Move(sc_sim::Target::Point(Vec2::new(300.0, 300.0))),
    );
    let flying = panel_of(&t, &one, InterfaceState::DefaultState);
    let shown_f = flying.get(f).unwrap();
    assert_eq!(shown_f.look, Disabled);
    assert_eq!(shown_f.why.map(unavailable_text), Some(NOT_DOCKED_TEXT));
    assert_eq!(flying.get(r).map(|b| b.look), Some(Common));
}

/// The Airstrip's KindMenu: W is "Build Pilgrim" (Q the Sparrow's), greyed "Requires a Scrap Hangar" without one and
/// live with one, two Recruits being in its pool.
#[test]
fn the_airstrips_w_builds_a_pilgrim_once_there_is_a_scrap_hangar() {
    use ButtonLook::{Common, Disabled};
    let airstrip = Selection::new([(id(1), ObjectKind::Airstrip)]);
    let w = slot(0, 1);
    for (hangar, look) in [(false, Disabled), (true, Common)] {
        let mut t = field(hangar);
        order(&mut t, &[6, 7], OrderKind::Enter(id(1)));
        while t.sim().held_in(id(1)).len() < 2 {
            assert!(t.sim().tick() < 600, "they are in");
            t.step();
        }
        let menu = panel_of(&t, &airstrip, InterfaceState::KindMenu(RecruitKind::Plain));
        let button = menu.get(w).expect("W");
        assert_eq!(button.look, look, "hangar: {hangar}");
        assert_eq!(menu.name(w).as_deref(), Some("Build Pilgrim"));
        assert_eq!(
            button.why.is_some(),
            !hangar,
            "greyed with a reason only without a Scrap Hangar"
        );
    }
}
