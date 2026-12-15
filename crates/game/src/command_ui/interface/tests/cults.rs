//! The Cults' panels as plain data: the Recruitment Hall's, read from a game, which has no X; the Armory's: a kind of
//! Recruit first, then its KindMenu, each command to the one Armory Tabbed to; the Gunworks', the Temple's keys over
//! its own research; the Grease Pit's and the Scrap Hangar's, empty; and the Garrison's, its Eject All. The Armory's panel in a game, its counts and its
//! presses, is `crates/game/tests/commands/armory.rs`'s.

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Faction, HoldCommand, PlayerId, RecruitKind, SpawnAt, TilePos};

use super::*;
use crate::command_ui::feedback::unavailable_text;
use crate::selection::GroupType;

const HALL: ObjectKind = ObjectKind::RecruitmentHall;
const ARMORY: ObjectKind = ObjectKind::Armory;
const MILITANT: ObjectKind = ObjectKind::Militant;
const GUNNER: ObjectKind = ObjectKind::Gunner;

/// The buttons of `panel` with their counts (the Altar's tests' too, `super::altar`).
pub(super) fn counted(panel: &Panel) -> Vec<(CommandSlot, PanelButton, ButtonLook, Option<u32>)> {
    panel
        .slots()
        .filter_map(|(slot, shown)| shown.map(|s| (slot, s.button, s.look, s.count)))
        .collect()
}

/// `factions/cults/structures/recruitment_hall.md > ObjectInterfaceState[RecruitmentHall]`: C Set Rally Point alone,
/// with no Train, as the Hall recruits by itself (`factions/cults/structures/recruitment_hall.md > Production
/// Behavior`), and no X, before its first step or with a Recruit in production: X's slot is empty and its key does
/// nothing. C awaits its target, and the Hall's right-click sets the rally point (its Production template).
#[test]
fn the_hall_has_c_alone_and_no_x() {
    use ButtonLook::Common;
    use PanelCommand::SetRallyPoint;
    let player = PlayerId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(player, Faction::Cults)
        .spawn(HALL, Some(player), SpawnAt::Tile(TilePos::new(8, 8)))
        .start();
    let hall = Selection::new([(id(1), HALL)]);
    let (x, c) = (CommandSlot::CANCEL_PRODUCTION, CommandSlot::RALLY_POINT);
    let command = PanelButton::Command;
    for ticks in [0, 1, 100] {
        t.run(ticks);
        let shown_now = panel(
            &hall,
            InterfaceState::DefaultState,
            &Conditions::of(t.sim(), player, &hall),
        );
        assert_eq!(
            shown(&shown_now),
            [(c, command(SetRallyPoint), Common)],
            "tick {}",
            t.sim().tick()
        );
        assert_eq!(shown_now.get(x), None);
        assert_eq!(press(&shown_now, x), SlotPress::Nothing);
        assert_eq!(press(&shown_now, c), SlotPress::AwaitTarget(SetRallyPoint));
    }
    assert!(t.sim().production_status(id(1)).is_some(), "a Recruit in production");
    assert_eq!(InterfaceTemplate::of(HALL), Some(InterfaceTemplate::Production));
}

