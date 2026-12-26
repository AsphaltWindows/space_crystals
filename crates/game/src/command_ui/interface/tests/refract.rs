//! Refract's key, R, on the Assault Bike's, the Specter's, the Phantom's and the Shadebringer's panels
//! (`factions/syndicate/units/{assault_bike,specter,phantom,shadebringer}.md`; `systems/mechanics/refract.md > Rules`),
//! read from a game: what it shows, what greys it (`core/tech_and_research.md > Research buttons`), and where a press
//! goes.

use bevy::math::Vec2;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect, TRANSIT_DELAY_TICKS};
use sc_sim::network::door_lift;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, PlayerId, Reject, SpawnAt, Tech, TilePos, TunnelCommand, refract,
};

use super::*;
use crate::command_ui::feedback::unavailable_text;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const SHADEBRINGER: ObjectKind = ObjectKind::Shadebringer;
const PHANTOM: ObjectKind = ObjectKind::Phantom;
const REFRACT: PanelCommand = PanelCommand::CastSelf(OnSelfEffect::Refract);
const CAST: Ability = Ability::CastSelf {
    spell: OnSelfEffect::Refract,
};

/// R.
fn r() -> CommandSlot {
    slot(0, 3)
}

/// Player 1's two Shadebringers (1, 2), Phantom (3), Shield Battery (4), Assault Bike (6) and Specter (7), and player
/// 2's Psion (5), on a flat map, auto-targeting off; tick 1 has run, without the Refract research.
fn unresearched() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(32); 32].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Colonists)
        .spawn(SHADEBRINGER, Some(P1), SpawnAt::Point(Vec2::new(600.0, 600.0)))
        .spawn(SHADEBRINGER, Some(P1), SpawnAt::Point(Vec2::new(600.0, 800.0)))
        .spawn(PHANTOM, Some(P1), SpawnAt::Point(Vec2::new(1000.0, 1000.0)))
        .spawn(
            ObjectKind::ShieldBattery,
            Some(P1),
            SpawnAt::Point(Vec2::new(600.0, 450.0)),
        )
        .spawn(ObjectKind::Psion, Some(P2), SpawnAt::Point(Vec2::new(792.0, 600.0)))
        .spawn(
            ObjectKind::AssaultBike,
            Some(P1),
            SpawnAt::Point(Vec2::new(1400.0, 1400.0)),
        )
        .spawn(ObjectKind::Specter, Some(P1), SpawnAt::Point(Vec2::new(1600.0, 1600.0)))
        .start();
    t.without_auto_targeting();
    t.grant_at(1, P1, Tech::StasisShield);
    t.run_until(1);
    t
}

/// [`unresearched`] with the Refract researched in tick 2, which has run.
fn field() -> TestSim {
    let mut t = unresearched();
    t.grant_at(2, P1, Tech::Refract);
    t.run_until(2);
    t
}

/// `selection`'s DefaultState panel in `t`, player 1's.
fn panel_of(t: &TestSim, selection: &Selection) -> Panel {
    let conditions = Conditions::of(t.sim(), P1, selection);
    panel(selection, InterfaceState::DefaultState, &conditions)
}

/// Why the R of the Shadebringer (1) alone is greyed in `t`.
fn shadebringers_d(t: &TestSim) -> Option<WhyUnavailable> {
    let one = Selection::new([(id(1), SHADEBRINGER)]);
    panel_of(t, &one).get(r()).and_then(|shown| shown.why)
}

fn refracted(t: &TestSim, unit: ObjectId) -> bool {
    t.sim().object(unit).is_some_and(refract::holds)
}

/// R is Refract on the Assault Bike's, the Specter's, the Phantom's and the Shadebringer's panels, `Refr.`, live once
/// researched, casting at once; D stays the Assault Bike's and the Specter's Attack Ground, is greyed on the Phantom
/// (its laser can't target the ground) and empty on the Shadebringer; the Specter's F stays Return to Base.
#[test]
fn r_is_refract_on_the_four_panels() {
    let t = field();
    let d = slot(1, 2);
    for (unit, kind) in [
        (1, SHADEBRINGER),
        (3, PHANTOM),
        (6, ObjectKind::AssaultBike),
        (7, ObjectKind::Specter),
    ] {
        let one = Selection::new([(id(unit), kind)]);
        let now = panel_of(&t, &one);
        let shown = now.get(r()).expect("its R");
        assert_eq!(
            (shown.button, shown.look, shown.why),
            (PanelButton::Command(REFRACT), ButtonLook::Common, None),
            "{kind:?}"
        );
        assert_eq!((shown.label(), now.name(r()).as_deref()), ("Refr.", Some("Refract")));
        assert_eq!(press(&now, r()), SlotPress::UseAbility(REFRACT, CAST));
        let at_d = now.get(d).map(|shown| (shown.button, shown.why));
        let attack_ground = PanelButton::Command(PanelCommand::AttackGround);
        match kind {
            SHADEBRINGER => assert_eq!(at_d, None, "{kind:?}"),
            PHANTOM => assert_eq!(
                at_d,
                Some((attack_ground, Some(WhyUnavailable::NotForThisType))),
                "{kind:?}"
            ),
            _ => assert_eq!(at_d, Some((attack_ground, None)), "{kind:?}"),
        }
    }
    assert!(!REFRACT.needs_target() && !REFRACT.instance_only());
    let specter = Selection::new([(id(7), ObjectKind::Specter)]);
    let f = panel_of(&t, &specter).get(slot(1, 3)).map(|shown| shown.button);
    assert_eq!(f, Some(PanelButton::Command(PanelCommand::ReturnToBase)));
}

