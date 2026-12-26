//! The full name of the command button under the pointer, at the foot of the InfoPanel: a button's label is short
//! enough to keep its size on its button at 720p, and shortens its command's name (`Raise` for Raise Shield, `PK` for
//! Train Peacekeeper), which this keeps in sight with its hotkey, `R: Raise Shield`, for every button of every panel,
//! Back and the greyed-out ones too (`crate::command_ui::Panel::name`: named after the ActiveGroup's type where the
//! design does so, `Q: Warp In (Basic)` on a Beacon's). The client has no tooltips; the design names no place for a
//! command's name (placeholder until the HUD pass). An Agent's Build names its price too,
//! `W: Build Tunnel (2 Supplies)` (`crate::command_ui::PanelSlot::price`), the placeholder for its tooltip, as a
//! Recruit's does in its resource, `W: Build Storage (100 Space Crystals)`, and so does a Tunnel's Upgrade,
//! `Q: Upgrade Tunnel (2 Supplies)`, and a pool building's training, `W: Build Hand of Heaven (150 Space Crystals)` or
//! `E: Build Prayer-mobile (125 Space Crystals)` on the Junkyard's, and a producer's, `E: Train Psion (200 Space
//! Crystals)` on the Bio Portal's, as it is charged (its Essence and Flux as Space Crystals while
//! `sc_sim::defs::ColonistsRules::refined_as_crystals` is on, else `150 Flux + 50 Essence`), and every resource the
//! player's banks lack of it, `E: Train Transporter (150 Space Crystals; not enough Space Crystals)`.

use bevy::prelude::*;
use sc_sim::construction::site::BuildPrice;
use sc_sim::defs::Resource;
use sc_sim::economy::Price;

use super::super::command_panel::CommandPanelView;
use super::super::layout::CommandGrid;
use super::super::{LABEL_VH, set_text, show_node, text};
use crate::ClientMode;
use crate::command_ui::Panel;
use crate::command_ui::interface::slot_index;
use crate::input::{ActionState, CommandSlot};
use crate::platform::SurfaceSize;

/// The colour of the hint, set apart from the InfoPanel's lines (placeholder).
const HINT_COLOR: Color = Color::srgb(0.98, 0.90, 0.55);

/// The InfoPanel's line naming the command button under the pointer; hidden while there is none.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct CommandHint;

/// The hint's text node, hidden, for the InfoPanel's content (`super::spawn_content`).
pub(in crate::hud) fn spawn(panel: &mut ChildSpawnerCommands) {
    let hidden = Node {
        display: Display::None,
        ..default()
    };
    panel.spawn((CommandHint, text("", LABEL_VH, HINT_COLOR), hidden));
}

/// What the hint says of `slot` of `panel`, whose hotkeys are `hotkeys` (row by row from the top left): its hotkey
/// and its full name (`Panel::name`), or the name alone for an unbound slot, and its price if it has one, with every
/// resource the player's banks lack of it (`crate::command_ui::PanelSlot::lacking`); `None` for an empty slot.
pub fn hint(panel: &Panel, hotkeys: &[String], slot: CommandSlot) -> Option<String> {
    let name = panel.name(slot)?;
    let shown = panel.get(slot);
    let name = match (
        shown.and_then(|shown| shown.price),
        shown.and_then(|shown| shown.lacking),
    ) {
        (Some(price), Some(lacking)) => format!("{name} ({}; not enough {})", price_text(price), lacking_text(lacking)),
        (Some(price), None) => format!("{name} ({})", price_text(price)),
        (None, _) => name,
    };
    Some(match hotkeys.get(slot_index(slot)).filter(|key| !key.is_empty()) {
        Some(key) => format!("{key}: {name}"),
        None => name,
    })
}

