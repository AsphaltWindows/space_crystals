//! Games with the acquisition reach's sight inset at 0 (`tuning.orders.acquisition_sight_inset_gu`), in a test
//! program of their own, as `rules.rs`'s: the rules a game reads are the process's (`sc_sim::ruleset`), and the
//! `sim_*` programs' tests all play at once on the built-in ones. Each game here gets the built-in rules with the inset
//! at 0 by a SetRules in its first tick ([`ScenarioBuilder`]), and each test holds [`one_at_a_time`] for all of its
//! games.
//!
//! With the inset at 0 the reach (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`) is at
//! least the unbuffed SightRange, so that a Peacekeeper goes for a target beyond its Range, as these scenes need. The
//! rules they test (the way round the unit's own side, the Failure rule behind it, a firing position before a step
//! down) don't depend on the reach:
//! - `attack_behind_friends`: two AttackMove columns of Peacekeepers, and `no_room`, on the scene of
//!   `attack_behind_friends/scene.rs`;
//! - `attack_move_reach`: a corridor and a ledge, with the helpers of `attack_move_reach/scene.rs`.

mod attack_behind_friends;
mod attack_move_reach;

use std::sync::{Mutex, MutexGuard, PoisonError};

use sc_sim::testing::TestSim;
use sc_sim::{DebugCommand, Faction, ObjectKind, PlayerId, Ruleset, SpawnAt};

/// Held by each test for all of its games (module docs). A test that failed holding it leaves it to the next.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `sc_sim::testing::ScenarioBuilder`, whose game gets the built-in rules with the inset at 0 in its first tick.
struct ScenarioBuilder(sc_sim::testing::ScenarioBuilder);

impl ScenarioBuilder {
    fn new(ascii_map: &str) -> Self {
        Self(sc_sim::testing::ScenarioBuilder::new(ascii_map))
    }

    fn faction(self, player: PlayerId, faction: Faction) -> Self {
        Self(self.0.faction(player, faction))
    }

    fn spawn(self, kind: ObjectKind, owner: Option<PlayerId>, at: SpawnAt) -> Self {
        Self(self.0.spawn(kind, owner, at))
    }

    fn start(self) -> TestSim {
        let mut rules = Ruleset::builtin();
        // 0 in effect: the checks keep a tuning number the built-in rules have positive above 0 (`Ruleset::check`).
        rules.tuning.orders.acquisition_sight_inset_gu = f32::MIN_POSITIVE;
        let mut t = self.0.start();
        t.debug_at(1, DebugCommand::SetRules(Box::new(rules)));
        t
    }
}
