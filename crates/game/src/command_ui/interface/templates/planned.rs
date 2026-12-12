//! The panel entries that aren't in the game yet ([`Planned`]): each holds its slot, unavailable, and says why when it
//! is pressed. They are the Colonists' buildings and units whose numbers are TBD, and the buildings and units of the
//! other factions that aren't built yet: menu entries and units to train. The Deployment Center's build menus
//! hold the slots of the buildings it doesn't construct yet
//! (`factions/gdo/structures/deployment_center.md > Two build menus`). An entry is replaced by the real command when
//! its feature goes in.

/// A panel entry that isn't in the game yet (module docs). The Colonists' are a building of the Beacon's Warp In menus: its cost and WarpInTime are TBD (`factions/colonists/economy.md > Warp In >
/// Constructs List`), and so is the rest of it.
/// The Syndicate's are the ExpandMenu's entries that aren't in the game yet: its expansions. The Cults' were the
/// Construct menus' buildings the Recruits didn't build yet.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Planned {
    AlloyFurnace,
    EssenceRefinery,
    FluxReactor,
}

impl Planned {
    /// Every one, in declaration order.
    pub const ALL: [Planned; 3] = [Planned::AlloyFurnace, Planned::EssenceRefinery, Planned::FluxReactor];

    /// Its name, the design's.
    pub fn name(self) -> &'static str {
        match self {
            Planned::AlloyFurnace => "Alloy Furnace",
            Planned::EssenceRefinery => "Essence Refinery",
            Planned::FluxReactor => "Flux Reactor",
        }
    }

    /// Its button's label: a placeholder for its icon, the initials of its name, as a building warped in and a unit
    /// trained are labelled by their type's tag (`PanelCommand::label`). A command has its own, as the Tunnel's
    /// `Upgr.`; an entry's type takes its label with it into the game (`crate::kinds`).
    pub fn label(self) -> &'static str {
        match self {
            Planned::AlloyFurnace => "AF",
            Planned::EssenceRefinery => "ER",
            Planned::FluxReactor => "FR",
        }
    }

    /// Whether it is a building of the Deployment Center's build menus: none is, every one of them live.
    pub fn is_constructed(self) -> bool {
        false
    }

    /// The full name of its button (`PanelCommand::name`): the command it will be, `Warp In Alloy Furnace`, as a
    /// building in the game is warped in; `Build Factory`, as the Deployment Center's buildings are constructed
    /// (`PanelCommand::Construct`).
    pub fn command_name(self) -> String {
        if self.is_constructed() {
            format!("Build {}", self.name())
        } else {
            format!("Warp In {}", self.name())
        }
    }
}
