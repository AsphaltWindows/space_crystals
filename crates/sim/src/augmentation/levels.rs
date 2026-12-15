//! Where a unit's amounts come from. A unit holds no level of its own, only which Augmentations it has
//! (`super::Augmentation`): its amounts are read from its owner's current research levels ([`Levels`]) whenever its
//! stats are, through [`Research`], so nothing on the unit goes stale when a level completes. The levels come from the
//! technologies of the Augmentations' lines its owner completed ([`Levels::of`]); a completed level takes the HP of every unit it
//! changes along with its MaxHP (`Sim::complete_research`). A defeated player's units keep their research as they turn
//! neutral, frozen at the defeat, so nothing on them changes ([`Research::levels_of`]).

use crate::defs::{Effect, ResearchLine};
use crate::ids::PlayerId;
use crate::object::Object;
use crate::player::Player;

/// A research level of one Augmentation's line: a column of the effects table (`factions/cults/augmentation.md >
/// Augmentation Effects`, `defs::AugmentationTable`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Level {
    /// "No research".
    #[default]
    NoResearch,
    L1,
    L2,
    L3,
}

impl Level {
    /// The four, in the table's order.
    pub const ALL: [Level; 4] = [Level::NoResearch, Level::L1, Level::L2, Level::L3];

    /// Its column of the effects table, from 0.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The level of a line's technology (`TechDef::level`): "No research" for 0, the table's last column beyond it.
    pub fn of_number(level: u8) -> Level {
        Level::ALL.get(usize::from(level)).copied().unwrap_or(Level::L3)
    }
}

/// A player's current levels of the two lines (`factions/cults/structures/temple.md > Research (first set)`): Enhanced
/// Constitution's and Improved Metabolism's, which the amounts of the Augmentation of each name follow.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Levels {
    pub constitution: Level,
    pub metabolism: Level,
}

impl Levels {
    /// Neither line researched: the table's "No research" column for both.
    pub const NONE: Levels = Levels {
        constitution: Level::NoResearch,
        metabolism: Level::NoResearch,
    };

    /// `player`'s current levels, from their line levels ([`LineLevels::of`]): here, and only here, so that every
    /// accessor follows (module docs).
    pub fn of(player: &Player) -> Levels {
        Levels::of_lines(LineLevels::of(player))
    }

    /// The levels of the two lines among `lines`: each a column of the table, its last beyond it
    /// ([`Level::of_number`]).
    pub fn of_lines(lines: LineLevels) -> Levels {
        Levels {
            constitution: Level::of_number(lines.level(ResearchLine::EnhancedConstitution)),
            metabolism: Level::of_number(lines.level(ResearchLine::ImprovedMetabolism)),
        }
    }

    /// The current level of `line`.
    pub fn line(self, line: ResearchLine) -> Level {
        match line {
            ResearchLine::EnhancedConstitution => self.constitution,
            ResearchLine::ImprovedMetabolism => self.metabolism,
            // No Augmentation follows the GDO's lines, nor the Syndicate's, nor the Cults' weapon and armour lines.
            ResearchLine::MissileWeapons
            | ResearchLine::BarrelWeapons
            | ResearchLine::FieldArmor
            | ResearchLine::VehiclePlating
            | ResearchLine::ReinforcedStructures
            | ResearchLine::ReinforcedAirframes
            | ResearchLine::LaserWeapons
            | ResearchLine::ExplosiveWeapons
            | ResearchLine::CombatSuits
            | ResearchLine::ArmoredChassis
            | ResearchLine::HardenedFuselages
            | ResearchLine::GunTuning
            | ResearchLine::WeldedArmor
            | ResearchLine::AircraftPlating
            | ResearchLine::ShieldGenerators
            | ResearchLine::EnergyWeapons
            | ResearchLine::AntimatterGenerators
            | ResearchLine::AdaptiveSuits
            | ResearchLine::AdaptivePlating
            | ResearchLine::AdaptiveSpaceframes => Level::NoResearch,
        }
    }
}

/// A player's completed level in every research line (`core/tech_and_research.md > Research > Shared Rules` 5), from
/// 0 for none: what every effect of a line reads, the Augmentations' amounts ([`Levels`]) and a weapon's Damage
/// (`AttackAttrs::upgrade`). Small and `Copy`, computed when read ([`LineLevels::of`]) and stored nowhere.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct LineLevels([u8; ResearchLine::ALL.len()]);

impl LineLevels {
    /// No line researched.
    pub const NONE: LineLevels = LineLevels([0; ResearchLine::ALL.len()]);

    /// `player`'s levels: each line's highest level among the technologies the player has completed
    /// (`Player::techs`), 0 for a line without one; a technology of no line counts for none. It allocates nothing; a
    /// player without any technology is the common case, and costs a branch.
    pub fn of(player: &Player) -> LineLevels {
        let mut lines = LineLevels::NONE;
        for tech in &player.techs {
            let def = tech.def();
            if let Some(line) = def.line {
                let level = &mut lines.0[line as usize];
                *level = (*level).max(def.level);
            }
        }
        lines
    }

    /// The completed level of `line`, 0 for none.
    #[inline]
    pub fn level(self, line: ResearchLine) -> u8 {
        self.0[line as usize]
    }

