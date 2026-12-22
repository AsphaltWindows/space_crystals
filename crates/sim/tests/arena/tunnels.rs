//! The Syndicate's Tunnels in an Arena part (`core/arena.md > Setup`, What can be placed; `core/arena.md > Running cost
//! totals`): the tier a placed Tunnel starts at, the units placed in the Network, what validation says of them and of
//! the expansions that need a Tunnel, their prices, and the Network's part in a fight.

use super::*;
use sc_sim::augmentation::Augmentation;
use sc_sim::buffs::BuffKind;
use sc_sim::{ArenaOccupant, ArenaProblem, Command, ScenarioProblem, SimEvent, TunnelCommand};

const TUNNEL: ObjectKind = ObjectKind::Tunnel;
const CHAMBER: ObjectKind = ObjectKind::NullChamber;

fn syndicate(objects: Vec<ArenaObject>) -> Scenario {
    fight(side(Faction::Syndicate, objects), side(Faction::Syndicate, vec![]))
}

/// A Tunnel at tile (`x`, 20) at `tier`.
fn tunnel(x: i32, tier: Option<u8>) -> ArenaObject {
    ArenaObject {
        tier,
        ..structure(TUNNEL, x, 20)
    }
}

fn inside(kind: ObjectKind) -> ArenaOccupant {
    ArenaOccupant {
        kind,
        energy: None,
        augmentation: Augmentation::default(),
    }
}

/// `tunnel` holding `kinds` in the Network.
fn holding(mut tunnel: ArenaObject, kinds: &[ObjectKind]) -> ArenaObject {
    tunnel.occupants = kinds.iter().map(|&kind| inside(kind)).collect();
    tunnel
}

fn problems(scenario: &Scenario) -> Vec<(usize, Option<usize>, ArenaProblem)> {
    (scenario.validate().into_iter())
        .map(|p| match p {
            ScenarioProblem::ArenaObject {
                index,
                occupant,
                problem,
                ..
            } => (index, occupant, problem),
            other => panic!("another problem: {other:?}"),
        })
        .collect()
}

#[test]
fn a_tier_survives_json_and_a_file_without_one_is_tier_1() {
    let placed = tunnel(20, Some(3));
    let back: ArenaObject = serde_json::from_str(&serde_json::to_string(&placed).unwrap()).unwrap();
    assert_eq!((back.tier, back.tunnel_tier()), (Some(3), Some(3)));

    let base = serde_json::to_value(tunnel(20, None)).unwrap();
    assert!(base.get("tier").is_none(), "left out at the base tier: {base}");
    let back: ArenaObject = serde_json::from_value(base).unwrap();
    assert_eq!((back.tier, back.tunnel_tier()), (None, Some(1)));
    assert_eq!(unit(ObjectKind::Agent, 1.0, 1.0).tunnel_tier(), None);
}

#[test]
fn a_tunnel_starts_at_its_tiers_max_hp() {
    for (tier, hp) in [(None, 600.0), (Some(1), 600.0), (Some(2), 800.0), (Some(3), 1000.0)] {
        let t = started(syndicate(vec![tunnel(20, tier)]));
        let o = of_kind(t.sim(), TUNNEL);
        assert_eq!(o.hp, Some(hp), "tier {tier:?}");
        assert_eq!(o.tunnel.as_ref().unwrap().tier, tier.unwrap_or(1));
    }
}

#[test]
fn units_placed_in_the_network_start_in_it() {
    let one = holding(tunnel(20, Some(2)), &[ObjectKind::Agent, ObjectKind::AssaultBike]);
    let t = started(syndicate(vec![one, unit(ObjectKind::Agent, 900.0, 900.0)]));
    let held: Vec<ObjectKind> = t.sim().network(P1).map(|h| h.object.kind).collect();
    assert_eq!(held, [ObjectKind::Agent, ObjectKind::AssaultBike]);
    let on_map = t.sim().objects().filter(|o| o.kind == ObjectKind::Agent).count();
    assert_eq!(on_map, 1, "only the one placed on the map");
}