/// A price in its resources, as the design counts them: Supplies, Space Crystals, and the Flux, Alloys and Essence
/// on top of them. Its Space Crystals are left out at 0 when it takes another resource: a Psion's `150 Flux + 50
/// Essence`.
fn price_text(price: BuildPrice) -> String {
    let main = match (price.resource, price.amount) {
        (Resource::Supplies, 1) => "1 Supply".into(),
        (Resource::Supplies, amount) => format!("{amount} Supplies"),
        (Resource::Crystals, amount) => format!("{amount} Space Crystals"),
    };
    let supplies = match price.plus_supplies {
        0 => None,
        1 => Some("1 Supply".to_string()),
        supplies => Some(format!("{supplies} Supplies")),
    };
    let refined = [
        (price.plus_flux, "Flux"),
        (price.plus_alloys, "Alloys"),
        (price.plus_essence, "Essence"),
    ];
    let plus: Vec<String> = (supplies.into_iter())
        .chain(
            (refined.into_iter())
                .filter(|&(amount, _)| amount > 0)
                .map(|(amount, name)| format!("{amount} {name}")),
        )
        .collect();
    let free_crystals = price.resource == Resource::Crystals && price.amount == 0 && !plus.is_empty();
    let parts: Vec<String> = (!free_crystals).then_some(main).into_iter().chain(plus).collect();
    parts.join(" + ")
}