    /// These, with `line` at `level`: for tests, and for [`Research::at`].
    pub const fn with(mut self, line: ResearchLine, level: u8) -> LineLevels {
        self.0[line as usize] = level;
        self
    }

    /// Whether no line has a level.
    #[inline]
    pub fn is_none(self) -> bool {
        self == LineLevels::NONE
    }
}

/// Every player's research, as the stat accessors read it (module docs): `Object::max_hp_with`, `Object::movement`,
/// `Object::max_speed` and `combat::weapons` take one, and look up the unit's owner's [`Levels`] only for a unit that
/// has an Augmentation. Copy and small, so that a system holding the objects mutably takes it beside them (a borrow
/// of the players alone); the rest ask `Sim::research`.
#[derive(Copy, Clone, Debug)]
pub struct Research<'a> {
    source: Source<'a>,
    /// The players whose completed technologies change some kind's accelerations ([`Effect::Acceleration`]), a bit
    /// each ([`accelerating`]): `Object::movement_ref`'s one check before it reads a unit's kind's own numbers.
    accelerated: u64,
}

#[derive(Copy, Clone, Debug)]
enum Source<'a> {
    /// The game's players, each at their own levels ([`Levels::of`]).
    Players(&'a [Player]),
    /// Everyone at these.
    Everyone(LineLevels),
}

impl Research<'static> {
    /// No one's research: every amount at "No research". For tests, and for an object outside any game.
    pub const NONE: Research<'static> = Research::at(Levels::NONE);

    /// Everyone at `levels`, whatever their research: for tests, and for the units of one player whose levels change
    /// (`Sim::complete_research`).
    pub const fn at(levels: Levels) -> Self {
        let lines = LineLevels::NONE
            .with(ResearchLine::EnhancedConstitution, levels.constitution as u8)
            .with(ResearchLine::ImprovedMetabolism, levels.metabolism as u8);
        Research::at_lines(lines)
    }

    /// Everyone at the line levels `lines`, whatever their research: for tests.
    pub const fn at_lines(lines: LineLevels) -> Self {
        Research {
            source: Source::Everyone(lines),
            accelerated: 0,
        }
    }
}

impl<'a> Research<'a> {
    /// The research of `players`, the game's.
    pub fn new(players: &'a [Player]) -> Self {
        let accelerated = (players.iter())
            .filter(|player| {
                (player.techs.iter())
                    .any(|tech| (tech.def().effects.iter()).any(|effect| matches!(effect, Effect::Acceleration { .. })))
            })
            .fold(0, |bits, player| bits | bit(player.id));
        Self {
            source: Source::Players(players),
            accelerated,
        }
    }

    /// Whether `owner`'s technologies may change a kind's accelerations ([`Effect::Acceleration`]): false for no owner
    /// and for a player none of whose technologies has one; true for one whose have, and, rarely, for another player
    /// sharing its bit (ids 64 apart), whose effects the reader then finds empty.
    #[inline]
    pub fn may_accelerate(self, owner: Option<PlayerId>) -> bool {
        self.accelerated != 0 && owner.is_some_and(|id| self.accelerated & bit(id) != 0)
    }

    /// The levels that apply to `o` (module docs): its owner's, or, once it is neutral, those of the defeated player
    /// whose research it keeps, frozen at their defeat; none for an object that has neither.
    pub fn levels_of(self, o: &Object) -> Levels {
        Levels::of_lines(self.lines_of(o))
    }

    /// The current levels of `owner`'s research ([`Levels::of`]); none for an object without an owner, or one whose
    /// player isn't in the game.
    pub fn levels(self, owner: Option<PlayerId>) -> Levels {
        Levels::of_lines(self.lines(owner))
    }

    /// The line levels that apply to `o`, as [`Research::levels_of`] picks whose.
    pub fn lines_of(self, o: &Object) -> LineLevels {
        self.lines(o.owner.or(o.kept_research))
    }

    /// The effects of `owner`'s completed technologies (`TechDef::effects`, as `crate::tech_effects` reads them); none
    /// for no owner, one whose player isn't in the game, or everyone at test levels.
    pub fn effects(self, owner: Option<PlayerId>) -> impl Iterator<Item = &'static Effect> + 'a {
        let player = match self.source {
            Source::Players(players) => owner.and_then(|id| players.iter().find(|player| player.id == id)),
            Source::Everyone(_) => None,
        };
        (player.into_iter())
            .flat_map(|player| player.techs.iter())
            .flat_map(|tech| tech.def().effects.iter())
    }

    /// The current line levels of `owner`'s research ([`LineLevels::of`]); none for an object without an owner, or one
    /// whose player isn't in the game.
    pub fn lines(self, owner: Option<PlayerId>) -> LineLevels {
        match self.source {
            Source::Players(players) => {
                let player = owner.and_then(|id| players.iter().find(|player| player.id == id));
                player.map_or(LineLevels::NONE, LineLevels::of)
            }
            Source::Everyone(lines) => lines,
        }
    }
}

/// `id`'s bit among [`Research`]'s accelerating players: its id modulo 64.
fn bit(id: PlayerId) -> u64 {
    1 << (id.0 % 64)
}
