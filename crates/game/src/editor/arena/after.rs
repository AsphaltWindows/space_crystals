//! After an Arena fight (`core/arena.md > After a fight`), and leaving one under way (`core/arena.md > The fight`,
//! Leaving mid-fight). A game is an Arena fight when its launch has combat AIs (`Launch::is_fight`): its playtest menu
//! (`crate::playtest_menu`) offers Edit beside Restart and Quit, F10's during the fight and the end's, and the end's
//! shows the fight's results above its buttons.
//!
//! - **The results** ([`FightResults`]), read off the fight's sim once it is over: the side left standing, or a draw;
//!   how long the fight took; and each side's survivors with their HP, its units and structures that the fight's end
//!   counts (the sim's own rule, `sc_sim::economy::defeat::counts`), those held off the map included (`Sim::held`:
//!   inside a structure, a Tunnel Network, or building a site).
//! - **Restart** is the playtest menu's (`crate::playtest_menu::restart`): the fight's own launch again, so the same
//!   setup, the same side played and the combat AIs in the same modes.
//! - **Edit** ([`edit_fight`]): the fight left as Quit leaves a game (`crate::front_end::launch::leave_to`: leaving is
//!   a defeat), and the setup's screen opened on the setup the fight started from (`super::start::KeptArena`) as it
//!   was left: its ground, what each side starts with and the fight's choices (`super::enter_arena`). Entering the
//!   screen from the main menu still opens a blank setup.

use bevy::prelude::*;
use sc_sim::economy::Price;
use sc_sim::economy::defeat::counts;
use sc_sim::{Faction, Object, ObjectId, ObjectKind, PlayerId, Sim, Tick};

use crate::editor::objects::faction_name;
use crate::front_end::AppScreen;
use crate::front_end::launch::leave_to;
use crate::hud::results::game_time;

use super::layout::figures;

/// How many survivors' HP a line of the results gives before the next line goes on. Placeholder (not in the design:
/// it keeps a line within the end panel's width).
const HP_PER_LINE: usize = 5;

/// A unit or structure of a side, left at the fight's end.
#[derive(Clone, Debug, PartialEq)]
pub struct Survivor {
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub hp: f32,
    /// Its MaxHP, with its Augmentations and its side's technologies (`Object::max_hp_with`).
    pub max_hp: f32,
    /// Whether it is held off the map (`Sim::held`).
    pub inside: bool,
}

impl Survivor {
    fn of(o: &Object, sim: &Sim, inside: bool) -> Self {
        let hp = o.hp.unwrap_or_default();
        Self {
            id: o.id,
            kind: o.kind,
            hp,
            max_hp: o.max_hp_with(sim.research()).unwrap_or(hp),
            inside,
        }
    }

    /// Its HP and MaxHP, rounded up as the info panel's are (`crate::hud::info_panel`).
    fn hp_text(&self) -> String {
        format!("{}/{}", self.hp.ceil(), self.max_hp.ceil())
    }
}

/// A side at the fight's end: its player (side `n` is player `n`), its faction and its survivors.
#[derive(Clone, Debug, PartialEq)]
pub struct SideResult {
    pub side: PlayerId,
    pub faction: Faction,
    /// Its units and structures left, as the fight's end counts them (`counts`): those on the map, then those held off
    /// it, each in id order.
    pub survivors: Vec<Survivor>,
    /// What its in-fight purchases would have cost (`Player::would_have_spent`; `core/arena.md > After a fight`).
    pub would_have_spent: Price,
}

impl SideResult {
    fn name(&self) -> String {
        format!("Side {} ({})", self.side.0, faction_name(self.faction))
    }
}

/// An Arena fight's results (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct FightResults {
    /// The side left standing; `None` for a draw.
    pub winner: Option<PlayerId>,
    /// The tick the fight ended in (`Outcome::tick`): how long it took, from its start at tick 0.
    pub ended: Tick,
    /// Every side, in id order.
    pub sides: Vec<SideResult>,
}

impl FightResults {
    /// The results of the fight `sim` plays, once it is over (`Sim::outcome`); `None` while it goes on.
    pub fn of(sim: &Sim) -> Option<Self> {
        let outcome = sim.outcome()?;
        let on_map = sim.objects().map(|o| (o, false));
        let held = sim.held().map(|h| (&h.object, true));
        let nothing_left = sim.config().defeat_when_nothing_left;
        let left: Vec<(&Object, bool)> = on_map.chain(held).filter(|(o, _)| counts(o, nothing_left)).collect();
        let sides = (sim.players().iter())
            .map(|p| SideResult {
                side: p.id,
                faction: p.faction,
                survivors: (left.iter())
                    .filter(|(o, _)| o.owner == Some(p.id))
                    .map(|&(o, inside)| Survivor::of(o, sim, inside))
                    .collect(),
                would_have_spent: p.would_have_spent.unwrap_or_default(),
            })
            .collect();
        Some(Self {
            winner: outcome.winners.first().copied(),
            ended: outcome.tick,
            sides,
        })
    }

