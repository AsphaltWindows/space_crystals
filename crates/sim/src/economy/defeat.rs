//! Defeat and the end of the game: `core/game_rules.md > Defeat Condition`, `core/game_rules.md > On Defeat` and
//! `core/game_rules.md > End of Game`, and the draw.
//!
//! - **Defeat** (T8): a player is defeated in the tick their owned-structure count drops to 0. Every structure counts,
//!   plates included (`core/game_rules.md > Defeat Condition`). A player who never owned a structure is never defeated,
//!   which keeps the sandboxes, the tests and the goldens alive. The count is compared between ticks: the players who
//!   own a structure as a tick starts ([`owners`], before its commands) against those who still own one at the end of
//!   its economy phase ([`step`], T5 step 5), after the debug removals of the commands and the deaths of phase 5e. So a
//!   structure that comes and goes within one tick (a debug Spawn and Remove in the same tick) never counted, and a
//!   player who loses their last structure and gains one in the same tick isn't defeated. The defeat is recorded in
//!   hashed state (`Player::defeated_at`) with a [`SimEvent::PlayerDefeated`], and the gate refuses every command from
//!   that player from then on (`Reject::Defeated`).
//! - **When nothing is left** (`SimConfig::defeat_when_nothing_left`; `core/arena.md > After a fight`, When it ends):
//!   in place of the last structure, a player is defeated in the tick they own nothing that counts ([`counts`]): no
//!   unit and no structure, on the map or held off it (`Sim::held`: inside a building, a Tunnel Network, or building a
//!   site), a Mirage illusion, a launched drone or a mine counting for nothing. The same comparison between ticks, so
//!   a player who never owned anything that counts is never defeated, and the same defeat, events and end.
//! - **Leaving** (`core/game_rules.md > End of Game`, leaving a game is a defeat): a player whose `Command::Leave` the
//!   gate accepts is defeated by the same check in the same tick, whether they own a structure or not, and whether or
//!   not they ever owned one. The leave lives only within its tick (the commands phase hands [`step`] its leavers), so
//!   it adds no state.
//! - **On defeat**: the player's units become neutral ([`to_neutral`]), and a leaver's buildings too
//!   (`Sim::abandon_buildings`).
//! - **Sides** ([`allied`]): the sim has no team or alliance data, so every player is their own side.
//! - **End of game**: the defeat that leaves at most one side standing ends the game ([`Outcome`]); when it leaves
//!   none, the game is a draw.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::augmentation::{LineLevels, Research};
use crate::combat::{self, upgrades};
use crate::defs::{Category, ResearchLine};
use crate::events::SimEvent;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::network::Held;
use crate::object::Object;
use crate::orders::Orders;
use crate::player::Player;
use crate::units::Tick;

/// How the game ended: recorded in the sim's hashed state in the tick it ends (`Sim::outcome`), and final. From then on
/// the gate refuses every command (`Reject::GameOver`), and the client stops the game, shows each player Victory,
/// Defeat or Draw and saves the replay.
///
/// **The draw** is the outcome without winners ([`Outcome::is_draw`]): a game ends with no side left standing exactly
/// when its last sides fall in one tick. Derived, not a field of its own, so the state, its hash and its files are as
/// they were: a game saved or recorded with that end loads as the draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    /// The tick in which the game ended: that of the defeat that left at most one side standing.
    pub tick: Tick,
    /// The players of the side left standing, in id order: they see Victory, everyone else Defeat. A side wins as
    /// one ("it wins"), so a team's players defeated before the end win with it. Empty when the last sides were
    /// defeated in the same tick: a draw, nobody wins and everyone sees Draw, the players
    /// defeated before it too.
    pub winners: Vec<PlayerId>,
}

impl Outcome {
    /// Whether `player` won: Victory for them; Defeat for everyone else, unless it is a draw.
    pub fn is_winner(&self, player: PlayerId) -> bool {
        self.winners.contains(&player)
    }

    /// Whether the game ended as a draw: every remaining side was defeated in its last tick,
    /// so nobody won, and every player sees Draw.
    pub fn is_draw(&self) -> bool {
        self.winners.is_empty()
    }
}

impl StateHash for Outcome {
    fn hash(&self, h: &mut StateHasher) {
        let Outcome { tick, winners } = self;
        tick.hash(h);
        winners.hash(h);
    }
}