/// `factions/cults/structures/armory.md > ObjectInterfaceState[Armory]` and `factions/cults/structures/README.md >
/// Choosing Recruits, Release and Eject All`: DefaultState has the four kinds in Q, W, E and R (each enters its
/// KindMenu), A Eject All, C Set Rally Point and X Cancel Production. Each kind's button shows its count of free
/// Recruits inside, greyed if there are none, saying so; a kind with some opens its KindMenu, A ejects at once, X
/// cancels at once and C awaits the rally point.
#[test]
fn the_armory_picks_a_kind_of_recruit_first() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, EjectAll, KindMenu, SetRallyPoint};
    use RecruitKind::{Both, Constitution, Metabolism, Plain};
    let armory = Selection::new([(id(1), ARMORY)]);
    let conditions = Conditions::default().with_pool([2, 1, 0, 0]);
    let default = panel(&armory, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    let (x, c) = (CommandSlot::CANCEL_PRODUCTION, CommandSlot::RALLY_POINT);
    assert_eq!(
        counted(&default),
        [
            (slot(0, 0), command(KindMenu(Plain)), Common, Some(2)),
            (slot(0, 1), command(KindMenu(Constitution)), Common, Some(1)),
            (slot(0, 2), command(KindMenu(Metabolism)), Disabled, Some(0)),
            (slot(0, 3), command(KindMenu(Both)), Disabled, Some(0)),
            (slot(1, 0), command(EjectAll), Common, None),
            (x, command(CancelProduction), Common, None),
            (c, command(SetRallyPoint), Common, None),
        ]
    );
    let labels = [slot(0, 0), slot(0, 1), slot(1, 0)].map(|slot| default.get(slot).unwrap().label());
    assert_eq!(labels, ["Plain", "Const.", "Eject"]);
    assert_eq!(press(&default, slot(0, 1)), SlotPress::OpenKindMenu(Constitution));
    assert_eq!(press(&default, slot(0, 2)), SlotPress::Nothing);
    let why = default.get(slot(0, 2)).and_then(|shown| shown.why);
    assert_eq!(why, Some(WhyUnavailable::Refused(Reject::NoRecruit(Metabolism))));
    assert_eq!(
        press(&default, slot(1, 0)),
        SlotPress::Hold(EjectAll, HoldCommand::EjectAll)
    );
    assert_eq!(
        press(&default, x),
        SlotPress::Produce(CancelProduction, ProductionCommand::CancelProduction)
    );
    assert_eq!(press(&default, c), SlotPress::AwaitTarget(SetRallyPoint));
    // An empty pool greys Eject All by the gate's refusal (`Conditions::of` asks it).
    let empty = Conditions::default().refusing(EjectAll, Reject::NothingInside);
    let shown = panel(&armory, InterfaceState::DefaultState, &empty);
    assert_eq!(shown.get(slot(1, 0)).map(|s| s.look), Some(Disabled));
    assert_eq!(InterfaceTemplate::of(ARMORY), Some(InterfaceTemplate::PoolProducer));
}

/// KindMenu[kind] has a production option per recipe, plus A Release and Z back. Q
/// trains a Militant of a Recruit of the kind and A releases one, both at once; W trains a Gunner, greyed while the
/// gate refuses it for want of a Gunworks (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`:
/// `Reject::Requires`), saying so. The menu stays open while no Recruit of its kind is left (its entries greyed by the
/// gate then), and Z goes back to DefaultState.
#[test]
fn a_kind_menu_trains_and_releases_recruits_of_its_kind() {
    use ButtonLook::{Back, Common, Disabled};
    use PanelCommand::{Release, TrainFrom};
    use RecruitKind::Metabolism;
    let armory = Selection::new([(id(1), ARMORY)]);
    let conditions = (Conditions::default().with_pool([0, 0, 1, 0]))
        .refusing(TrainFrom(GUNNER, Metabolism), Reject::Requires(ObjectKind::Gunworks));
    let menu = InterfaceState::KindMenu(Metabolism);
    let shown_menu = panel(&armory, menu, &conditions);
    let command = PanelButton::Command;
    assert_eq!(
        shown(&shown_menu),
        [
            (slot(0, 0), command(TrainFrom(MILITANT, Metabolism)), Common),
            (slot(0, 1), command(TrainFrom(GUNNER, Metabolism)), Disabled),
            (slot(1, 0), command(Release(Metabolism)), Common),
            (CommandSlot::BACK, PanelButton::Back, Back),
        ]
    );
    let labels = [slot(0, 0), slot(0, 1), slot(1, 0)].map(|slot| shown_menu.get(slot).unwrap().label());
    assert_eq!(labels, ["MT", "GU", "Rel."]);
    assert_eq!(shown_menu.name(slot(0, 1)).as_deref(), Some("Train Gunner"));
    assert_eq!(
        press(&shown_menu, slot(0, 0)),
        SlotPress::Produce(
            TrainFrom(MILITANT, Metabolism),
            ProductionCommand::TrainFrom {
                kind: MILITANT,
                from: Metabolism
            }
        )
    );
    assert_eq!(
        press(&shown_menu, slot(1, 0)),
        SlotPress::Produce(Release(Metabolism), ProductionCommand::Release(Metabolism))
    );
    assert_eq!(press(&shown_menu, slot(0, 1)), SlotPress::Nothing);
    let why = shown_menu.get(slot(0, 1)).and_then(|shown| shown.why);
    assert_eq!(
        why,
        Some(WhyUnavailable::Refused(Reject::Requires(ObjectKind::Gunworks)))
    );
    assert_eq!(why.map(unavailable_text), Some("Requires a Gunworks"));
    assert_eq!(press(&shown_menu, CommandSlot::BACK), SlotPress::Back);
    assert_eq!(menu.back(&armory), InterfaceState::DefaultState);

    // A Gunworks owned: W trains a Gunner of a Recruit of the kind.
    let gunworks = Conditions::default().with_pool([0, 0, 1, 0]);
    let with_gunworks = panel(&armory, menu, &gunworks);
    let w = with_gunworks.get(slot(0, 1)).map(|s| (s.button, s.look, s.why));
    assert_eq!(w, Some((command(TrainFrom(GUNNER, Metabolism)), Common, None)));
    assert_eq!(
        press(&with_gunworks, slot(0, 1)),
        SlotPress::Produce(
            TrainFrom(GUNNER, Metabolism),
            ProductionCommand::TrainFrom {
                kind: GUNNER,
                from: Metabolism
            }
        )
    );

    // Its last Recruit of the kind used: the menu holds, its entries greyed by the gate.
    let used = (Conditions::default())
        .refusing(TrainFrom(MILITANT, Metabolism), Reject::NoRecruit(Metabolism))
        .refusing(Release(Metabolism), Reject::NoRecruit(Metabolism));
    assert!(still_valid(menu, &armory, true, &used));
    let greyed = panel(&armory, menu, &used);
    for entry in [slot(0, 0), slot(1, 0)] {
        assert_eq!(greyed.get(entry).map(|s| s.look), Some(Disabled), "{entry:?}");
        assert_eq!(press(&greyed, entry), SlotPress::Nothing);
    }
    let barracks = Selection::new([(id(2), BARRACKS)]);
    assert!(!still_valid(menu, &barracks, true, &Conditions::default()));
    assert!(!still_valid(menu, &armory, false, &conditions), "not commandable");
}

