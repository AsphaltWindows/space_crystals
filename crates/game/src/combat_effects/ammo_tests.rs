//! Ammo pips on the unit (`HpBar::ammo`): the owner's alone, with or without the HP bar
//! (`systems/controls/hud.md > Ammo display`).

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectKind, PlayerId, SpawnAt, Vec2};

use super::hp_bars;
use crate::fog::Sight;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// Player 1's Hornet, undamaged.
fn hornet() -> TestSim {
    ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Hornet, Some(P1), SpawnAt::Point(Vec2::new(800.0, 800.0)))
        .start()
}

/// The owner's Hornet shows its pips with no HP bar while it is undamaged and not selected, and with it when selected;
/// another player who sees it gets the HP bar when it is selected (a debug view) but never the pips.
#[test]
fn pips_show_to_the_owner_alone() {
    let t = hornet();
    let sim = t.sim();
    let bars = |player: PlayerId, selected: bool| {
        hp_bars(
            sim,
            &Sight::new(sim, player, false),
            1.0,
            &ClientTuning::BUILTIN,
            |_| selected,
        )
    };
    let own = bars(P1, false);
    assert_eq!(own.len(), 1);
    let (pips, full) = own[0].ammo.expect("ammo pips");
    assert!(full > 0 && pips == full);
    assert!(own[0].pips_only, "no HP bar for an undamaged, unselected aircraft");
    let own = bars(P1, true);
    assert!(own[0].ammo.is_some() && !own[0].pips_only);
    assert!(bars(P2, false).is_empty(), "no bar, no pips");
    let foe = bars(P2, true);
    assert_eq!(foe.len(), 1);
    assert!(foe[0].ammo.is_none(), "a foe's selection shows no pips");
}
