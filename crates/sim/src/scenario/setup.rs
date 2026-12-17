//! Who plays a map: the game setup. Factions are picked per slot when a game is set up, never by the map
//! (`core/map_editor.md > Map Types > Skirmish Default`).

use std::fmt;

use serde::{Deserialize, Serialize};

use super::MapDef;
use crate::ids::{PlayerId, SlotId};
use crate::player::Faction;
use crate::rng::Rng;
use crate::sim::SimConfig;

/// The RNG seed of a default setup.
pub const DEFAULT_SEED: u64 = 1;

/// The players of a game, its RNG seed and its game options.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSetup {
    /// `core/entities.md > Player`: player `n` is entry `n - 1`, so players are numbered `1..=n`.
    pub players: Vec<PlayerSetup>,
    pub seed: u64,
    /// The game options, such as whether debug commands are accepted.
    pub config: SimConfig,
}

/// `core/game_flow.md > Custom Game > Players`: what a player picks for its faction when a game is set up.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactionChoice {
    /// One of the four factions, picked when the game starts.
    Random,
    Faction(Faction),
}

/// Why a game can't be set up: `core/game_flow.md > Custom Game > Map`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SetupProblem {
    /// The map has fewer start positions than there are players.
    TooFewSlots { players: usize, slots: usize },
}

impl fmt::Display for SetupProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooFewSlots { players, slots } => {
                write!(
                    f,
                    "the map has {slots} start positions, fewer than the {players} players"
                )
            }
        }
    }
}

impl std::error::Error for SetupProblem {}

/// One player of a game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerSetup {
    pub name: String,
    pub faction: Faction,
    /// The slot the player takes: its start position, camera start and Starting Layout, and the objects the map
    /// gives that slot.
    pub slot: SlotId,
}

impl GameSetup {
    /// A player in every slot of `map`, in slot order, each with the faction `factions` gives its slot (GDO where it
    /// gives none) and named "Player n". Player `n` takes slot `n`. The default game options: no debug commands.
    pub fn per_slot(map: &MapDef, factions: &[Faction], seed: u64) -> Self {
        let players = map
            .slot_ids()
            .enumerate()
            .map(|(i, slot)| PlayerSetup {
                name: format!("Player {}", i + 1),
                faction: factions.get(i).copied().unwrap_or(Faction::Gdo),
                slot,
            })
            .collect();
        Self {
            players,
            seed,
            config: SimConfig::default(),
        }
    }

    /// A game of `choices.len()` players on `map`, rolled from `seed`: every [`FactionChoice::Random`] becomes one of
    /// [`Faction::ALL`], and the players take distinct slots of the map at random (a map with more start positions
    /// than players leaves some unused). Both rolls come from an [`Rng`] seeded by `seed`, so the same seed gives the
    /// same setup. The result is an ordinary setup that records what was rolled, so a replay and a restart keep it.
    /// Refused if the map has fewer slots than players.
    pub fn skirmish(map: &MapDef, choices: &[FactionChoice], seed: u64) -> Result<Self, SetupProblem> {
        let (players, slots) = (choices.len(), map.slots.len());
        if slots < players {
            return Err(SetupProblem::TooFewSlots { players, slots });
        }
        let mut rng = Rng::from_seed(seed);
        let mut free: Vec<SlotId> = map.slot_ids().collect();
        let players = choices
            .iter()
            .enumerate()
            .map(|(i, choice)| {
                let faction = match *choice {
                    FactionChoice::Faction(f) => f,
                    FactionChoice::Random => Faction::ALL[rng.below(Faction::ALL.len() as u32) as usize],
                };
                let slot = free.swap_remove(rng.below(free.len() as u32) as usize);
                PlayerSetup {
                    name: format!("Player {}", i + 1),
                    faction,
                    slot,
                }
            })
            .collect();
        Ok(Self {
            players,
            seed,
            config: SimConfig::default(),
        })
    }

    /// The default setup: a GDO player in every slot, player `n` in slot `n`, [`DEFAULT_SEED`] and no debug
    /// commands.
    pub fn default_for(map: &MapDef) -> Self {
        Self::per_slot(map, &[], DEFAULT_SEED)
    }