#[test]
fn a_tier_for_a_kind_without_tiers() {
    let mut agent = unit(ObjectKind::Agent, 900.0, 900.0);
    agent.tier = Some(2);
    assert_eq!(problems(&syndicate(vec![agent])), [(0, None, ArenaProblem::NoTiers)]);
}

#[test]
fn a_tier_outside_the_tunnels() {
    for tier in [0, 4] {
        assert_eq!(
            problems(&syndicate(vec![tunnel(20, Some(tier))])),
            [(0, None, ArenaProblem::NoSuchTier { tiers: 3 })],
            "tier {tier}"
        );
    }
}

#[test]
fn an_occupant_the_tiers_do_not_let_through() {
    let at_1 = holding(tunnel(20, None), &[ObjectKind::Agent, ObjectKind::AssaultBike]);
    assert_eq!(
        problems(&syndicate(vec![at_1])),
        [(0, Some(1), ArenaProblem::NoTransit)]
    );
    let at_2 = holding(tunnel(20, Some(2)), &[ObjectKind::AssaultBike]);
    assert_eq!(problems(&syndicate(vec![at_2.clone()])), []);
    // Any of the side's Tunnels lets it through, not only the one it is placed in.
    let held_by_1 = holding(tunnel(30, None), &[ObjectKind::AssaultBike]);
    assert_eq!(problems(&syndicate(vec![at_2, held_by_1])), []);
}

#[test]
fn a_structure_as_an_occupant_of_the_network() {
    let one = holding(tunnel(20, Some(3)), &[CHAMBER]);
    assert_eq!(
        problems(&syndicate(vec![one])),
        [(0, Some(0), ArenaProblem::NotAdmitted)]
    );
}

/// A Tunnel is 4 tiles square at (`x`, 20); its area reaches 2, 3 and 4 tiles past it at tiers 1, 2 and 3. A Null
/// Chamber (2 tiles square) outside every area of the side's Tunnels is refused, one in the area of a tier-2 Tunnel
/// stands (`core/arena.md > Setup`, What can be placed; `factions/syndicate/tunnel_area_and_space.md > Tunnel Area`).
#[test]
fn an_expansion_outside_every_tunnel_area_is_refused() {
    let far = structure(CHAMBER, 30, 30);
    let none = ArenaProblem::NoTunnelArea;
    assert_eq!(problems(&syndicate(vec![far.clone()])), [(0, None, none)]);
    assert_eq!(
        problems(&syndicate(vec![tunnel(20, Some(3)), far.clone()])),
        [(1, None, none)]
    );
    let near = structure(CHAMBER, 24, 20);
    assert_eq!(problems(&syndicate(vec![near, tunnel(20, Some(2))])), []);
    // The Laser Turret is not refused wherever it stands.
    assert_eq!(
        problems(&syndicate(vec![structure(ObjectKind::LaserTurret, 30, 30)])),
        []
    );
}

/// In the area of a tier-1 Tunnel the chamber is refused for tier, naming the Tunnel, even with another tier-2 Tunnel
/// of the side elsewhere; in the area of the tier-2 one it stands, and where two areas hold it either Tunnel at the
/// tier will do.
#[test]
fn an_expansion_takes_its_tier_from_the_tunnel_whose_area_holds_it() {
    let low = ArenaProblem::TunnelTooLow {
        tier: 2,
        has: 1,
        at: TilePos::new(20, 20),
    };
    let chamber = structure(CHAMBER, 24, 20);
    assert_eq!(
        problems(&syndicate(vec![tunnel(20, None), tunnel(40, Some(2)), chamber.clone()])),
        [(2, None, low)]
    );
    let beside = structure(CHAMBER, 45, 20);
    assert_eq!(
        problems(&syndicate(vec![tunnel(20, None), tunnel(40, Some(2)), beside])),
        []
    );
    // Between a tier-1 Tunnel (area to x 25) and a tier-2 one (area from x 23): both hold it.
    assert_eq!(
        problems(&syndicate(vec![tunnel(20, None), tunnel(26, Some(2)), chamber])),
        []
    );
}