/// The resources of `lacking` the banks are short of, as a price names them: `Space Crystals and Essence`, `Space
/// Crystals, Flux and Alloys`.
fn lacking_text(lacking: Price) -> String {
    let names = [
        (lacking.supplies, "Supplies"),
        (lacking.crystals, "Space Crystals"),
        (lacking.flux, "Flux"),
        (lacking.alloys, "Alloys"),
        (lacking.essence, "Essence"),
    ];
    let names: Vec<&str> = (names.into_iter())
        .filter(|&(short, _)| short > 0)
        .map(|(_, name)| name)
        .collect();
    match names.split_last() {
        Some((last, [])) => (*last).to_string(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// Names the button under the pointer, in a game mode: the slot the cursor is in (the geometry the clicks use,
/// [`CommandGrid`]) of the panel shown.
pub(in crate::hud) fn update_command_hint(
    actions: Res<ActionState>,
    mode: Res<ClientMode>,
    size: Res<SurfaceSize>,
    view: Res<CommandPanelView>,
    mut hints: Query<(&mut Text, &mut Node), With<CommandHint>>,
) {
    let slot = (mode.is_game() && actions.pointer().over_ui)
        .then(|| actions.cursor())
        .flatten()
        .and_then(|cursor| CommandGrid::on(size.logical()).slot_at(cursor));
    let shown = slot.and_then(|slot| hint(&view.panel, &view.hotkeys, slot));
    for (mut text, mut node) in &mut hints {
        set_text(&mut text, shown.as_deref().unwrap_or(""));
        show_node(&mut node, shown.is_some());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use sc_sim::{Constructor, ObjectId, ObjectKind, construction, transform};

    use super::*;
    use crate::command_ui::interface::{BuildMenu, commands, grid, panel};
    use crate::command_ui::{Conditions, InterfaceState, PanelButton, PanelCommand};
    use crate::hud::command_panel::hotkey_label;
    use crate::input::Bindings;
    use crate::selection::{GroupType, Selection};

    /// The panels of a selection of one object of type `ty`, in every state it may be in: DefaultState, for a
    /// constructor idle, constructing and holding ready each building it constructs; in each of its menus; awaiting
    /// the target of each of its commands that needs one. An Egress Node has Drones to select; an unfinished object
    /// may be a site; a unit's toggles may be on.
    fn panels_of(ty: GroupType) -> Vec<Panel> {
        let selection = Selection::new([(ObjectId(1), ty)]);
        let base = Conditions::default().with_returning(vec![ObjectId(2)]);
        let mut conditions = vec![base.clone()];
        if ty.unfinished {
            conditions.push(base.clone().on_site());
        }
        for recipe in construction::recipes(ty.kind) {
            let states = [
                Constructor::Idle,
                Constructor::Constructing {
                    kind: recipe.kind,
                    progress: 0,
                },
                Constructor::Ready { kind: recipe.kind },
            ];
            conditions.extend(states.map(|state| base.clone().with_constructor(state)));
        }
        // A Temple's or an Arsenal's keys at each level of their lines, every earlier level researched, and in
        // progress (`Conditions::key`).
        let research = ty.kind.def().structure.as_ref().and_then(|s| s.research.as_ref());
        for &tech in research.map_or(&[][..], |research| research.techs) {
            let earlier = tech.line_techs().iter().take_while(|&&earlier| earlier != tech);
            let reached = earlier.fold(base.clone(), |reached, &previous| {
                reached.refusing(PanelCommand::Research(previous), sc_sim::Reject::Researched(previous))
            });
            let under_way = sc_sim::Reject::ResearchUnderWay(tech);
            conditions.push(reached.clone().refusing(PanelCommand::Research(tech), under_way));
            conditions.push(reached);
        }
        // A unit's toggles on, whose keys switch them off (`Conditions::key`).
        for command in grid(ty.kind).into_iter().flatten() {
            if let PanelCommand::Toggle { lays, .. } = command {
                conditions.push(base.clone().toggled_on(lays));
            }
            // A Hand of Heaven on Blight, whose key then switches to Smite.
            if let PanelCommand::Payload { .. } = command {
                conditions.push(base.clone().blighted());
            }
            // A Phase Anchor in flight, whose key is then Phase Shift.
            if command == PanelCommand::PhaseAnchor {
                conditions.push(base.clone().anchor_flying());
            }
        }
        let commands = grid(ty.kind).into_iter().flatten();
        let mut states = vec![InterfaceState::DefaultState];
        states.extend(BuildMenu::ALL.map(InterfaceState::BuildMenu));
        states.push(InterfaceState::EjectMenu);
        states.push(InterfaceState::ExpandMenu);
        states.extend(sc_sim::RecruitKind::ALL.map(InterfaceState::KindMenu));
        // An Altar's two stages of AugmentMenus, for each type it has a tile for.
        for command in grid(ty.kind).into_iter().flatten() {
            if let PanelCommand::AugmentMenu(unit) = command {
                states.push(InterfaceState::AugmentMenu(unit));
                states.extend(sc_sim::RecruitKind::ALL.map(|state| InterfaceState::AugmentStateMenu(unit, state)));
            }
        }
        states.extend(commands.filter(|c| c.needs_target()).map(InterfaceState::awaiting));
        let panels = conditions
            .iter()
            .flat_map(|c| states.iter().map(|&state| panel(&selection, state, c)));
        panels.collect()
    }

    /// What the hint says of `slot` on the first panel of `ty` in `state` that has a button there.
    fn hint_on(ty: GroupType, state: InterfaceState, slot: CommandSlot, constructor: Option<Constructor>) -> String {
        let hotkeys: Vec<String> = CommandSlot::all()
            .map(|s| hotkey_label(&Bindings::default(), s))
            .collect();
        let selection = Selection::new([(ObjectId(1), ty)]);
        let mut conditions = Conditions::default();
        if let Some(constructor) = constructor {
            conditions = conditions.with_constructor(constructor);
        }
        hint(&panel(&selection, state, &conditions), &hotkeys, slot).expect("a button")
    }

    /// The hint names every button of every panel in full, after its hotkey: every command each type may show, in every
    /// state, greyed out or not, and Back. A label that is its command's name in full (`Move`, `Back`, the Disciple's
    /// `Shroud` and `Mirage`, the Radar Station's `Scan`, the Shadebringer's `Cover` placeholder, the Subterranean
    /// Transport's `Burrow` placeholder) is the only one the hint repeats; a button that makes something names it in
    /// full (`PK`: `Train Peacekeeper`).
    #[test]
    fn the_hint_names_every_button_in_full() {
        let bindings = Bindings::default();
        let hotkeys: Vec<String> = CommandSlot::all().map(|slot| hotkey_label(&bindings, slot)).collect();
        let whole = [
            "Move", "Attack", "Patrol", "Stop", "Deploy", "Eject", "Repair", "Shroud", "Scan", "Mirage", "Cover",
            "Burrow", "Thrust", "Relay", "Back",
        ];
        let mut types: Vec<GroupType> = ObjectKind::ALL.iter().map(|&kind| GroupType::finished(kind)).collect();
        let warped_in = transform::warp_in_recipes(ObjectKind::Beacon).iter().map(|r| r.kind);
        let sites = [ObjectKind::Tunnel];
        types.extend(
            warped_in
                .chain([ObjectKind::Beacon])
                .chain(sites)
                .map(GroupType::unfinished),
        );
        let mut backs = 0;
        for ty in types {
            let mut seen = BTreeSet::new();
            for panel in panels_of(ty) {
                for (slot, shown) in panel.slots() {
                    let Some(shown) = shown else {
                        continue;
                    };
                    let name = panel.name(slot).unwrap();
                    let key = &hotkeys[slot_index(slot)];
                    assert_eq!(hint(&panel, &hotkeys, slot), Some(format!("{key}: {name}")));
                    let label = shown.label();
                    assert!(
                        name.len() > label.len() || whole.contains(&label),
                        "{ty:?}: {label} named {name}"
                    );
                    let PanelButton::Command(command) = shown.button else {
                        backs += 1;
                        continue;
                    };
                    match command {
                        PanelCommand::Train(kind)
                        | PanelCommand::Construct(kind)
                        | PanelCommand::PlaceReady(kind)
                        | PanelCommand::WarpIn(kind)
                        | PanelCommand::Convert(kind)
                        | PanelCommand::Eject(kind) => assert!(name.ends_with(kind.def().name), "{name}"),
                        PanelCommand::Planned(planned) => assert!(name.ends_with(planned.name()), "{name}"),
                        _ => {}
                    }
                    seen.insert(command);
                }
            }
            // All of them; but the A of a type that can't attack, alone, shows no Attack: A is not shown only when no
            // selected unit can attack. That is the Peacekeeper (Shielded)'s and the Disciple's.
            let hidden = (!sc_sim::combat::takes_attack_orders(ty.kind)).then_some(PanelCommand::Attack);
            // Nor a Stop Relaying, which shows only while a Battery relays, or a Cancel Purchase, only while a
            // purchase runs, or a Cancel Upgrade, only while an upgrade runs (`Conditions::shows`).
            let conditional = [
                PanelCommand::StopRelaying,
                PanelCommand::CancelPurchase,
                PanelCommand::CancelUpgrade,
            ];
            for command in (commands(ty).into_iter()).filter(|&c| Some(c) != hidden && !conditional.contains(&c)) {
                assert!(seen.contains(&command), "{ty:?}'s {command:?} is shown");
            }
        }
        assert!(backs > 0);
    }

    /// The Agent's buttons by name (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`), its W
    /// Build with the price the sim would charge (design, the hint standing in for its tooltip), greyed or
    /// not; its A, Attack; its D, Repair, with no price; and a site's one button. (A price in Space Crystals,
    /// a Cults building's, is `tests/commands/recruit_ui.rs`'s.)
    #[test]
    fn the_hint_names_the_agents_buttons_and_their_prices() {
        let hotkeys: Vec<String> = CommandSlot::all()
            .map(|s| hotkey_label(&Bindings::default(), s))
            .collect();
        let slot = |row, column| CommandSlot::new(row, column).unwrap();
        let agent = Selection::new([(ObjectId(1), GroupType::finished(ObjectKind::Agent))]);
        let build = PanelCommand::Build(ObjectKind::Tunnel);
        let said = |conditions: Conditions, at: CommandSlot| {
            let shown = panel(&agent, InterfaceState::DefaultState, &conditions);
            hint(&shown, &hotkeys, at).expect("a button")
        };
        let priced = |price| Conditions::default().pricing(build, BuildPrice::supplies(price));
        let short = priced(3).refusing(build, sc_sim::Reject::InsufficientSupplies);
        let cases = [
            (said(priced(0), slot(0, 1)), "W: Build Tunnel (0 Supplies)"),
            (said(priced(1), slot(0, 1)), "W: Build Tunnel (1 Supply)"),
            (said(short, slot(0, 1)), "W: Build Tunnel (3 Supplies)"),
            (said(priced(2), slot(0, 0)), "Q: Move"),
            (said(priced(2), slot(1, 0)), "A: Attack"),
            (said(priced(2), slot(1, 1)), "S: Drop Off Resources"),
            (said(priced(2), slot(1, 2)), "D: Repair"),
            (said(priced(2), slot(2, 1)), "X: Stop"),
        ];
        for (said, expected) in cases {
            assert_eq!(said, expected);
        }
        let site = Selection::new([(ObjectId(1), GroupType::unfinished(ObjectKind::Tunnel))]);
        let shown = panel(&site, InterfaceState::DefaultState, &Conditions::default().on_site());
        assert_eq!(
            hint(&shown, &hotkeys, slot(2, 1)).as_deref(),
            Some("X: Cancel Construction")
        );
    }

    /// A Tunnel's Q names its Upgrade's price (`Sim::upgrade_price`), greyed or not, as an Agent's Build
    /// does; none at its top tier, which has no upgrade.
    #[test]
    fn the_hint_names_the_tunnels_upgrade_and_its_price() {
        let hotkeys: Vec<String> = CommandSlot::all()
            .map(|s| hotkey_label(&Bindings::default(), s))
            .collect();
        let q = CommandSlot::new(0, 0).unwrap();
        let tunnel = Selection::new([(ObjectId(1), GroupType::finished(ObjectKind::Tunnel))]);
        let upgrade = PanelCommand::UpgradeTunnel;
        let said = |conditions: Conditions| {
            let shown = panel(&tunnel, InterfaceState::DefaultState, &conditions);
            hint(&shown, &hotkeys, q).expect("a button")
        };
        let busy = (Conditions::default().pricing(upgrade, BuildPrice::supplies(4)))
            .refusing(upgrade, sc_sim::Reject::OperationUnderWay(ObjectId(1)));
        let top = Conditions::default().refusing(upgrade, sc_sim::Reject::TopTier(ObjectId(1)));
        let cases = [
            (
                said(Conditions::default().pricing(upgrade, BuildPrice::supplies(2))),
                "Q: Upgrade Tunnel (2 Supplies)",
            ),
            (said(busy), "Q: Upgrade Tunnel (4 Supplies)"),
            (said(top), "Q: Upgrade Tunnel"),
        ];
        for (said, expected) in cases {
            assert_eq!(said, expected);
        }
    }

    /// The names the design gives some buttons after the object whose panel shows them (`PanelCommand::name_on`), and
    /// the other kinds of names.
    #[test]
    fn the_hint_names_a_button_as_the_design_does_on_its_panel() {
        use ObjectKind::{
            Barracks, Beacon, DeploymentCenter, Drone, EgressNode, ExtractionFacility, ExtractionPlate, Generator,
            Peacekeeper, RifleLegionnaire, RoboPortal, SabreLegionnaire, SlingerMissile, SlingerRifle,
        };
        let slot = |row, column| CommandSlot::new(row, column).unwrap();
        let (q, w, r, s, x) = (slot(0, 0), slot(0, 1), slot(0, 3), slot(1, 1), slot(2, 1));
        let finished = GroupType::finished;
        let default = InterfaceState::DefaultState;
        let menu = InterfaceState::BuildMenu;
        let cases = [
            (hint_on(finished(Beacon), default, q, None), "Q: Warp In (Basic)"),
            (hint_on(finished(Beacon), default, w, None), "W: Warp In (Advanced)"),
            (
                hint_on(finished(DeploymentCenter), default, q, None),
                "Q: Basic Construction",
            ),
            (
                hint_on(finished(SabreLegionnaire), default, r, None),
                "R: Convert to Legionnaire (Rifle)",
            ),
            (
                hint_on(finished(RifleLegionnaire), default, r, None),
                "R: Convert to Legionnaire (Sabre)",
            ),
            (
                hint_on(finished(SlingerMissile), default, r, None),
                "R: Convert to Slinger (Rifle)",
            ),
            (
                hint_on(finished(SlingerRifle), default, r, None),
                "R: Convert to Slinger (Missile)",
            ),
            (
                hint_on(GroupType::unfinished(Beacon), default, x, None),
                "X: Cancel Deployment",
            ),
            (
                hint_on(GroupType::unfinished(EgressNode), default, x, None),
                "X: Cancel Warp In",
            ),
            (
                hint_on(
                    finished(ExtractionFacility),
                    default,
                    x,
                    Some(Constructor::Ready { kind: ExtractionPlate }),
                ),
                "X: Cancel Ready Plate",
            ),
            (
                hint_on(
                    finished(DeploymentCenter),
                    default,
                    x,
                    Some(Constructor::Ready { kind: Generator }),
                ),
                "X: Cancel Ready Building",
            ),
            (
                hint_on(
                    finished(DeploymentCenter),
                    menu(BuildMenu::Basic),
                    q,
                    Some(Constructor::Ready { kind: Generator }),
                ),
                "Q: Place Generator",
            ),
            (
                hint_on(finished(DeploymentCenter), menu(BuildMenu::Basic), w, None),
                "W: Build Barracks",
            ),
            (
                hint_on(
                    finished(DeploymentCenter),
                    menu(BuildMenu::Basic),
                    CommandSlot::BACK,
                    None,
                ),
                "Z: Back",
            ),
            (hint_on(finished(Barracks), default, q, None), "Q: Train Peacekeeper"),
            (hint_on(finished(RoboPortal), default, w, None), "W: Train Observer"),
            (
                hint_on(finished(Beacon), menu(BuildMenu::Basic), w, None),
                "W: Warp In Robo Portal",
            ),
            (
                hint_on(finished(Beacon), menu(BuildMenu::Advanced), q, None),
                "Q: Warp In Exophysics Engine",
            ),
            (hint_on(finished(Drone), default, s, None), "S: Set Drop-off Location"),
            (hint_on(finished(Peacekeeper), default, slot(0, 1), None), "W: Reverse"),
            (hint_on(finished(Peacekeeper), default, r, None), "R: Raise Shield"),
        ];
        for (said, expected) in cases {
            assert_eq!(said, expected);
        }
    }

    /// A price in several resources names each, its Space Crystals left out at 0 when it takes another: the designed
    /// costs, which the built-in rules charge as Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`).
    /// The resources the banks lack are named as a price names them.
    #[test]
    fn a_price_names_each_of_its_resources_and_each_one_lacking() {
        let price = |crystals, flux, alloys, essence| Price {
            crystals,
            flux,
            alloys,
            essence,
            ..Price::default()
        };
        let text =
            |crystals, flux, alloys, essence| price_text(BuildPrice::of_price(price(crystals, flux, alloys, essence)));
        assert_eq!(text(100, 75, 0, 50), "100 Space Crystals + 75 Flux + 50 Essence");
        assert_eq!(text(0, 150, 0, 50), "150 Flux + 50 Essence");
        assert_eq!(text(100, 50, 50, 0), "100 Space Crystals + 50 Flux + 50 Alloys");
        assert_eq!(text(200, 0, 0, 0), "200 Space Crystals");
        assert_eq!(lacking_text(price(0, 0, 0, 1)), "Essence");
        assert_eq!(lacking_text(price(5, 0, 0, 1)), "Space Crystals and Essence");
        assert_eq!(lacking_text(price(5, 1, 1, 0)), "Space Crystals, Flux and Alloys");
    }
}
