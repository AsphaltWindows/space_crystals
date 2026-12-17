//! The combat AI (`sc_ai::combat`; `core/arena.md > The fight`): an Arena fight's computer side, in its two modes. Each
//! fight is a game of `Scenario::arena` on the standard ground, player 2 the combat AI's, which thinks before each step
//! as the client has it. Every command it gives is checked as it gives it: in its player's name, taken by the gate, and
//! naming only its player's units.

use sc_ai::{CombatAi, CombatMode};
use sc_sim::scenario::arena;
use sc_sim::{
    ArenaObject, ArenaSide, ArenaStart, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, Scenario, Sim, SpawnAt, Target, Tick, TickInputs, Vec2,
};

const P1: PlayerId = PlayerId(1);
/// The combat AI's player.
const P2: PlayerId = PlayerId(2);
/// Every fight here is over long before this tick.
const LIMIT: Tick = 3000;

fn peacekeeper(x: f32, y: f32) -> ArenaObject {
    ArenaObject::new(ObjectKind::Peacekeeper, SpawnAt::Point(Vec2::new(x, y)))
}

/// `n` Peacekeepers in a column at `x`, 80 apart, centred on y = 1800.
fn column(n: usize, x: f32) -> Vec<ArenaObject> {
    let top = 1800.0 - 40.0 * (n - 1) as f32;
    (0..n).map(|i| peacekeeper(x, top + 80.0 * i as f32)).collect()
}

/// A fight of two GDO sides on the standard ground: player 1 with `one` placed, player 2 with `two`.
fn fight(one: Vec<ArenaObject>, two: Vec<ArenaObject>) -> Scenario {
    let side = |objects| ArenaSide {
        objects,
        ..ArenaSide::new(Faction::Gdo)
    };
    Scenario::arena(
        arena::ground(),
        ArenaStart {
            sides: vec![side(one), side(two)],
        },
    )
}

/// `player`'s objects on the map, in id order.
fn owned(sim: &Sim, player: PlayerId) -> Vec<&Object> {
    sim.objects().filter(|o| o.owner == Some(player)).collect()
}

fn ids(objects: &[&Object]) -> Vec<ObjectId> {
    objects.iter().map(|o| o.id).collect()
}

/// Player 1's order to `units`.
fn order(units: Vec<ObjectId>, kind: OrderKind) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units,
            kind,
            queue: false,
        },
    }
}

/// Player 1's units move to stand just west of [`column`]s at x = 2600, within their reach.
fn close_in(sim: &Sim) -> PlayerCommand {
    order(
        ids(&owned(sim, P1)),
        OrderKind::Move(Target::Point(Vec2::new(2500.0, 1800.0))),
    )
}

/// A fight under way, player 2 the combat AI's (module docs).
struct Fight {
    sim: Sim,
    ai: CombatAi,
    /// The commands the AI gave, each with the tick it was for.
    given: Vec<(Tick, PlayerCommand)>,
    /// The state hash after each step.
    hashes: Vec<u64>,
}

impl Fight {
    fn start(scenario: &Scenario, mode: CombatMode) -> Self {
        Self {
            sim: Sim::new(scenario),
            ai: CombatAi::new(P2, mode),
            given: Vec::new(),
            hashes: Vec::new(),
        }
    }

    /// One step: the AI's commands, each checked (module docs), then player 1's `orders`.
    fn step(&mut self, orders: Vec<PlayerCommand>) {
        let tick = self.sim.tick() + 1;
        let mut commands = self.ai.think(&self.sim);
        for c in &commands {
            assert_eq!(c.player, P2, "tick {tick}: a command in another player's name: {c:?}");
            if let Err(reject) = self.sim.validate(c) {
                panic!("tick {tick}: the gate refuses {c:?}: {reject:?}");
            }
            if let Command::Order { units, .. } = &c.command {
                let theirs = |id: &&ObjectId| self.sim.object(**id).and_then(|o| o.owner) != Some(P2);
                let others: Vec<&ObjectId> = units.iter().filter(theirs).collect();
                assert_eq!(
                    others,
                    Vec::<&ObjectId>::new(),
                    "tick {tick}: {c:?} orders units not the AI's"
                );
            }
        }
        self.given.extend(commands.iter().map(|c| (tick, c.clone())));
        commands.extend(orders);
        self.sim.step(&TickInputs { commands });
        self.hashes.push(self.sim.state_hash());
    }

    /// Steps with no command of player 1's until the fight is over; panics if it isn't by [`LIMIT`].
    fn play_to_the_end(&mut self) {
        while self.sim.outcome().is_none() {
            assert!(self.sim.tick() < LIMIT, "the fight isn't over by tick {LIMIT}");
            self.step(Vec::new());
        }
    }

    fn winners(&self) -> Vec<PlayerId> {
        (self.sim.outcome()).map_or_else(Vec::new, |outcome| outcome.winners.clone())
    }
}

