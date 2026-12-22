//! The Syndicate's Tunnels on an Arena setup's screen (`core/arena.md > Setup`, What can be placed): the Tunnel, the
//! Null Chamber and the Vault in its palette; a placed Tunnel's tier chosen in the object panel as one undo step and
//! kept by the setup's file; the units its side's Network takes in, by the transit tiers, offered as the Tunnel's
//! occupants with no limit; and the sim's problems with their texts.

use bevy::prelude::*;
use sc_sim::{ArenaProblem, Faction, ObjectKind, TilePos};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::files;

use super::occupants::{HERE, ONE, add, holding, occupants, offered, structure, undo_depth};
use super::settings::{assert_warned, lit, panel_actions, select};
use super::{act, arena_dir, at, sides};

const TUNNEL: ObjectKind = ObjectKind::Tunnel;

fn tier(tier: u8) -> A {
    A::SetArenaTier {
        side: ONE,
        index: 0,
        tier,
    }
}

/// A setup with side 1 the Syndicate's and its Tunnel placed and selected.
fn tunnel() -> App {
    holding(Faction::Syndicate, TUNNEL)
}

/// The Syndicate's palette lists the Tunnel, the Null Chamber and the Vault, and the Tunnel is placed through it.
#[test]
fn the_palette_lists_the_tunnel_and_its_expansions() {
    let kinds: Vec<ObjectKind> = side_kinds(Faction::Syndicate).collect();
    for kind in [TUNNEL, ObjectKind::NullChamber, ObjectKind::Vault] {
        assert!(kinds.contains(&kind), "{kind:?} is in the palette");
    }
    let app = tunnel();
    assert_eq!(structure(&app).kind, TUNNEL);
}

/// A selected Tunnel shows its tier and sets it, 1 to 3, each change one undo step; Undo restores the tier, and the
/// button of the tier it is at is lit.
#[test]
fn a_tunnels_tier_is_set_in_the_panel() {
    let mut app = tunnel();
    assert_eq!(structure(&app).tunnel_tier(), Some(1));
    assert!(lit(&mut app, tier(1)));
    let depth = undo_depth(&app);
    act(&mut app, [tier(2)]);
    assert_eq!(structure(&app).tunnel_tier(), Some(2));
    assert!(lit(&mut app, tier(2)) && !lit(&mut app, tier(1)));
    assert_eq!(undo_depth(&app), depth + 1);
    act(&mut app, [tier(3)]);
    assert_eq!(structure(&app).tunnel_tier(), Some(3));
    act(&mut app, [A::Undo]);
    assert_eq!(structure(&app).tunnel_tier(), Some(2));
    act(&mut app, [tier(1)]);
    assert_eq!(structure(&app).tunnel_tier(), Some(1));
    select(&mut app, at(HERE.0, HERE.1));
    let buttons = panel_actions(&mut app);
    for n in 1..=3 {
        assert!(buttons.contains(&tier(n)), "a button for tier {n}");
    }
}

/// The setup's file keeps the tier and the Network's occupants.
#[test]
fn the_file_keeps_the_tier() {
    let mut app = tunnel();
    act(
        &mut app,
        [
            tier(2),
            add(ObjectKind::AssaultBike),
            A::SetName("Tiers".into()),
            A::Save,
        ],
    );
    let path = arena_dir(&app).join("tiers.json");
    let setup = files::load_arena(&path).expect("the file loads");
    let object = &setup.start.sides[0].objects[0];
    assert_eq!(object.tunnel_tier(), Some(2));
    assert_eq!(object.occupants.len(), 1);
}

/// The panel offers the Tunnel the units its side's Tunnels let through by their tier, with no capacity shown: an
/// Assault Bike with a tier-2 Tunnel, not with a tier-1 one; units go in without a limit and come out.
#[test]
fn the_network_takes_the_units_its_tier_lets_through() {
    let mut app = tunnel();
    let bike = ObjectKind::AssaultBike;
    assert!(!offered(&mut app).contains(&bike), "no vehicle at tier 1");
    assert!(offered(&mut app).contains(&ObjectKind::Agent), "infantry at tier 1");
    act(&mut app, [add(bike)]);
    assert_warned(&app, &ArenaProblem::NoTransit.to_string());
    assert!(occupants(&app).is_empty());

    act(&mut app, [tier(2)]);
    assert!(offered(&mut app).contains(&bike), "a vehicle at tier 2");
    let agent = ObjectKind::Agent;
    act(&mut app, [add(bike), add(agent), add(agent), add(agent)]);
    assert_eq!(occupants(&app).len(), 4);
    let first = A::RemoveArenaOccupant {
        side: ONE,
        index: 0,
        occupant: 0,
    };
    act(&mut app, [first]);
    assert_eq!(occupants(&app).len(), 3);
}

/// A Null Chamber outside the Tunnel Area of every Tunnel of its side, or in the area of one below tier 2, is refused
/// with the sim's reason (the Tunnel is 4 tiles square, centred on the press, its area 2 tiles wide at tier 1 and 3 at
/// tier 2); in an area of a tier-2 Tunnel, it is placed.
#[test]
fn a_null_chamber_stands_in_the_area_of_a_tunnel_of_tier_2() {
    let mut app = tunnel();
    let (x, y) = HERE;
    let place = |dx| {
        [
            A::SetSideKind(ONE, ObjectKind::NullChamber),
            A::Press(at(x + dx, y)),
            A::Release,
        ]
    };
    act(&mut app, place(8));
    assert_warned(&app, &ArenaProblem::NoTunnelArea.to_string());
    assert_eq!(sides(&app).sides[0].objects.len(), 1);
    act(&mut app, place(3));
    let too_low = ArenaProblem::TunnelTooLow {
        tier: 2,
        has: 1,
        at: TilePos::new(x - 1, y - 1),
    };
    assert_warned(&app, &too_low.to_string());
    assert_eq!(sides(&app).sides[0].objects.len(), 1);
    act(&mut app, [tier(2)]);
    act(&mut app, place(3));
    assert_eq!(sides(&app).sides[0].objects.len(), 2);
}