/// Whether players `a` and `b` play on one side. The sim has no team or alliance data: fixed teams are deferred with
/// custom maps (`core/map_editor.md > Map Types > Custom`). So **every player is their own side**, with no allies. This
/// is the one place to change when teams come; the end of the game ([`step`]), `Sim::allies` and the client's spectator
/// fog follow it.
pub fn allied(a: PlayerId, b: PlayerId) -> bool {
    a == b
}

/// The players still in the game (not defeated) who own at least one object that counts ([`counts`]: a structure, or
/// with `nothing_left` a unit too, on the map among `objects` or `held` off it), in id order: what [`step`] compares
/// with at the end of the tick. Taken as a tick starts, before its commands. Nobody, once the game is over: no one is
/// defeated after the end.
pub(crate) fn owners(
    objects: &BTreeMap<ObjectId, Object>,
    held: &BTreeMap<ObjectId, Held>,
    players: &[Player],
    outcome: Option<&Outcome>,
    nothing_left: bool,
) -> Vec<PlayerId> {
    if outcome.is_some() {
        return Vec::new();
    }
    let mut owners = owners_now(objects, held, nothing_left);
    owners.retain(|&id| players.iter().any(|p| p.id == id && !p.is_defeated()));
    owners
}

/// Whether `o` keeps its owner in the game (module docs): a structure, any; with `nothing_left`
/// (`SimConfig::defeat_when_nothing_left`) a unit too, but a Mirage illusion (`Object::illusion_of`) and a launched
/// drone (`Object::tether`), which can't win alone (`core/arena.md > After a fight`). Never a mine or a resource.
pub fn counts(o: &Object, nothing_left: bool) -> bool {
    match o.def().category {
        Category::Structure => true,
        Category::Unit => nothing_left && o.illusion_of.is_none() && o.tether.is_none(),
        Category::Resource | Category::Mine => false,
    }
}

/// Every player who owns at least one object that counts ([`counts`]), in id order: among `objects`, and with
/// `nothing_left` among the units `held` off the map too.
fn owners_now(
    objects: &BTreeMap<ObjectId, Object>,
    held: &BTreeMap<ObjectId, Held>,
    nothing_left: bool,
) -> Vec<PlayerId> {
    let held = (nothing_left.then_some(held).into_iter()).flat_map(|held| held.values().map(|h| &h.object));
    let mut owners: Vec<PlayerId> = (objects.values().chain(held))
        .filter(|o| counts(o, nothing_left))
        .filter_map(|o| o.owner)
        .collect();
    owners.sort_unstable();
    owners.dedup();
    owners
}

/// The defeat check, the last step of the economy phase: each player of `owned_before` (who owned an object that counts
/// as the tick started, [`owners`]: a structure, or with `nothing_left` a unit too, on the map or `held` off it) who
/// owns none now, and each of `leavers` (whose leave the gate accepted in this tick's commands), is defeated in this
/// tick, in id order: `Player::defeated_at`, a [`SimEvent::PlayerDefeated`],
/// and their units become neutral ([`to_neutral`]); a leaver's buildings follow right after (`Sim::abandon_buildings`). Then, if at most one side is left
/// with a player who isn't defeated, the game ends in this tick ([`Outcome`], with a [`SimEvent::GameOver`] after the
/// defeats). Only a tick with a defeat can end the game, so a game that starts with a single side (a sandbox with one
/// player) goes on.
///
/// Before phase 5f, so that the transferred units' vision is gone in the tick of the defeat; before the path
/// knowledge, so that the grids of a player left without walkers go in the same tick (`paths::sync_known`).
#[expect(
    clippy::too_many_arguments,
    reason = "the defeat check's state, in the parts of the sim it reads and writes"
)]
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    held: &BTreeMap<ObjectId, Held>,
    players: &mut [Player],
    outcome: &mut Option<Outcome>,
    owned_before: &[PlayerId],
    leavers: &[PlayerId],
    nothing_left: bool,
    tick: Tick,
    events: &mut Vec<SimEvent>,
) {
    if (owned_before.is_empty() && leavers.is_empty()) || outcome.is_some() {
        return;
    }
    let owned_now = owners_now(objects, held, nothing_left);
    let mut defeated: Vec<PlayerId> = owned_before
        .iter()
        .copied()
        .filter(|p| owned_now.binary_search(p).is_err())
        .chain(leavers.iter().copied())
        .collect();
    defeated.sort_unstable();
    defeated.dedup();
    if defeated.is_empty() {
        return;
    }
    for &player in &defeated {
        if let Some(p) = players.iter_mut().find(|p| p.id == player) {
            p.defeated_at = Some(tick);
        }
        events.push(SimEvent::PlayerDefeated { player });
    }
    to_neutral(objects, &defeated, Research::new(players), tick);
    if let Some(end) = game_end(players, tick) {
        events.push(SimEvent::GameOver {
            winners: end.winners.clone(),
        });
        *outcome = Some(end);
    }
}