    /// The lines the end's panel shows: who won, how long the fight took, then each side with its survivors, those of a
    /// kind (on the map, or held) on one line, or more, [`HP_PER_LINE`] to a line, each with its HP. What they give:
    /// `core/arena.md > After a fight`.
    pub fn lines(&self) -> Vec<String> {
        let title = match self.winner {
            Some(winner) => match self.sides.iter().find(|s| s.side == winner) {
                Some(side) => format!("{} wins", side.name()),
                None => format!("Side {} wins", winner.0),
            },
            None => "Draw: no side is left".to_string(),
        };
        let mut lines = vec![title, format!("The fight took {}", game_time(self.ended))];
        for side in &self.sides {
            lines.push(match side.survivors.len() {
                0 => format!("{}: nothing left", side.name()),
                n => format!("{}: {n} left", side.name()),
            });
            if side.would_have_spent != Price::default() {
                lines.push(format!("  Would have spent: {}", figures(side.would_have_spent)));
            }
            let mut groups: Vec<((ObjectKind, bool), Vec<String>)> = Vec::new();
            for s in &side.survivors {
                let key = (s.kind, s.inside);
                match groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, hps)) => hps.push(s.hp_text()),
                    None => groups.push((key, vec![s.hp_text()])),
                }
            }
            for ((kind, inside), hps) in groups {
                let name = kind.def().name;
                let label = if inside {
                    format!("{name} (inside)")
                } else {
                    name.to_string()
                };
                for (i, chunk) in hps.chunks(HP_PER_LINE).enumerate() {
                    let hps = chunk.join(", ");
                    lines.push(match i {
                        0 => format!("  {label}: {hps}"),
                        _ => format!("    {hps}"),
                    });
                }
            }
        }
        lines
    }
}

/// Set by Edit ([`edit_fight`]): the next entry into the Arena setup's screen opens the kept setup
/// (`super::start::KeptArena`) rather than a blank one (`super::enter_arena`).
#[derive(Resource, Debug)]
pub(super) struct EditKept;

/// Edit, from the playtest menu of an Arena fight (module docs): the fight left for its setup's screen, which opens on
/// the setup the fight started from.
pub fn edit_fight(world: &mut World) {
    world.insert_resource(EditKept);
    leave_to(world, AppScreen::ArenaSetup);
    info!("The fight was left for its setup");
}

#[cfg(test)]
mod tests {
    use sc_sim::scenario::arena;
    use sc_sim::{
        ArenaObject, ArenaOccupant, ArenaSide, ArenaStart, Command, DebugCommand, PlayerCommand, Scenario, SpawnAt,
        TICKS_PER_SECOND, TickInputs, TilePos,
    };

    use super::*;

    const P1: PlayerId = PlayerId(1);
    const P2: PlayerId = PlayerId(2);

    fn side(faction: Faction, objects: Vec<ArenaObject>) -> ArenaSide {
        ArenaSide {
            objects,
            ..ArenaSide::new(faction)
        }
    }

    fn unit(kind: ObjectKind, x: f32, y: f32) -> ArenaObject {
        ArenaObject::new(kind, SpawnAt::Point(Vec2::new(x, y)))
    }

    /// A fight of side 1, the GDO's, with `one` placed against side 2, the Cults', with `two`, started with the debug
    /// commands on.
    fn fight(one: Vec<ArenaObject>, two: Vec<ArenaObject>) -> Sim {
        let start = ArenaStart {
            sides: vec![side(Faction::Gdo, one), side(Faction::Cults, two)],
        };
        let mut scenario = Scenario::arena(arena::ground(), start);
        scenario.setup.config.debug = true;
        Sim::new(&scenario)
    }

    /// Steps `sim` one tick, removing every object of `players` in it.
    fn remove_all(sim: &mut Sim, players: &[PlayerId]) {
        let commands = (sim.objects())
            .filter(|o| o.owner.is_some_and(|owner| players.contains(&owner)))
            .map(|o| PlayerCommand {
                player: P1,
                command: Command::Debug(DebugCommand::Remove { id: o.id }),
            })
            .collect();
        sim.step(&TickInputs { commands });
    }

