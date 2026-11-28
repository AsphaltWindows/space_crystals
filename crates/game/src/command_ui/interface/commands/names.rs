//! The panel commands' labels and names ([`PanelCommand::label`], [`PanelCommand::name`], [`PanelCommand::name_on`]):
//! what a button shows, and what the InfoPanel's hint for it says (`crate::hud::info_panel::hint`).

use sc_sim::ObjectKind;

use super::PanelCommand;
use crate::kinds;

impl PanelCommand {
    /// The button's label: a placeholder for its icon, short enough to keep the label size on its button at 720p, its
    /// full name being [`Self::name_on`]'s, in the InfoPanel's hint for the button under the pointer
    /// (`crate::hud::info_panel::hint`). What a button makes, a unit to train or a building to construct, warp in or
    /// build on its site (one that isn't in the game yet too), it shows as an icon would: by its type's tag, as the map
    /// and the portraits show it ([`short_label`]: an Agent's Build Tunnel `T1`, the tier a Tunnel starts at), and so
    /// does the Deployment Center's E: Place, with the building's icon. A ready building's slot is `Place`, and every
    /// Cancel `Cancel`. The others are the command's name or its first word (`Hold`, `Rally`, `Raise`, `Lower`, `Drop`
    /// for Set Drop-off Location and for the Agent's Drop Off, `Drones` for Select Returning Drones), or a shortening
    /// of it (`Rev.`, `AtkGnd`, `Conv.`, `Adv.`, the Tunnel's `Upgr.` for Upgrade Tunnel). An EjectMenu tile shows its
    /// unit type's tag, as a unit trained does, and its count (`super::super::PanelSlot::count`); an ExpandMenu entry
    /// its expansion's, as a building constructed does. A pool building's kind buttons show their kind for the icon of
    /// its augments, `Plain`, `Const.`, `Metab.`, `Both`, with their counts; its KindMenu's training the unit's tag, as
    /// a Train does, its Release `Rel.` and its Eject All `Eject`. An Altar's unit type tiles show their type's tag, as
    /// an EjectMenu tile does, its state tiles their kind as the kind buttons do, and its orders the Augmentation they
    /// apply, `Const.`, `Metab.` and `Both`, for their icons. A Temple's keys show their technology, its line's
    /// initials and its level, `EC L1`, `IM L2`, a key in progress `InProg`, and its releases their kind as the kind
    /// buttons do, with their counts. A Disciple's spell is its name, `Shroud`, whole (6 letters, as `AtkGnd`). A
    /// Shrine's casts are their names' first words, `Health` and `Energy`. A Rocketman's Target Lock is `Lock`, its
    /// name's second word, which says what it does. A Prayer-mobile's casts shorten their names, `Insp.` and `Suppr.`.
    /// A Drone Operator's Launch Drone is its name's first word, `Launch`, and its Build Drone the drone's tag, `DRN`,
    /// what it makes, as a Train shows its unit's. An aircraft's Return to Base is its name's last word, `Base`, where
    /// it goes. A Radar Station's Scan is its name, whole, and so is a Disciple's Mirage, `Mirage` (6 letters, as
    /// `Shroud`). A vehicle's R is `Deploy`, its name, into a type that can't move, and `Undep.`, a shortening of
    /// Undeploy, into one that can (`sc_sim::vehicle_deploy::immobile`). A tank's toggle says what a press does, as the
    /// Riot Shield's `Raise` and `Lower`: its name, `Sludge`, switching it on, and a shortening of `Sludge Off`,
    /// `Sl.Off`, switching it off; a Cover's alike, `Cover` and `Cv.Off`. A carrier's Unload All is its name's first
    /// word, `Unload` (6 letters, as `Shroud`). A Supply Chopper's Pick Up Supplies is `PickUp`, its name's first two
    /// words, its Drop Off Supplies `Drop`, as the Agent's Drop Off, its Attach to Tower `Attach`, its name's first
    /// word, and a Supply Tower's Schedule Deliveries `Sched.`, a shortening of it.
    pub fn label(self) -> &'static str {
        self.row().label
    }

    /// The command's full name, which its button's label shortens ([`Self::label`]), as the design names it. Where
    /// the design names a command after the object whose panel shows it, the panel names it so ([`Self::name_on`]):
    /// this is the name of the others, and the generic one of those.
    pub fn name(self) -> String {
        self.row().name.text()
    }

    /// The command's full name on the panel of a `kind` ActiveGroup, which the InfoPanel's hint shows
    /// (`super::super::Panel::name`): [`Self::name`], but for the commands the design names after the object whose
    /// panel shows them, from its panel template (`super::super::templates::PanelTemplate::names`):
    /// - A Beacon's menus (`factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`), the Deployment
    ///   Center's being `Basic Construction` and `Advanced Construction`;
    /// - The Cancel of an object that transforms (`factions/colonists/economy.md > Beacon Deployment > While
    ///   transforming: only Cancel`): a Beacon's under deployment, any other building's under Warp In (the object is
    ///   the building from the first frame, `sc_sim::transform`);
    /// - The Extraction Facility's X: Cancel Ready Plate (`factions/gdo/economy.md > ExtractionFacility >
    ///   ObjectInterfaceState[ExtractionFacility]`), and the Defense System's X: Cancel Ready Turret
    ///   (`factions/gdo/structures/defense_system.md > Placeholder stats`).
    pub fn name_on(self, kind: ObjectKind) -> String {
        let names = kinds::of(kind).template.names;
        match names.iter().find(|&&(command, _)| command == self) {
            Some(&(_, name)) => name.into(),
            None if self == PanelCommand::CancelTransform => "Cancel Warp In".into(),
            None => self.name(),
        }
    }
}
