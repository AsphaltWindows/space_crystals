//! The Specter's golden game (`factions/syndicate/units/specter.md`): an Attack on a Militant that its one bomb
//! kills, a Shift-queued Move flown unarmed, its flight home to a Tier 3 Tunnel
//! (`systems/mechanics/aircraft_landing.md > Network base`), its descent through the air entry door, its rearming by
//! a Vault and its ejection armed.

use std::cell::RefCell;

use sc_sim::{DebugCommand, SimConfig, TunnelCommand, network};

use super::*;

const TUNNEL: ObjectId = ObjectId(1);
const SPECTER: ObjectId = ObjectId(4);
const TARGET: ObjectId = ObjectId(5);
/// The Move queued after the Attack.
const MOVE_TO: Vec2 = Vec2::new(1700.0, 700.0);
const ORDER: Tick = 2;
/// The ticks the game pins: the bomb's release and landing, the entry into the network and the ejection. The Specter's
/// Range runs from its centre, so it flies 6 ticks farther before it releases; its flight home is then 4 ticks shorter.
const RELEASED: Tick = 56;
const LANDED: Tick = 104;
const ENTERED: Tick = 531;
const EJECT: Tick = ENTERED + 320;
const END: Tick = EJECT + 80;

#[derive(Default)]
struct Seen {
    launched: Vec<(Tick, Tick)>,
    died: Vec<Tick>,
    entered: Vec<Tick>,
    exited: Vec<Tick>,
    /// The ticks the Specter is over the entry door in its descent.
    descent: Vec<Tick>,
    /// Each of its orders, with the first tick it is current.
    orders: Vec<(Tick, OrderKind)>,
    /// The tick its ammo comes back inside the network.
    rearmed: Vec<Tick>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn player_debug(command: DebugCommand) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(command),
    }
}
/// Player 1 (the Syndicate) has a Tunnel at Tier 3 (a debug command stands for its upgrades), an Aerospace Assembly, a
/// Vault and a Specter; player 2 (the Cults) a Militant, which player 1's Guard wears down to 4 HP before the bomb
/// lands: its share of the blast, the bomb being spread over the circle (`systems/combat.md > AoEDamage`), is 11.46. At
/// [`ORDER`] the Specter is ordered to attack it and Shift-queued a Move: it drops its bomb, which lands 48 ticks
/// after the release and kills the Militant, flies the Move unarmed, then flies home, descends over the air entry door
/// for 48 ticks and goes in with its orders wiped; the Vault rearms it in 320 ticks, and it is ejected armed at
/// [`EJECT`].
/// goes in with its orders wiped; the Vault rearms it in 320 ticks, and it is ejected armed at [`EJECT`].
pub(crate) fn syndicate_specter() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(
            ObjectKind::AerospaceAssembly,
            Some(P1),
            SpawnAt::Tile(TilePos::new(8, 14)),
        )
        .spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(TilePos::new(16, 11)))
        .spawn(ObjectKind::Specter, Some(P1), at(11, 5))
        .spawn(ObjectKind::Militant, Some(P2), at(16, 5))
        .spawn(GUARD, Some(P1), at(16, 8));
    let tier = player_debug(DebugCommand::SetTier { id: TUNNEL, tier: 3 });
    let queued_move = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![SPECTER],
            kind: OrderKind::Move(Target::Point(MOVE_TO)),
            queue: true,
        },
    };
    let eject = PlayerCommand {
        player: P1,
        command: Command::Tunnel {
            tunnel: TUNNEL,
            command: TunnelCommand::Eject {
                kind: ObjectKind::Specter,
            },
        },
    };
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (1, tier),
            (1, order(P2, [TARGET.0], OrderKind::Hold)),
            (2, order(P1, [6], OrderKind::Attack(TARGET))),
            (ORDER, order(P1, [SPECTER.0], OrderKind::Attack(TARGET))),
            (ORDER, queued_move),
            (EJECT, eject),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            SEEN.with_borrow_mut(|seen| {
                for e in sim.events() {
                    match *e {
                        SimEvent::ProjectileLaunched { shooter, lands_at, .. } if shooter == SPECTER => {
                            seen.launched.push((tick, lands_at));
                        }
                        SimEvent::Died { id, .. } if id == TARGET => seen.died.push(tick),
                        SimEvent::EnteredNetwork { unit, .. } if unit == SPECTER => seen.entered.push(tick),
                        SimEvent::LeftNetwork { unit, .. } if unit == SPECTER => seen.exited.push(tick),
                        _ => {}
                    }
                }
                if let Some(o) = sim.object(SPECTER) {
                    let current = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
                    if let Some(current) = current {
                        let kind = current.order.kind;
                        if seen.orders.last().map(|&(_, last)| last) != Some(kind) {
                            seen.orders.push((tick, kind));
                        }
                    }
                    if network::door_lift(o).is_some() && o.mover.as_ref().is_some_and(|m| m.rise.is_none()) {
                        seen.descent.push(tick);
                    }
                } else if let Some(held) = sim.held_unit(SPECTER)
                    && held.object.aircraft.expect("ammo").ammo == 1
                    && seen.rearmed.is_empty()
                {
                    seen.rearmed.push(tick);
                }
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                assert_eq!(seen.launched, [(RELEASED, LANDED)], "one bomb, its fall 48 ticks");
                assert_eq!(LANDED - RELEASED, 48);
                assert_eq!(seen.died, [LANDED], "the bomb kills the Militant where it lands");
                let kinds: Vec<OrderKind> = seen.orders.iter().map(|&(_, kind)| kind).collect();
                assert_eq!(
                    kinds[..2],
                    [OrderKind::Attack(TARGET), OrderKind::Move(Target::Point(MOVE_TO))],
                    "{:?}",
                    seen.orders
                );
                assert!(
                    matches!(kinds.get(2), Some(OrderKind::Enter(TUNNEL))),
                    "home after the Move: {:?}",
                    seen.orders
                );
                assert_eq!(seen.descent.len(), 48, "its descent's ticks over the door");
                assert_eq!(seen.entered, [ENTERED]);
                assert_eq!(
                    seen.descent.last().map(|t| t + 1),
                    Some(ENTERED),
                    "in as the descent ends"
                );
                assert_eq!(seen.rearmed.len(), 1);
                assert_eq!(seen.rearmed[0] - ENTERED + 1, 320, "rearmed in 320 ticks");
                assert_eq!(seen.exited, [EJECT]);
            });
            let specter = sim.object(SPECTER).expect("out again");
            assert_eq!(specter.aircraft.expect("ammo").ammo, 1, "armed");
            assert!(
                specter.orders.as_ref().is_none_or(|orders| orders.current.is_none()),
                "its orders wiped"
            );
            assert!(sim.object(TARGET).is_none());
        },
    }
}