    /// The side left standing wins, with its survivors: its units and structures on the map, and the units held in a
    /// structure, each with its HP as the sim has it. The side defeated has none. Nothing while the fight goes on.
    #[test]
    fn the_winner_keeps_its_survivors_held_units_among_them() {
        let mut bunker = ArenaObject::new(ObjectKind::Bunker, SpawnAt::Tile(TilePos::new(30, 30)));
        bunker.occupants = vec![
            ArenaOccupant::new(ObjectKind::Peacekeeper),
            ArenaOccupant::new(ObjectKind::Peacekeeper),
        ];
        let one = vec![unit(ObjectKind::Peacekeeper, 1000.0, 1000.0), bunker];
        let mut sim = fight(one, vec![unit(ObjectKind::Gunner, 3500.0, 3500.0)]);
        assert_eq!(FightResults::of(&sim), None, "the fight goes on");

        remove_all(&mut sim, &[P2]);
        let results = FightResults::of(&sim).expect("the fight is over");
        assert_eq!(results.winner, Some(P1));
        assert_eq!(results.ended, sim.outcome().unwrap().tick);
        let sides: Vec<_> = results.sides.iter().map(|s| (s.side, s.faction)).collect();
        assert_eq!(sides, [(P1, Faction::Gdo), (P2, Faction::Cults)]);
        assert_eq!(results.sides[1].survivors, [], "the defeated side has none");
        let survivors = &results.sides[0].survivors;
        let kinds = |inside: bool| -> Vec<ObjectKind> {
            let mut kinds: Vec<_> = survivors
                .iter()
                .filter(|s| s.inside == inside)
                .map(|s| s.kind)
                .collect();
            kinds.sort();
            kinds
        };
        let mut on_map = vec![ObjectKind::Peacekeeper, ObjectKind::Bunker];
        on_map.sort();
        assert_eq!(kinds(false), on_map);
        assert_eq!(kinds(true), [ObjectKind::Peacekeeper; 2], "the units in the Bunker");
        for s in survivors {
            let o = (sim.object(s.id))
                .or_else(|| sim.held_unit(s.id).map(|h| &h.object))
                .expect("a survivor of the sim");
            assert_eq!(s.inside, sim.object(s.id).is_none());
            assert_eq!((s.kind, Some(s.hp)), (o.kind, o.hp));
            assert_eq!(Some(s.max_hp), o.max_hp_with(sim.research()));
            assert!(s.hp > 0.0);
        }
    }

    /// When the last of both sides fall in the same tick, the fight is a draw, and neither side has survivors.
    #[test]
    fn a_draw_has_no_winner_and_no_survivors() {
        let one = vec![unit(ObjectKind::Peacekeeper, 1000.0, 1000.0)];
        let mut sim = fight(one, vec![unit(ObjectKind::Gunner, 3500.0, 3500.0)]);
        remove_all(&mut sim, &[P1, P2]);
        let results = FightResults::of(&sim).expect("the fight is over");
        assert_eq!(results.winner, None);
        assert!(results.sides.iter().all(|s| s.survivors.is_empty()));
        assert_eq!(results.lines()[0], "Draw: no side is left");
    }

    /// The lines: who won, the fight's time, then each side, its survivors of a kind on one line, the HP rounded up,
    /// those held apart, and a long list going on on the next line.
    #[test]
    fn the_lines_give_the_winner_the_time_and_each_sides_survivors() {
        let survivor = |id: u32, kind: ObjectKind, hp: f32, inside: bool| Survivor {
            id: ObjectId(id),
            kind,
            hp,
            max_hp: 50.0,
            inside,
        };
        let (keeper, gunner) = (ObjectKind::Peacekeeper, ObjectKind::Gunner);
        let mut survivors = vec![
            survivor(1, keeper, 37.5, false),
            survivor(2, keeper, 12.0, true),
            survivor(3, keeper, 50.0, false),
        ];
        survivors.extend((10..16).map(|id| survivor(id, gunner, 40.0, false)));
        let results = FightResults {
            winner: Some(P2),
            ended: 62 * TICKS_PER_SECOND + 5,
            sides: vec![
                SideResult {
                    side: P1,
                    faction: Faction::Gdo,
                    survivors: Vec::new(),
                    would_have_spent: Price::default(),
                },
                SideResult {
                    side: P2,
                    faction: Faction::Cults,
                    survivors,
                    would_have_spent: Price::of_crystals(125),
                },
            ],
        };
        let (keeper, gunner) = (keeper.def().name, gunner.def().name);
        assert_eq!(
            results.lines(),
            [
                "Side 2 (Cults) wins".to_string(),
                "The fight took 1:02".to_string(),
                "Side 1 (GDO): nothing left".to_string(),
                "Side 2 (Cults): 9 left".to_string(),
                "  Would have spent: 125 Space Crystals".to_string(),
                format!("  {keeper}: 38/50, 50/50"),
                format!("  {keeper} (inside): 12/50"),
                format!("  {gunner}: 40/50, 40/50, 40/50, 40/50, 40/50"),
                "    40/50".to_string(),
            ]
        );
    }
}
