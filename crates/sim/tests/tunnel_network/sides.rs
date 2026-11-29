//! An Enter into a Tier 2 Tunnel by Side A from every side (`factions/syndicate/tunnels.md > Tunnel Network > Walking
//! in`), by each kind of mover (`systems/units.md`): a tracked vehicle (the Shadebringer and the surfaced Subterranean
//! Transport), a wheeled one that can't turn in place (the Assault Bike) and infantry (a Guard). Each unit comes at
//! [`base`]'s Tunnel head on from the north, along the Tunnel's face from the west and from the east, and from behind
//! it, the south, going round it: each goes in by the entry path.

use sc_sim::DebugCommand;

use super::*;

const SHADEBRINGER: ObjectKind = ObjectKind::Shadebringer;
const TRANSPORT: ObjectKind = ObjectKind::SubterraneanTransport;
const BIKE: ObjectKind = ObjectKind::AssaultBike;

/// Where each approach starts: head on, along the face from either end, and from behind.
const APPROACHES: [(&str, Vec2); 4] = [
    ("head on", Vec2::new(866.0, 300.0)),
    ("along the face from the west", Vec2::new(420.0, 600.0)),
    ("along the face from the east", Vec2::new(1400.0, 600.0)),
    ("from behind", Vec2::new(866.0, 1250.0)),
];

/// How the Enter of a `kind` of player 1's, spawned at `from` and sent onto [`base`]'s Tunnel at Tier 2, ends: in,
/// failed where it stopped, or still on its way.
fn outcome(kind: ObjectKind, from: Vec2) -> String {
    let mut t = base().start();
    t.without_auto_targeting()
        .debug_at(1, DebugCommand::SetTier { id: T1, tier: 2 })
        .spawn_unit_at(1, kind, P1, from) // 2
        .at(2, P1, enter(&[id(2)], T1));
    run_checked(&mut t, 2);
    while t.sim().tick() < 900 {
        if !entries(&t).is_empty() {
            return "in".into();
        }
        if !gave_up(&t).is_empty() {
            let o = t.sim().object(id(2)).expect("on the map");
            return format!("failed at {:.0}, facing {:.0}°", o.pos, o.facing.to_degrees());
        }
        step_checked(&mut t);
    }
    format!("still on its way at {:.0}", t.pos(2))
}

#[test]
fn every_mover_goes_in_from_every_side() {
    let mut wrong = Vec::new();
    for kind in [SHADEBRINGER, TRANSPORT, BIKE, GUARD] {
        for (approach, from) in APPROACHES {
            let end = outcome(kind, from);
            if end != "in" {
                wrong.push(format!("{kind:?} {approach}: {end}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