/// `factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`: two selected Armories are two
/// SelectionGroups, and every command of the panel, X and C too, which a Barracks shares with the other Barracks of the
/// selection (`production_commands_go_to_every_selected_barracks`), goes to the one Tabbed to, a group command.
#[test]
fn each_command_goes_to_the_armory_tabbed_to() {
    use PanelCommand::{CancelProduction, EjectAll, KindMenu, Release, SetRallyPoint, TrainFrom};
    use RecruitKind::Plain;
    let mut two = Selection::new([(id(1), ARMORY), (id(2), ARMORY)]);
    assert_eq!(two.groups().len(), 2);
    let commands = [
        KindMenu(Plain),
        TrainFrom(MILITANT, Plain),
        Release(Plain),
        EjectAll,
        CancelProduction,
        SetRallyPoint,
    ];
    for armory in [id(1), id(2)] {
        assert!(two.in_active_group(armory));
        for command in commands {
            assert_eq!(recipients(&two, command), [armory], "{command:?}");
            assert!(!is_common(&two, command), "{command:?}");
        }
        let shown = panel(
            &two,
            InterfaceState::DefaultState,
            &Conditions::default().with_pool([1, 0, 0, 0]),
        );
        assert_eq!(shown.get(slot(0, 0)).map(|s| s.look), Some(ButtonLook::Group));
        two.cycle(true);
    }
    let one = Selection::new([(id(1), ARMORY)]);
    assert!(is_common(&one, CancelProduction), "the ActiveGroup is all of it");
}