/// `core/game_rules.md > On Defeat`: the units of the `defeated` players stay on the map and belong to no one from
/// now on. Only a leaver can still own a structure here; their buildings are left to `Sim::abandon_buildings`, so no
/// producer is handed over with its queue, and a unit leaving the doorway of its producer was let go when the
/// building was removed.
///
/// Each unit:
/// - loses its orders, current and queued, and whatever it was doing by itself ([`Orders::default`]), and stands where
///   it is. A raised Riot Shield stays raised (it is a mode, not an order);
/// - disengages: an attack being aimed is cancelled, while one already being fired, and its cooldown, run on
///   (`systems/combat.md > AttackPhase`: not interruptible);
/// - plans its path again (`Mover::repath`): what it had was planned on its old owner's knowledge
///   grids, and a neutral unit plans on the true grids. A unit standing still has no goal to plan for, so today this
///   asks for nothing; it stays for whatever may keep a transferred unit moving;
/// - keeps its research: a unit whose stats follow its owner's research ([`keeps`]) keeps its owner's
///   (`Object::kept_research`), so its MaxHP, speed, weapon, Range and armour stay as they were: an Enhanced
///   Constitution Militant of a player with Level 1 stays at 80 MaxHP, a mine of a player with Advanced Minelaying keeps
///   its raised armour. The defeated player's levels and technologies are frozen at the defeat, and the unit stores only
///   whose they are, hashed while it has one (`augmentation::KeptResearchCapability`), so a game without research hashes
///   nothing new.
///
/// The rest follows from having no owner: from phase 5f of this tick on the units are no one's eyes, so their vision
/// counts for no one; they are never auto-targeted and never acquire a target themselves (`systems/combat.md >
/// ValidTarget`).
fn to_neutral(objects: &mut BTreeMap<ObjectId, Object>, defeated: &[PlayerId], research: Research, tick: Tick) {
    for o in objects.values_mut() {
        if !o.owner.is_some_and(|owner| defeated.contains(&owner)) || o.def().category == Category::Structure {
            continue;
        }
        if keeps(o, research, o.owner) {
            o.kept_research = o.owner;
        }
        o.owner = None;
        if let Some(orders) = &mut o.orders {
            *orders = Orders::default();
        }
        if let Some(attack) = &mut o.attack {
            attack.engage(None);
        }
        if let Some(mover) = &mut o.mover {
            mover.stop();
            mover.repath(tick);
        }
    }
}

/// `core/game_rules.md > End of Game`: the game ends once at most one side ([`allied`]) has a player who isn't
/// defeated. The winners are that side's players, all of them; nobody if no side is left, a draw.
fn game_end(players: &[Player], tick: Tick) -> Option<Outcome> {
    // One player of each side still standing.
    let mut standing: Vec<PlayerId> = Vec::new();
    for p in players.iter().filter(|p| !p.is_defeated()) {
        if !standing.iter().any(|&side| allied(side, p.id)) {
            standing.push(p.id);
        }
    }
    if standing.len() > 1 {
        return None;
    }
    let mut winners: Vec<PlayerId> = players
        .iter()
        .map(|p| p.id)
        .filter(|&id| standing.first().is_some_and(|&side| allied(side, id)))
        .collect();
    winners.sort_unstable();
    Some(Outcome { tick, winners })
}

/// Whether `o` keeps `player`'s research as it turns neutral ([`to_neutral`]; `core/game_rules.md > On Defeat`): its
/// stats follow `player`'s line levels ([`keeps_research`]) or `player`'s completed technologies change them
/// (`tech_effects::changes`: a Range or an armour).
pub(crate) fn keeps(o: &Object, research: Research, player: Option<PlayerId>) -> bool {
    keeps_research(o, research.lines(player)) || crate::tech_effects::changes(o, research, player)
}