/// Attack-move: player 2's four Peacekeepers, placed out of sight of player 1's two, which stand far apart, close in on
/// the nearer, the enemy nearest their centroid, all four at once; once it is gone, all of them are re-aimed at the
/// other at once, and they win. Player 1's units are left idle.
#[test]
fn attack_move_closes_in_and_wins_against_a_weaker_army() {
    let scenario = fight(
        vec![peacekeeper(600.0, 1800.0), peacekeeper(1800.0, 1800.0)],
        column(4, 2600.0),
    );
    let mut f = Fight::start(&scenario, CombatMode::AttackMove);
    let enemies = owned(&f.sim, P1);
    let near = (enemies.iter())
        .find(|o| o.pos.x > 1000.0)
        .expect("the nearer enemy")
        .id;
    let far = (enemies.iter())
        .find(|o| o.pos.x < 1000.0)
        .expect("the farther enemy")
        .id;
    let mut targets = Vec::new();
    while f.sim.outcome().is_none() {
        assert!(f.sim.tick() < LIMIT, "the fight isn't over by tick {LIMIT}");
        let army = ids(&owned(&f.sim, P2));
        let enemies: Vec<(ObjectId, Vec2)> = owned(&f.sim, P1).iter().map(|o| (o.id, o.pos)).collect();
        let aims = |ai: &CombatAi| army.iter().map(|&unit| ai.target(unit)).collect::<Vec<_>>();
        let before = aims(&f.ai);
        f.step(Vec::new());
        let after = aims(&f.ai);
        if after == before {
            continue;
        }
        let target = after[0].expect("a target");
        assert_eq!(after, vec![Some(target); army.len()], "every unit has the new target");
        let at = (enemies.iter())
            .find(|(id, _)| *id == target)
            .expect("the target, one of player 1's")
            .1;
        let aimed = Command::Order {
            units: army,
            kind: OrderKind::AttackMove(at),
            queue: false,
        };
        let (tick, last) = f.given.last().expect("an order at the new target");
        assert_eq!(
            (*tick, &last.command),
            (f.sim.tick(), &aimed),
            "every unit is aimed at a new target"
        );
        targets.push(target);
    }
    assert_eq!(targets, [near, far]);
    assert_eq!(f.winners(), [P2]);
}

/// Hold: player 2's three Peacekeepers get one Hold order on the first tick and no command after it. They stay where
/// they were placed, every tick, and shoot down player 1's Peacekeeper, which comes to stand within their reach.
#[test]
fn hold_keeps_its_units_where_they_were_placed_firing_at_an_enemy_in_reach() {
    let scenario = fight(vec![peacekeeper(1000.0, 1800.0)], column(3, 2600.0));
    let mut f = Fight::start(&scenario, CombatMode::Hold);
    let placed: Vec<(ObjectId, Vec2)> = owned(&f.sim, P2).iter().map(|o| (o.id, o.pos)).collect();
    let held = Command::Order {
        units: placed.iter().map(|(id, _)| *id).collect(),
        kind: OrderKind::Hold,
        queue: false,
    };
    let intruder = close_in(&f.sim);
    f.step(vec![intruder]);
    while f.sim.outcome().is_none() {
        assert!(f.sim.tick() < LIMIT, "the fight isn't over by tick {LIMIT}");
        f.step(Vec::new());
        for (id, at) in &placed {
            if let Some(unit) = f.sim.object(*id) {
                assert_eq!(unit.pos, *at, "tick {}: held unit {id:?} has moved", f.sim.tick());
            }
        }
    }
    let hold = PlayerCommand {
        player: P2,
        command: held,
    };
    assert_eq!(
        f.given,
        [(1, hold)],
        "one Hold order, on the first tick, and nothing more"
    );
    assert_eq!(f.winners(), [P2], "the held units shot player 1's down");
}

/// The same fight gives the same commands: two runs of each mode, with player 1's units moving into reach, give the
/// same commands on the same ticks and the same game after each step.
#[test]
fn the_same_fight_gives_the_same_commands() {
    let scenario = fight(column(2, 1000.0), column(4, 2600.0));
    for mode in [CombatMode::AttackMove, CombatMode::Hold] {
        let run = || {
            let mut f = Fight::start(&scenario, mode);
            let intruders = close_in(&f.sim);
            f.step(vec![intruders]);
            f.play_to_the_end();
            (f.given, f.hashes)
        };
        let (one, two) = (run(), run());
        assert!(!one.0.is_empty(), "{mode:?}: the AI gave commands");
        assert_eq!(one, two, "{mode:?}");
    }
}

/// The AI orders only its player's units: in a fight whose sides stand among each other, in either mode, it gives
/// orders, and every one of them names player 2's units only (each step checks it).
#[test]
fn it_never_commands_the_other_sides_objects() {
    let mut mixed = column(3, 2450.0);
    mixed.extend(column(2, 2750.0));
    let scenario = fight(mixed, column(4, 2600.0));
    for mode in [CombatMode::AttackMove, CombatMode::Hold] {
        let mut f = Fight::start(&scenario, mode);
        f.play_to_the_end();
        let orders = (f.given.iter()).filter(|(_, c)| matches!(c.command, Command::Order { .. }));
        assert!(orders.count() > 0, "{mode:?}: the AI gave orders");
        assert!(f.given.iter().all(|(_, c)| c.player == P2), "{mode:?}");
    }
}