/// `factions/cults/structures/scrap_hangar.md > Panel`: the Scrap Hangar's panel is the Temple's over its own research.
/// Q is Second Chance and W Reliable Frames, A/S/D/F each let one Recruit of a kind out, V Eject All and X Cancel
/// Upgrade. A one-off's key is gone while it is queued (at this Hangar and at another), and once it is researched;
/// cancelling the queued one brings it back.
#[test]
fn the_scrap_hangar_researches_second_chance_and_reliable_frames() {
    use PanelCommand::{CancelProduction, EjectAll, ReleaseOne, Research};
    use RecruitKind::{Both, Constitution, Metabolism, Plain};
    use sc_sim::Tech;
    let hangar = Selection::new([(id(1), ObjectKind::ScrapHangar)]);
    let (sc, rf) = (Tech::SecondChance, Tech::ReliableFrames);
    let conditions = Conditions::default().with_pool([1, 0, 0, 0]);
    let shown = panel(&hangar, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    let (x, v) = (CommandSlot::CANCEL_PRODUCTION, slot(2, 3));
    assert_eq!(
        counted(&shown).iter().map(|&(s, b, _, _)| (s, b)).collect::<Vec<_>>(),
        [
            (slot(0, 0), command(Research(sc))),
            (slot(0, 1), command(Research(rf))),
            (slot(1, 0), command(ReleaseOne(Plain))),
            (slot(1, 1), command(ReleaseOne(Constitution))),
            (slot(1, 2), command(ReleaseOne(Metabolism))),
            (slot(1, 3), command(ReleaseOne(Both))),
            (x, command(CancelProduction)),
            (v, command(EjectAll)),
        ]
    );
    assert_eq!(shown.get(slot(0, 0)).map(|s| s.label()), Some("SC"));
    assert_eq!(shown.get(slot(0, 1)).map(|s| s.label()), Some("RF"));
    assert_eq!(shown.name(x).as_deref(), Some("Cancel Upgrade"));
    for (key, tech) in [(slot(0, 0), sc), (slot(0, 1), rf)] {
        assert_eq!(
            press(&shown, key),
            SlotPress::Produce(Research(tech), ProductionCommand::Research(tech))
        );
    }
    // Second Chance queued, Reliable Frames researched.
    let later = Conditions::default()
        .refusing(Research(sc), Reject::ResearchUnderWay(sc))
        .refusing(Research(rf), Reject::Researched(rf));
    let shown = panel(&hangar, InterfaceState::DefaultState, &later);
    assert!(shown.get(slot(0, 0)).is_none(), "Q is gone while queued");
    let other = Selection::new([(id(2), ObjectKind::ScrapHangar)]);
    let shown_there = panel(&other, InterfaceState::DefaultState, &later);
    assert!(shown_there.get(slot(0, 0)).is_none(), "and at another Hangar");
    let cancelled = Conditions::default().refusing(Research(rf), Reject::Researched(rf));
    let shown = panel(&hangar, InterfaceState::DefaultState, &cancelled);
    assert_eq!(
        shown.get(slot(0, 0)).map(|s| s.button),
        Some(command(Research(sc))),
        "back once cancelled"
    );
    assert!(shown.get(slot(0, 1)).is_none(), "W is gone once researched");
    assert!(InterfaceTemplate::of(ObjectKind::ScrapHangar).is_some());
}

/// `factions/cults/structures/gunworks.md > Research`: the Gunworks' panel is the Temple's over its own research. Q is
/// Gun Tuning's next level and W Long Barrels, A/S/D/F each let one Recruit of a kind out, V Eject All and X Cancel
/// Upgrade; with Level 1 done and no Junkyard, Q is Level 2, greyed `Requires a Junkyard`, and pressing it does
/// nothing. The Gunworks is not the Temple's keys: Q is not a Temple's Enhanced Constitution.
#[test]
fn the_gunworks_researches_gun_tuning_and_long_barrels() {
    use ButtonLook::Disabled;
    use PanelCommand::{CancelProduction, EjectAll, ReleaseOne, Research};
    use RecruitKind::{Both, Constitution, Metabolism, Plain};
    use sc_sim::Tech;
    let gunworks = Selection::new([(id(1), ObjectKind::Gunworks)]);
    let (gt1, gt2, lb) = (Tech::GunTuningL1, Tech::GunTuningL2, Tech::LongBarrels);
    let conditions = Conditions::default().with_pool([1, 0, 0, 0]);
    let shown = panel(&gunworks, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    let (x, v) = (CommandSlot::CANCEL_PRODUCTION, slot(2, 3));
    assert_eq!(
        counted(&shown).iter().map(|&(s, b, _, _)| (s, b)).collect::<Vec<_>>(),
        [
            (slot(0, 0), command(Research(gt1))),
            (slot(0, 1), command(Research(lb))),
            (slot(1, 0), command(ReleaseOne(Plain))),
            (slot(1, 1), command(ReleaseOne(Constitution))),
            (slot(1, 2), command(ReleaseOne(Metabolism))),
            (slot(1, 3), command(ReleaseOne(Both))),
            (x, command(CancelProduction)),
            (v, command(EjectAll)),
        ]
    );
    assert_eq!(shown.get(slot(0, 0)).map(|s| s.label()), Some("GT L1"));
    assert_eq!(shown.get(slot(0, 1)).map(|s| s.label()), Some("LB"));
    assert_eq!(shown.name(x).as_deref(), Some("Cancel Upgrade"));
    assert_eq!(
        press(&shown, slot(0, 1)),
        SlotPress::Produce(Research(lb), ProductionCommand::Research(lb))
    );
    let level_2 = Conditions::default()
        .refusing(Research(gt1), Reject::Researched(gt1))
        .refusing(Research(gt2), Reject::Requires(ObjectKind::Junkyard));
    let shown = panel(&gunworks, InterfaceState::DefaultState, &level_2);
    let q = shown.get(slot(0, 0)).expect("Q");
    assert_eq!(
        (q.button, q.look, q.label()),
        (command(Research(gt2)), Disabled, "GT L2")
    );
    assert_eq!(
        shown.get(slot(0, 0)).and_then(|s| s.why).map(unavailable_text),
        Some("Requires a Junkyard")
    );
    assert_eq!(press(&shown, slot(0, 0)), SlotPress::Nothing);
}

/// `factions/cults/structures/grease_pit.md > Research > Panel`: the Grease Pit's panel is the Temple's over its own
/// research. Q is Welded Armor's next level and W Aircraft Plating's, E Blight Payload and R Last Resort, A/S/D/F each
/// let one Recruit of a kind out, V Eject All and X Cancel Upgrade; with both Level 1s done and no Scrap Hangar, Q is
/// Welded Armor Level 2, open, and W Aircraft Plating Level 2, greyed `Requires a Scrap Hangar`, and pressing it does
/// nothing.
#[test]
fn the_grease_pit_researches_welded_armor_and_aircraft_plating() {
    use ButtonLook::Disabled;
    use PanelCommand::{CancelProduction, EjectAll, ReleaseOne, Research};
    use RecruitKind::{Both, Constitution, Metabolism, Plain};
    use sc_sim::Tech;
    let pit = Selection::new([(id(1), ObjectKind::GreasePit)]);
    let (wa1, wa2) = (Tech::WeldedArmorL1, Tech::WeldedArmorL2);
    let (ap1, ap2) = (Tech::AircraftPlatingL1, Tech::AircraftPlatingL2);
    let conditions = Conditions::default().with_pool([1, 0, 0, 0]);
    let shown = panel(&pit, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    let (x, v) = (CommandSlot::CANCEL_PRODUCTION, slot(2, 3));
    assert_eq!(
        counted(&shown).iter().map(|&(s, b, _, _)| (s, b)).collect::<Vec<_>>(),
        [
            (slot(0, 0), command(Research(wa1))),
            (slot(0, 1), command(Research(ap1))),
            (slot(0, 2), command(Research(Tech::BlightPayload))),
            (slot(0, 3), command(Research(Tech::LastResort))),
            (slot(1, 0), command(ReleaseOne(Plain))),
            (slot(1, 1), command(ReleaseOne(Constitution))),
            (slot(1, 2), command(ReleaseOne(Metabolism))),
            (slot(1, 3), command(ReleaseOne(Both))),
            (x, command(CancelProduction)),
            (v, command(EjectAll)),
        ]
    );
    assert_eq!(shown.get(slot(0, 0)).map(|s| s.label()), Some("WA L1"));
    assert_eq!(shown.get(slot(0, 1)).map(|s| s.label()), Some("AP L1"));
    assert_eq!(shown.get(slot(0, 2)).map(|s| s.label()), Some("Blight"));
    assert_eq!(shown.get(slot(0, 3)).map(|s| s.label()), Some("LastR."));
    assert_eq!(shown.name(x).as_deref(), Some("Cancel Upgrade"));
    assert_eq!(
        press(&shown, slot(0, 0)),
        SlotPress::Produce(Research(wa1), ProductionCommand::Research(wa1))
    );
    let level_2 = Conditions::default()
        .refusing(Research(wa1), Reject::Researched(wa1))
        .refusing(Research(ap1), Reject::Researched(ap1))
        .refusing(Research(ap2), Reject::Requires(ObjectKind::ScrapHangar));
    let shown = panel(&pit, InterfaceState::DefaultState, &level_2);
    let q = shown.get(slot(0, 0)).expect("Q");
    assert_eq!((q.button, q.label()), (command(Research(wa2)), "WA L2"));
    assert_ne!(q.look, Disabled, "Welded Armor needs nothing more");
    let w = shown.get(slot(0, 1)).expect("W");
    assert_eq!(
        (w.button, w.look, w.label()),
        (command(Research(ap2)), Disabled, "AP L2")
    );
    assert_eq!(w.why.map(unavailable_text), Some("Requires a Scrap Hangar"));
    assert_eq!(press(&shown, slot(0, 1)), SlotPress::Nothing);
}

/// `factions/cults/structures/garrison.md > Placeholder stats > Panel`. A Garrison shows A alone, which lets everyone
/// out at once, greyed by the gate's refusal while it is empty (`Reject::NothingInside`); it is Groupable (its
/// placeholder stats), so two Garrisons both take it, a common command, unlike a pool building's. Its site shows X
/// Cancel Construction alone, as every site does.
#[test]
fn the_garrison_shows_eject_all_and_its_site_its_cancel() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelConstruction, EjectAll};
    const GARRISON: ObjectKind = ObjectKind::Garrison;
    let one = Selection::new([(id(1), GARRISON)]);
    let default = panel(&one, InterfaceState::DefaultState, &Conditions::default());
    let command = PanelButton::Command;
    assert_eq!(shown(&default), [(slot(1, 0), command(EjectAll), Common)]);
    assert_eq!(default.get(slot(1, 0)).map(|shown| shown.label()), Some("Eject"));
    assert_eq!(default.name(slot(1, 0)).as_deref(), Some("Eject All"));
    assert_eq!(
        press(&default, slot(1, 0)),
        SlotPress::Hold(EjectAll, HoldCommand::EjectAll)
    );
    let empty = Conditions::default().refusing(EjectAll, Reject::NothingInside);
    let shown_empty = panel(&one, InterfaceState::DefaultState, &empty);
    assert_eq!(shown_empty.get(slot(1, 0)).map(|s| s.look), Some(Disabled));
    let two = Selection::new([(id(1), GARRISON), (id(2), GARRISON)]);
    assert!(is_common(&two, EjectAll));
    assert_eq!(recipients(&two, EjectAll), [id(1), id(2)]);
    let site = Selection::new([(id(3), GroupType::unfinished(GARRISON))]);
    let on_site = panel(&site, InterfaceState::DefaultState, &Conditions::default().on_site());
    assert_eq!(shown(&on_site), [(slot(2, 1), command(CancelConstruction), Common)]);
    assert_eq!(InterfaceTemplate::of(GARRISON), Some(InterfaceTemplate::Structure));
}

/// `factions/cults/units/seeker.md > Last Resort (ability)`, `factions/cults/units/sparrow.md > Last Resort (ability)`:
/// the Seeker's and the Sparrow's F, Last Resort, awaits its target; before its research it is greyed `Requires Last
/// Resort`, after it live, on both (the clicks are `tests/commands/last_resort_ui.rs`'s).
#[test]
fn f_is_last_resort_greyed_until_researched_on_the_seeker_and_the_sparrow() {
    use sc_sim::Tech;
    let point = |x, y| SpawnAt::Point(bevy::math::Vec2::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(32); 32].join("\n"))
        .faction(PlayerId(1), Faction::Cults)
        .spawn(ObjectKind::Seeker, Some(PlayerId(1)), point(600.0, 600.0))
        .spawn(ObjectKind::Sparrow, Some(PlayerId(1)), point(900.0, 900.0))
        .start();
    t.run_until(2);
    let f = PanelCommand::LastResort;
    assert!(f.needs_target() && f.queues() && !f.instance_only());
    let shown = |t: &sc_sim::testing::TestSim, unit: (u32, ObjectKind)| {
        let selection = Selection::new([(id(unit.0), unit.1)]);
        let conditions = Conditions::of(t.sim(), PlayerId(1), &selection);
        let shown = panel(&selection, InterfaceState::DefaultState, &conditions);
        let f_slot = shown.get(slot(1, 3)).expect("F");
        assert_eq!(
            (f_slot.button, f_slot.label()),
            (PanelButton::Command(f), "LastR."),
            "{unit:?}"
        );
        f_slot.why
    };
    let units = [(1, ObjectKind::Seeker), (2, ObjectKind::Sparrow)];
    let gated = WhyUnavailable::Refused(Reject::RequiresTech(Tech::LastResort));
    for unit in units {
        assert_eq!(shown(&t, unit), Some(gated), "{unit:?}");
    }
    assert_eq!(unavailable_text(gated), "Requires Last Resort");
    let now = t.sim().tick() + 1;
    t.grant_at(now, PlayerId(1), Tech::LastResort);
    t.run_until(now + 1);
    for unit in units {
        assert_eq!(shown(&t, unit), None, "{unit:?}");
    }
}