    /// The ids of the players, in order.
    pub fn player_ids(&self) -> impl Iterator<Item = PlayerId> + '_ {
        (0..self.players.len()).filter_map(PlayerId::from_index)
    }

    pub fn player(&self, id: PlayerId) -> Option<&PlayerSetup> {
        self.players.get(id.index()?)
    }

    /// The first player who takes `slot`.
    pub fn player_at(&self, slot: SlotId) -> Option<PlayerId> {
        let index = self.players.iter().position(|p| p.slot == slot)?;
        PlayerId::from_index(index)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::scenario::Slot;
    use crate::scenarios::dev_skirmish_map;
    use crate::sim::Sim;

    const RANDOM2: [FactionChoice; 2] = [FactionChoice::Random; 2];

    /// The dev map with `slots` start positions: its two, and copies of the first (not symmetric: only for rolls, not
    /// for building a `Sim`).
    fn map_with(slots: usize) -> MapDef {
        let mut map = dev_skirmish_map();
        while map.slots.len() < slots {
            let mut extra = map.slots[0].clone();
            extra.start.y += 4 * (map.slots.len() as i32 - 1);
            map.slots.push(extra);
        }
        map
    }

    #[test]
    fn slots_are_distinct_and_every_player_gets_every_slot() {
        let map = map_with(4);
        let mut seen = [BTreeSet::new(), BTreeSet::new()];
        for seed in 0..200 {
            let setup = GameSetup::skirmish(&map, &RANDOM2, seed).unwrap();
            let [a, b] = [&setup.players[0], &setup.players[1]];
            assert_ne!(a.slot, b.slot);
            for (p, seen) in [a, b].into_iter().zip(&mut seen) {
                assert!(map.slot(p.slot).is_some());
                seen.insert(p.slot);
            }
        }
        let all: BTreeSet<SlotId> = map.slot_ids().collect();
        assert_eq!(seen, [all.clone(), all]);
    }

    #[test]
    fn random_resolves_to_every_faction_and_a_choice_is_kept() {
        let map = map_with(2);
        let choices = [FactionChoice::Random, FactionChoice::Faction(Faction::Cults)];
        let mut seen = BTreeSet::new();
        for seed in 0..200 {
            let setup = GameSetup::skirmish(&map, &choices, seed).unwrap();
            assert_eq!(setup.players[1].faction, Faction::Cults);
            assert_eq!(setup.seed, seed);
            seen.insert(format!("{:?}", setup.players[0].faction));
        }
        assert_eq!(seen.len(), Faction::ALL.len());
    }

    #[test]
    fn the_same_seed_gives_the_same_setup() {
        let map = map_with(4);
        let roll = |seed| GameSetup::skirmish(&map, &RANDOM2, seed).unwrap();
        assert_eq!(roll(7), roll(7));
        assert!((0..50).any(|seed| roll(seed) != roll(seed + 1)));
    }

    #[test]
    fn too_few_slots_are_refused() {
        let map = map_with(2);
        let three = [FactionChoice::Random; 3];
        assert_eq!(
            GameSetup::skirmish(&map, &three, 1),
            Err(SetupProblem::TooFewSlots { players: 3, slots: 2 })
        );
        assert!(
            GameSetup::skirmish(&map, &three, 1)
                .unwrap_err()
                .to_string()
                .contains("fewer")
        );
    }

    #[test]
    fn a_sim_starts_each_player_at_its_slot() {
        let map = map_with(2);
        for seed in 0..8 {
            let setup = GameSetup::skirmish(&map, &[FactionChoice::Faction(Faction::Gdo); 2], seed).unwrap();
            let scenario = super::super::Scenario {
                map: map.clone(),
                setup,
                arena: None,
            };
            let sim = Sim::try_new(&scenario).expect("valid");
            for id in scenario.setup.player_ids() {
                let slot = scenario.setup.player(id).unwrap().slot;
                let start = map.slot(slot).unwrap().start;
                let at = glam::Vec2::new(start.x as f32, start.y as f32);
                let owned: Vec<_> = sim.objects().filter(|o| o.owner == Some(id)).collect();
                assert!(!owned.is_empty());
                let mean =
                    owned.iter().map(|o| o.pos).sum::<glam::Vec2>() / owned.len() as f32 / crate::units::SU_PER_GU;
                let nearest = (map.slots.iter())
                    .min_by(|a, b| {
                        let d = |s: &Slot| (glam::Vec2::new(s.start.x as f32, s.start.y as f32) - mean).length();
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap();
                assert_eq!(nearest.start, start, "seed {seed}: {id:?} is off its slot {at}");
            }
        }
    }
}