/// Two Tunnels at tiers 1 and 2 total 3 Supplies: construction 0 and 1, and the first upgrade to tier 2, 2
/// (`factions/syndicate/tunnels.md > Cost Scaling`); the Supplies are the army's own figure.
#[test]
fn tunnels_total_their_construction_and_upgrades_in_supplies() {
    let totals = side(Faction::Syndicate, vec![tunnel(20, None), tunnel(30, Some(2))]).totals();
    assert_eq!(totals.army.supplies, 3);
    assert_eq!(
        (totals.army.crystals, totals.army.flux, totals.army.recruits),
        (0, 0, 0)
    );
    let alone = side(Faction::Syndicate, vec![tunnel(20, None)]).totals();
    assert_eq!(alone.army.supplies, 0, "the first Tunnel is free");
}

/// Two Tunnels at tier 1 total 0 and 1 Supplies, construction only.
#[test]
fn two_tier_1_tunnels_total_one_supply() {
    let totals = side(Faction::Syndicate, vec![tunnel(20, None), tunnel(30, None)]).totals();
    assert_eq!(totals.army.supplies, 1);
}

/// A Tunnel's occupants add their own prices to the total.
#[test]
fn the_networks_occupants_are_priced() {
    let bare = side(Faction::Syndicate, vec![tunnel(20, Some(2))]).totals();
    let held = side(
        Faction::Syndicate,
        vec![holding(tunnel(20, Some(2)), &[ObjectKind::Agent])],
    )
    .totals();
    let agent = sc_sim::economy::price::price(ObjectKind::Agent).unwrap();
    assert_eq!(held.army, bare.army.plus(agent));
}

/// The Network's part in a fight (`core/arena.md > Setup`, What can be placed): placed units are charged by the
/// placed Null Chamber, and ejected, an Agent comes out with Insight and a bike out of a tier-2 Tunnel.
#[test]
fn placed_units_are_charged_and_leave_the_network_with_insight() {
    let kinds = [ObjectKind::Agent, ObjectKind::Agent, ObjectKind::AssaultBike];
    let one = holding(tunnel(20, Some(2)), &kinds);
    let mut t = started(syndicate(vec![one, structure(CHAMBER, 24, 20)]));
    let id = id_of(t.sim(), TUNNEL);
    let agents: Vec<ObjectId> = (t.sim().network(P1))
        .filter(|h| h.object.kind == ObjectKind::Agent)
        .map(|h| h.object.id)
        .collect();
    assert_eq!(agents.len(), 2);

    let end = t.sim().tick() + 2000;
    while !agents
        .iter()
        .all(|&a| t.sim().held_unit(a).is_some_and(|h| h.service.charged()))
    {
        assert!(t.sim().tick() < end, "the Agents are not charged by tick {end}");
        t.step();
    }

    let eject = |kind| Command::Tunnel {
        tunnel: id,
        command: TunnelCommand::Eject { kind },
    };
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, eject(ObjectKind::Agent));
    t.at(tick, P1, eject(ObjectKind::AssaultBike));
    let end = tick + 600;
    let left = |t: &TestSim, kind: ObjectKind| {
        (t.events().iter())
            .filter_map(|(_, e)| match *e {
                SimEvent::LeftNetwork { unit, .. } => Some(unit),
                _ => None,
            })
            .filter(|&unit| t.sim().object(unit).is_some_and(|o| o.kind == kind))
            .collect::<Vec<_>>()
    };
    while left(&t, ObjectKind::Agent).is_empty() || left(&t, ObjectKind::AssaultBike).is_empty() {
        assert!(t.sim().tick() < end, "an Agent and a bike are not out by tick {end}");
        t.step();
    }
    let agent = left(&t, ObjectKind::Agent)[0];
    let o = t.sim().object(agent).unwrap();
    assert!(
        o.buffs.iter().any(|buff| buff.ability == BuffKind::NullChamber),
        "out with Insight: {:?}",
        o.buffs
    );
}
