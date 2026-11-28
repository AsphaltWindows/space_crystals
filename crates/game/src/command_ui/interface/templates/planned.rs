//! The panel entries that aren't in the game yet ([`Planned`]): each holds its slot, unavailable, and says why when it
//! is pressed. They are the Colonists' buildings and units whose numbers are TBD, and the buildings and units of the
//! other factions that aren't built yet: menu entries, units to train, the Twister's mine commands, the Transport's
//! Burrow and Surface, the Shadebringer's Cover. The Deployment Center's build menus hold the slots of the buildings it
//! doesn't construct yet (`factions/gdo/structures/deployment_center.md > Two build menus`). An entry is replaced by
//! the real command when its feature goes in.

/// A panel entry that isn't in the game yet (module docs). The Colonists' are a building of the Beacon's Warp In menus
/// or a unit of a portal's panel: a building's cost and WarpInTime are TBD (`factions/colonists/economy.md > Warp In >
/// Constructs List`), and so is the rest of it; a unit's stats, cost and time are TBD
/// (`factions/colonists/units/scout.md`, `factions/colonists/units/lancer.md`; the psionic unit has no section yet).
/// The Syndicate's are the ExpandMenu's entries that aren't in the game yet: its expansions; and the Vehicle Assembly's
/// and the Aerospace Assembly's units that they don't train yet. The Cults' were the Construct menus' buildings the
/// Recruits didn't build yet.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Planned {
    AlloyFurnace,
    EssenceRefinery,
    FluxReactor,
    ExophysicsEngine,
    Skylance,
    FusionCore,
    PlasmaTurret,
    RelayArray,
    NavigationSpire,
    PsionicAmplifier,
    StructuralAnalyzer,
    /// The Robo Portal's W (`factions/colonists/structures/robo_portal.md > Robo Portal ObjectInterfaceState`).
    Scout,
    /// The Bio Portal's W (`factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`).
    Lancer,
    /// The Bio Portal's E, a psionic unit (TBD) (`factions/colonists/structures/bio_portal.md > Bio Portal
    /// ObjectInterfaceState`).
    PsionicUnit,
    /// The Aerospace Assembly's W (`factions/syndicate/structures/aerospace_assembly.md > Placeholder stats`). Its type
    /// is in the game, so its label is its type's ([`Planned::label`]).
    Specter,
    /// The Field Engineer's Construct menu's buildings (`factions/gdo/units/field_engineer.md > Placeholder stats`), in
    /// its order (`super::gdo::field_engineer::CONSTRUCT_MENU`).
    Bunker,
    FirstAidTent,
    /// The Factory's E (`factions/gdo/structures/factory.md > Placeholder stats`). Its type is in the game, so its
    /// label is its type's ([`Planned::label`]).
    Prospector,
    /// The Twister's R and F, its mines' commands (`factions/gdo/units/twister.md > Placeholder stats`)'s
    /// (`crate::kinds::gdo::twister`).
    LayMine,
    BuyMine,
    /// The Shadebringer's F, its Cover (`factions/syndicate/units/shadebringer.md > Placeholder stats`)'s, which gives
    /// the Shadebringer its smoke tank (`super::syndicate::shadebringer`).
    Cover,
    /// The Subterranean Transport's R (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`):
    /// Burrow on its surfaced type, Surface on its burrowed one's (`super::syndicate::transport`).
    Burrow,
    Surface,
}

impl Planned {
    /// Every one, in declaration order.
    pub const ALL: [Planned; 23] = [
        Planned::AlloyFurnace,
        Planned::EssenceRefinery,
        Planned::FluxReactor,
        Planned::ExophysicsEngine,
        Planned::Skylance,
        Planned::FusionCore,
        Planned::PlasmaTurret,
        Planned::RelayArray,
        Planned::NavigationSpire,
        Planned::PsionicAmplifier,
        Planned::StructuralAnalyzer,
        Planned::Scout,
        Planned::Lancer,
        Planned::PsionicUnit,
        Planned::Specter,
        Planned::Bunker,
        Planned::FirstAidTent,
        Planned::Prospector,
        Planned::LayMine,
        Planned::BuyMine,
        Planned::Cover,
        Planned::Burrow,
        Planned::Surface,
    ];