/// Before its research, R is greyed `Requires Refract`; once researched, it is live.
#[test]
fn r_is_greyed_until_refract_is_researched() {
    let gated = WhyUnavailable::Refused(Reject::RequiresTech(Tech::Refract));
    assert_eq!(shadebringers_d(&unresearched()), Some(gated));
    assert_eq!(unavailable_text(gated), "Requires Refract");
    assert_eq!(shadebringers_d(&field()), None);
}

/// Disabled by player 2's Psion, the Shadebringer's R is greyed `Cannot act while disabled`; beside the other one, it
/// is live, the other casting.
#[test]
fn r_is_greyed_while_disabled() {
    let mut t = field();
    let disable = Ability::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(1),
    };
    t.ability_at(3, P2, &[id(5)], disable).run_until(3);
    assert!(t.sim().object(id(1)).is_some_and(sc_sim::disabled::holds), "disabled");
    let why = shadebringers_d(&t).expect("greyed");
    assert_eq!(why, WhyUnavailable::Refused(Reject::Disabled));
    assert_eq!(unavailable_text(why), "Cannot act while disabled");
    let two = Selection::new([(id(1), SHADEBRINGER), (id(2), SHADEBRINGER)]);
    assert_eq!(panel_of(&t, &two).get(r()).and_then(|shown| shown.why), None);
}

/// Held in stasis by player 1's Shield Battery (its 100 energy by tick 2185, its cabin turning to it), the
/// Shadebringer's R is greyed `Cannot act in stasis`.
#[test]
fn r_is_greyed_in_stasis() {
    let mut t = field();
    let shield = Ability::CastOn {
        spell: OnUnitEffect::Stasis,
        target: id(1),
    };
    t.ability_at(2185, P1, &[id(4)], shield).run_until(2201);
    assert!(t.sim().object(id(1)).is_some_and(sc_sim::stasis::holds), "in stasis");
    let why = shadebringers_d(&t).expect("greyed");
    assert_eq!(why, WhyUnavailable::Refused(Reject::InStasis));
    assert_eq!(unavailable_text(why), "Cannot act in stasis");
}

/// A press with two Shadebringers and the Phantom selected goes to all three, and each refracts in the next tick.
#[test]
fn a_press_refracts_every_selected_unit_at_once() {
    let mut t = field();
    let three = Selection::new([(id(1), SHADEBRINGER), (id(2), SHADEBRINGER), (id(3), PHANTOM)]);
    let now = panel_of(&t, &three);
    assert_eq!(now.get(r()).map(|shown| shown.look), Some(ButtonLook::Common));
    assert_eq!(press(&now, r()), SlotPress::UseAbility(REFRACT, CAST));
    let units = recipients(&three, REFRACT);
    assert_eq!(units, [id(1), id(2), id(3)]);
    t.at(3, P1, Command::Ability { units, ability: CAST }).run_until(3);
    assert!(
        [1, 2, 3].map(|n| refracted(&t, id(n))) == [true; 3],
        "all three refract"
    );
}

/// Player 1's Phantom (2), granted Refract, sent into player 1's Tier 3 Tunnel (1) and ejected: its R is greyed
/// `Cannot cast at an air door` while it descends into the air entry door and while it rises out of the exit door, and
/// live once it flies.
#[test]
fn the_phantoms_r_is_greyed_at_the_air_doors() {
    let (tunnel, craft) = (id(1), id(2));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: tunnel, tier: 3 });
    t.spawn_unit_at(1, PHANTOM, P1, Vec2::new(500.0, 500.0));
    t.grant_at(1, P1, Tech::Refract);
    t.order_at(2, P1, &[craft], sc_sim::OrderKind::Enter(tunnel), false);
    t.run_until(2);
    let one = Selection::new([(craft, PHANTOM)]);
    let why = |t: &TestSim| panel_of(t, &one).get(r()).and_then(|shown| shown.why);
    let at_door = |t: &TestSim| t.sim().object(craft).is_some_and(|o| door_lift(o).is_some());
    let air_door = WhyUnavailable::Refused(Reject::AtAirDoor);
    let at_air_door = Some(air_door);
    let mut descent = 0;
    while t.sim().held_unit(craft).is_none() {
        assert!(t.sim().tick() < 600, "it goes in");
        let want = if at_door(&t) { at_air_door } else { None };
        assert_eq!(why(&t), want, "tick {}", t.sim().tick());
        descent += u32::from(at_door(&t));
        t.step();
    }
    assert!(descent > 0, "it descended");
    let came = t.sim().held_unit(craft).expect("inside").since;
    let out = (came + TRANSIT_DELAY_TICKS).max(t.sim().tick() + 1);
    let eject = Command::Tunnel {
        tunnel,
        command: TunnelCommand::Eject { kind: PHANTOM },
    };
    t.at(out, P1, eject).run_until(out);
    let mut rise = 0;
    while at_door(&t) {
        assert!(rise < 100, "it rises out");
        assert_eq!(why(&t), at_air_door, "rising");
        rise += 1;
        t.step();
    }
    assert!(rise > 0, "it rose");
    assert_eq!(why(&t), None, "flying");
    assert_eq!(unavailable_text(air_door), "Cannot cast at an air door");
}