/// Whether `o`, a unit whose owner's line levels are `lines`, has stats that follow its owner's research, and so keeps
/// it as it turns neutral (`core/game_rules.md > On Defeat`; [`to_neutral`]): an Augmentation, Shields that a level of
/// Shield Generators raises, whose amounts follow
/// their lines at every level, a weapon in hand that a level of its owner's raises, or a type whose armour a level of
/// its owner's raises (`combat::upgrades`). Not a unit whose owner has no level in its weapon's or its armour's line,
/// so a game without research keeps none but the augmented units'.
pub(crate) fn keeps_research(o: &Object, lines: LineLevels) -> bool {
    !o.augmentation.is_none()
        // Shields regenerate faster by Shield Generators (`shields::rate`).
        || (o.shields.is_some() && lines.level(ResearchLine::ShieldGenerators) > 0)
        || (!lines.is_none()
            && (upgrades::raises(combat::weapons_in_hand(o), lines) || upgrades::raises_armor(o.def(), lines)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Faction;

    fn players(defeated: &[u8]) -> Vec<Player> {
        (1..=3)
            .map(|i| Player {
                defeated_at: defeated.contains(&i).then_some(5),
                ..Player::starting(PlayerId(i), format!("P{i}"), Faction::Gdo)
            })
            .collect()
    }

    /// Every player is their own side (no teams): the game goes on while two players stand, and the last one wins;
    /// with nobody left, nobody wins: a draw.
    #[test]
    fn the_last_player_standing_wins() {
        assert_eq!(game_end(&players(&[]), 9), None);
        assert_eq!(game_end(&players(&[2]), 9), None);
        let end = game_end(&players(&[2, 3]), 9).unwrap();
        assert_eq!(end.winners, [PlayerId(1)]);
        assert_eq!(end.tick, 9);
        assert!(end.is_winner(PlayerId(1)) && !end.is_winner(PlayerId(2)));
        assert!(!end.is_draw());
        let draw = game_end(&players(&[1, 2, 3]), 9).unwrap();
        assert_eq!(draw.winners, []);
        assert!(draw.is_draw());
        assert!((1..=3).all(|i| !draw.is_winner(PlayerId(i))));
        assert!(allied(PlayerId(1), PlayerId(1)) && !allied(PlayerId(1), PlayerId(2)));
    }

    fn unit_of(id: u32, owner: u8) -> Object {
        Object::new(
            ObjectId(id),
            crate::defs::ObjectKind::Peacekeeper,
            Some(PlayerId(owner)),
            glam::Vec2::ZERO,
        )
    }

    fn map_of(objects: Vec<Object>) -> BTreeMap<ObjectId, Object> {
        objects.into_iter().map(|o| (o.id, o)).collect()
    }

    fn held_in_bunker(object: Object) -> (ObjectId, Held) {
        let held = Held {
            object,
            place: crate::network::Place::Building(ObjectId(99)),
            since: 0,
            entered: true,
            leaving: None,
            service: Default::default(),
            charge: Default::default(),
        };
        (held.object.id, held)
    }

    /// With `nothing_left` a unit keeps its owner in the game; without it only a structure does
    /// (`core/arena.md > After a fight`, When it ends).
    #[test]
    fn a_unit_counts_only_with_the_rule_on() {
        let objects = map_of(vec![unit_of(1, 1)]);
        let none = BTreeMap::new();
        assert_eq!(owners_now(&objects, &none, true), [PlayerId(1)]);
        assert_eq!(owners_now(&objects, &none, false), []);
    }

    /// An illusion, a launched drone and a mine can't keep a player in (`core/arena.md > After a fight`).
    #[test]
    fn an_illusion_a_launched_drone_and_a_mine_do_not_count() {
        let illusion = Object {
            illusion_of: Some(ObjectId(50)),
            ..unit_of(1, 1)
        };
        let drone = Object {
            tether: Some(crate::tether::Tether {
                operator: ObjectId(50),
                battery_until: 100,
            }),
            ..unit_of(2, 1)
        };
        let mine = Object::new(
            ObjectId(3),
            crate::defs::ObjectKind::Mine,
            Some(PlayerId(1)),
            glam::Vec2::ZERO,
        );
        let none = BTreeMap::new();
        for o in [illusion, drone, mine] {
            let id = o.id;
            assert_eq!(owners_now(&map_of(vec![o]), &none, true), [], "#{id:?}");
        }
        // A real unit beside them counts.
        let objects = map_of(vec![unit_of(4, 1)]);
        assert_eq!(owners_now(&objects, &none, true), [PlayerId(1)]);
    }

    /// A unit held off the map (in a building) counts while the rule is on, and only then.
    #[test]
    fn a_held_unit_counts_with_the_rule_on() {
        let objects = BTreeMap::new();
        let held: BTreeMap<_, _> = [held_in_bunker(unit_of(1, 2))].into();
        assert_eq!(owners_now(&objects, &held, true), [PlayerId(2)]);
        assert_eq!(owners_now(&objects, &held, false), []);
    }
}