    /// Its name, the design's.
    pub fn name(self) -> &'static str {
        match self {
            Planned::AlloyFurnace => "Alloy Furnace",
            Planned::EssenceRefinery => "Essence Refinery",
            Planned::FluxReactor => "Flux Reactor",
            Planned::ExophysicsEngine => "Exophysics Engine",
            Planned::Skylance => "Skylance",
            Planned::FusionCore => "Fusion Core",
            Planned::PlasmaTurret => "Plasma Turret",
            Planned::RelayArray => "Relay Array",
            Planned::NavigationSpire => "Navigation Spire",
            Planned::PsionicAmplifier => "Psionic Amplifier",
            Planned::StructuralAnalyzer => "Structural Analyzer",
            Planned::Scout => "Scout",
            Planned::Lancer => "Lancer",
            Planned::PsionicUnit => "Psionic unit",
            Planned::Specter => "Specter",
            Planned::Bunker => "Bunker",
            Planned::FirstAidTent => "First Aid Tent",
            Planned::Prospector => "Prospector",
            Planned::LayMine => "Lay Mine",
            Planned::BuyMine => "Buy Mine",
            Planned::Cover => "Cover",
            Planned::Burrow => "Burrow",
            Planned::Surface => "Surface",
        }
    }

    /// Its button's label: a placeholder for its icon, the initials of its name, as a building warped in and a unit
    /// trained are labelled by their type's tag (`PanelCommand::label`). A one-word name's is its first and last
    /// letters, as the Scout's `ST` (`SC` is the crystal patch's). A command has its own, as the Tunnel's `Upgr.`; an
    /// entry's type takes its label with it into the game (`crate::kinds`). The Twister's mine commands are named by
    /// their first words, `Lay` and `Buy`, as the Drone Operator's Launch Drone is `Launch`. The Shadebringer's Cover
    /// is `Cover`, as its Sludge is `Sludge` (`PanelCommand::Toggle`). The Transport's R is `Burrow` (6 letters, as
    /// `Shroud`) and a shortening of Surface, `Surf.`, as Undeploy's is `Undep.`.
    pub fn label(self) -> &'static str {
        match self {
            Planned::AlloyFurnace => "AF",
            Planned::EssenceRefinery => "ER",
            Planned::FluxReactor => "FR",
            Planned::ExophysicsEngine => "EE",
            Planned::Skylance => "SK",
            Planned::FusionCore => "FC",
            Planned::PlasmaTurret => "PT",
            Planned::RelayArray => "RA",
            Planned::NavigationSpire => "NS",
            Planned::PsionicAmplifier => "PA",
            Planned::StructuralAnalyzer => "SA",
            Planned::Scout => "ST",
            Planned::Lancer => "LA",
            Planned::PsionicUnit => "PU",
            Planned::Specter => "SPR",
            Planned::Bunker => "BKR",
            Planned::FirstAidTent => "FAT",
            Planned::Prospector => "PR",
            Planned::LayMine => "Lay",
            Planned::BuyMine => "Buy",
            Planned::Cover => "Cover",
            Planned::Burrow => "Burrow",
            Planned::Surface => "Surf.",
        }
    }

    /// Whether it is a unit, of a production panel; else a building, of the Beacon's Warp In menus, the Tunnel's
    /// ExpandMenu, the Field Engineer's Construct menu or the Deployment Center's build menus.
    pub fn is_unit(self) -> bool {
        matches!(
            self,
            Planned::Scout | Planned::Lancer | Planned::PsionicUnit | Planned::Specter | Planned::Prospector
        )
    }

    /// Whether it is a building of the Deployment Center's build menus: none is, every one of them live.
    pub fn is_constructed(self) -> bool {
        false
    }

    /// The full name of its button (`PanelCommand::name`): the command it will be, `Train Scout` or `Warp In Alloy
    /// Furnace`, as a unit in the game is trained and a building warped in; `Build Factory`, as the Deployment Center's
    /// buildings are constructed (`PanelCommand::Construct`). The Field Engineer's as the design names its abilities
    /// (`factions/gdo/units/field_engineer.md > Abilities`). The Twister's mines' commands by their names, as the
    /// design names them; the Shadebringer's Cover by its name, as its Sludge's toggle is; and the Subterranean
    /// Transport's R alike.
    pub fn command_name(self) -> String {
        if matches!(
            self,
            Planned::LayMine | Planned::BuyMine | Planned::Cover | Planned::Burrow | Planned::Surface
        ) {
            self.name().to_string()
        } else if self == Planned::FirstAidTent {
            format!("Set up {}", self.name())
        } else if self == Planned::Bunker {
            format!("Build {}", self.name())
        } else if self.is_unit() {
            format!("Train {}", self.name())
        } else if self.is_constructed() {
            format!("Build {}", self.name())
        } else {
            format!("Warp In {}", self.name())
        }
    }
}
