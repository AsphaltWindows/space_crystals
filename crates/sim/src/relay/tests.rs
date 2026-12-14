use super::*;
use crate::defs::UnitDef;
use crate::ruleset::{RuleField, Ruleset};

fn unit(rules: &mut Ruleset, kind: ObjectKind) -> &mut UnitDef {
    rules.defs.get_mut(kind).unit.as_mut().unwrap()
}

/// X1: the relay parts' numbers apply live (a reach, a link range, the armed attack's Range); having either part is
/// structure, the Battery's and the Prism's as another type's.
#[test]
fn the_relay_parts_are_structure_and_their_numbers_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    let deployed = ObjectKind::LaserBatteryDeployed;
    assert_eq!(
        changed(&|r| unit(r, deployed).relaying = Some(RelayingDef { reach: 3.0 })),
        None
    );
    assert_eq!(
        changed(&|r| {
            let relay = unit(r, ObjectKind::Prism).relay.as_mut().unwrap();
            relay.link_range = 2.0;
            relay.attack.range = 9.0;
        }),
        None,
        "its numbers"
    );
    assert_eq!(
        changed(&|r| unit(r, deployed).relaying = None),
        change("LaserBatteryDeployed", "relaying")
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Prism).relay = None),
        change("Prism", "relay")
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Phantom).relaying = Some(RelayingDef { reach: 8.0 })),
        change("Phantom", "relaying")
    );
}

/// X2: the parts are in a ruleset's data, and read back from it.
#[test]
fn the_relay_parts_are_data() {
    let builtin = Ruleset::builtin();
    let mut json = serde_json::to_value(&builtin).unwrap();
    assert_eq!(json["defs"]["LaserBatteryDeployed"]["unit"]["relaying"]["reach"], 8.0);
    assert_eq!(json["defs"]["Prism"]["unit"]["relay"]["link_range"], 8.0);
    assert_eq!(json["defs"]["Prism"]["unit"]["relay"]["attack"]["range"], 6.0);
    json["defs"]["Prism"]["unit"]["relay"]["link_range"] = 5.0.into();
    let mut back: Ruleset = serde_json::from_value(json).unwrap();
    assert_eq!(builtin.structural_diff(&back), None);
    assert_eq!(unit(&mut back, ObjectKind::Prism).relay.unwrap().link_range, 5.0);
}

/// The search: a chain of links within range, one link too long breaking it, and the start's own reach.
#[test]
fn the_search_follows_links_within_range() {
    let node = |id, x: f32| Node {
        id: ObjectId(id),
        pos: Vec2::new(x, 0.0),
        link: gu(8.0),
    };
    let nodes = [node(1, 0.0), node(2, gu(8.0)), node(3, gu(16.0)), node(4, gu(24.5))];
    let reached = search(&nodes, std::iter::once(0));
    assert_eq!(
        reached,
        vec![Some(0), Some(0), Some(1), None],
        "8 GU links; 8.5 GU is too far"
    );
    let reached = search(&nodes, std::iter::once(3));
    assert_eq!(reached, vec![None, None, None, Some(3)]);
}

/// Chain breaks and Prisms in stasis, with the real units on flat ground (`factions/syndicate/units/laser_battery.md >
/// Relay (ability, deployed only)`: its Chain breaks and A Prism in stasis). A Prism is put in stasis by setting its
/// `Object::stasis` (`crate::stasis`). The layout, centre to centre: the target Prism `T` at (1400, `Y`), a Prism `B`
/// north-west of it and `C` south-west, each 483 space units from `T` and 400 from each other; a Battery at `A` reaches
/// both, `B` nearer, one at `NORTH` reaches `B` only and one at `SOUTH` `C` only.
mod breaks {
    use super::*;
    use crate::defs::test_defs::TestDef;
    use crate::testing::{ScenarioBuilder, TestSim};
    use crate::{Command, DebugCommand, Faction, PlayerCommand, SimConfig, SimEvent, SpawnAt};

    const P1: PlayerId = PlayerId(1);
    const P2: PlayerId = PlayerId(2);
    const Y: f32 = 960.0;
    const A: Vec2 = Vec2::new(640.0, Y - 100.0);
    const NORTH: Vec2 = Vec2::new(640.0, Y - 300.0);
    const SOUTH: Vec2 = Vec2::new(640.0, Y + 300.0);
    const B: Vec2 = Vec2::new(960.0, Y - 200.0);
    const C: Vec2 = Vec2::new(960.0, Y + 200.0);
    const T: Vec2 = Vec2::new(1400.0, Y);

    /// Player 1's deployed Laser Batteries at `batteries` (ids from 1), its Prisms at `prisms` (ids on from theirs),
    /// and player 2's Peacekeeper, made to last (5000 HP), 5 grid units east of `T`, within the armed Prism's Range.
    fn field(batteries: &[Vec2], prisms: &[Vec2]) -> (TestDef, TestSim) {
        let mut pk = ObjectKind::Peacekeeper.def().clone();
        pk.max_hp = Some(5000.0);
        pk.unit.as_mut().unwrap().spells = crate::disable::any_disable(40);
        let pk = TestDef::set(pk);
        let flat = vec![".".repeat(60); 30].join("\n");
        let mut b = ScenarioBuilder::new(&flat)
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .config(SimConfig::DEBUG);
        for &at in batteries {
            b = b.spawn(ObjectKind::LaserBatteryDeployed, Some(P1), SpawnAt::Point(at));
        }
        for &at in prisms {
            b = b.spawn(ObjectKind::Prism, Some(P1), SpawnAt::Point(at));
        }
        b = b.spawn(
            ObjectKind::Peacekeeper,
            Some(P2),
            SpawnAt::Point(T + Vec2::new(gu(5.0), 0.0)),
        );
        let mut t = b.start();
        t.run_until(1);
        (pk, t)
    }

    fn relay_order(units: &[u32], prism: u32) -> PlayerCommand {
        let units = units.iter().map(|&id| ObjectId(id)).collect();
        let kind = OrderKind::Relay { prism: ObjectId(prism) };
        PlayerCommand {
            player: P1,
            command: Command::Order {
                units,
                kind,
                queue: false,
            },
        }
    }

    /// Runs `command` the next tick.
    fn give(t: &mut TestSim, command: Command) {
        let tick = t.sim().tick() + 1;
        t.at(tick, P1, command);
        t.step();
    }

    fn relay(t: &mut TestSim, units: &[u32], prism: u32) {
        let order = relay_order(units, prism);
        assert_eq!(t.sim().validate(&order), Ok(()));
        give(t, order.command);
    }

    fn remove(t: &mut TestSim, id: u32) {
        give(t, Command::Debug(DebugCommand::Remove { id: ObjectId(id) }));
    }

    /// Puts `id` in stasis for the next `ticks` ticks.
    fn freeze(t: &mut TestSim, id: u32, ticks: u32) {
        let until = t.sim().tick() + 1 + ticks;
        t.sim_mut().object_mut(ObjectId(id)).unwrap().stasis = Some(until);
    }

    fn lock(t: &TestSim, id: u32) -> Option<Relay> {
        t.sim().object(ObjectId(id)).unwrap().relay.clone()
    }

    fn chain(ids: &[u32]) -> Option<Relay> {
        Some(Relay::Lock(ids.iter().map(|&id| ObjectId(id)).collect()))
    }

    fn armed_by(ids: &[u32]) -> Option<Relay> {
        Some(Relay::Armed(ids.iter().map(|&id| ObjectId(id)).collect()))
    }

    /// Whether `id` still has its order (the relay).
    fn ordered(t: &TestSim, id: u32) -> bool {
        let o = t.sim().object(ObjectId(id)).unwrap();
        o.orders.as_ref().is_some_and(|orders| orders.current.is_some())
    }

    /// The hits `prism` lands in the next `ticks` ticks.
    fn hits(t: &mut TestSim, prism: u32, ticks: u32) -> usize {
        let mut hits = 0;
        for _ in 0..ticks {
            t.step();
            hits += (t.sim().events().iter())
                .filter(|e| matches!(e, SimEvent::Hit { attacker, .. } if *attacker == ObjectId(prism)))
                .count();
        }
        hits
    }

    /// Ends: the relay off at `units` and the target `prism`, their orders ended, the Prism disarmed.
    fn ended(t: &TestSim, units: &[u32], prism: u32) {
        for &unit in units {
            assert_eq!(lock(t, unit), None, "#{unit} relays nothing");
            assert!(!ordered(t, unit), "#{unit}'s order ends");
        }
        assert_eq!(lock(t, prism), None);
        assert!(t.sim().object(ObjectId(prism)).unwrap().attack.is_none(), "disarmed");
    }

    /// A Prism of the chain put in stasis: the next tick the lock takes the other path and the surges keep landing;
    /// after the stasis it stays there.
    #[test]
    fn a_prism_of_the_chain_in_stasis_reroutes_and_the_lock_stays_after() {
        let (_pk, mut t) = field(&[A], &[B, C, T]);
        relay(&mut t, &[1], 4);
        assert_eq!(lock(&t, 1), chain(&[2, 4]), "the nearer Prism");
        freeze(&mut t, 2, 40);
        t.step();
        assert_eq!(lock(&t, 1), chain(&[3, 4]));
        assert_eq!(lock(&t, 4), armed_by(&[1]));
        assert!(hits(&mut t, 4, 40) >= 2, "the surges keep landing");
        assert_eq!(t.sim().stasis_of(ObjectId(2)), None, "the stasis is over");
        assert!(hits(&mut t, 4, 20) >= 1);
        assert_eq!(lock(&t, 1), chain(&[3, 4]), "no switch back");
    }

    /// A Battery disabled (`crate::disable`; here by player 2's Peacekeeper, as the cast would) relays nothing, its
    /// order kept: the target Prism disarmed and no surge for the Disable's ticks. Released, it locks on again and the
    /// surges land.
    #[test]
    fn a_disabled_battery_relays_nothing_and_takes_its_relay_up_after() {
        let (_pk, mut t) = field(&[A], &[B, T]);
        relay(&mut t, &[1], 3);
        assert_eq!(lock(&t, 1), chain(&[2, 3]));
        let until = t.sim().tick() + 1 + 40;
        let disabled = crate::disable::Tether {
            caster: ObjectId(4),
            until,
        };
        t.sim_mut().object_mut(ObjectId(1)).unwrap().disabled = Some(disabled.into());
        t.step();
        assert_eq!(lock(&t, 1), None, "relays nothing");
        assert!(ordered(&t, 1), "its order kept");
        assert_eq!(lock(&t, 3), None, "disarmed");
        assert_eq!(hits(&mut t, 3, 39), 0);
        assert_eq!(t.sim().disabled_of(ObjectId(1)), None, "released");
        assert!(hits(&mut t, 3, 40) >= 1, "the surges land again");
        assert_eq!(lock(&t, 1), chain(&[2, 3]));
    }

    /// No other path: the relay ends, and nothing restarts after the stasis.
    #[test]
    fn with_no_other_path_a_prism_in_stasis_ends_the_relay() {
        let (_pk, mut t) = field(&[A], &[B, T]);
        relay(&mut t, &[1], 3);
        assert_eq!(lock(&t, 1), chain(&[2, 3]));
        freeze(&mut t, 2, 20);
        t.step();
        ended(&t, &[1], 3);
        assert_eq!(hits(&mut t, 3, 30), 0);
        assert_eq!(t.sim().stasis_of(ObjectId(2)), None);
        ended(&t, &[1], 3);
    }

    /// The target in stasis: the relay is cancelled, and nothing restarts after.
    #[test]
    fn the_target_in_stasis_cancels_the_relay() {
        let (_pk, mut t) = field(&[A], &[B, C, T]);
        relay(&mut t, &[1], 4);
        freeze(&mut t, 4, 20);
        t.step();
        ended(&t, &[1], 4);
        t.run(30);
        assert_eq!(t.sim().stasis_of(ObjectId(4)), None);
        ended(&t, &[1], 4);
    }

    /// While a Prism is in stasis it isn't highlighted, and neither a Relay to it nor one only through it passes the
    /// gate.
    #[test]
    fn a_prism_in_stasis_is_no_target_nor_link() {
        let (_pk, mut t) = field(&[A, NORTH], &[B, C, T]);
        let ids = |ids: &[u32]| ids.iter().map(|&id| ObjectId(id)).collect::<Vec<_>>();
        assert_eq!(t.sim().relay_targets(P1, &ids(&[2])), ids(&[3, 4, 5]));
        freeze(&mut t, 3, 20);
        assert_eq!(t.sim().relay_targets(P1, &ids(&[1])), ids(&[4, 5]));
        assert_eq!(
            t.sim().relay_targets(P1, &ids(&[2])),
            ids(&[]),
            "only through the frozen Prism"
        );
        let refused = |t: &TestSim, units: &[u32], prism: u32| t.sim().validate(&relay_order(units, prism));
        assert_eq!(refused(&t, &[1], 3), Err(Reject::RelayUnreachable(ObjectId(3))));
        assert_eq!(refused(&t, &[2], 5), Err(Reject::RelayUnreachable(ObjectId(5))));
        assert_eq!(refused(&t, &[1], 5), Ok(()));
    }

    /// A link Prism destroyed, or moved out of link range: the lock takes the other path and the surges keep
    /// landing. The target destroyed: the relay ends.
    #[test]
    fn a_broken_link_reroutes_and_the_target_gone_ends_the_relay() {
        let (_pk, mut t) = field(&[A], &[B, C, T]);
        relay(&mut t, &[1], 4);
        remove(&mut t, 2);
        assert_eq!(lock(&t, 1), chain(&[3, 4]), "destroyed");
        assert!(hits(&mut t, 4, 40) >= 2);

        let (_pk, mut t) = field(&[A], &[B, C, T]);
        relay(&mut t, &[1], 4);
        give(
            &mut t,
            Command::Order {
                units: vec![ObjectId(2)],
                kind: OrderKind::Thrust(B - Vec2::new(0.0, gu(10.0))),
                queue: false,
            },
        );
        t.run(20);
        let b = t.sim().object(ObjectId(2)).unwrap().pos;
        assert!(
            b.distance(T) > gu(8.0) && b.distance(A) <= gu(8.0),
            "out of link range: {b}"
        );
        assert_eq!(lock(&t, 1), chain(&[3, 4]), "out of range");
        assert!(hits(&mut t, 4, 40) >= 2);

        let (_pk, mut t) = field(&[A], &[B, C, T]);
        relay(&mut t, &[1], 4);
        remove(&mut t, 4);
        assert_eq!(lock(&t, 1), None);
        assert!(!ordered(&t, 1), "the target gone");
    }

    /// Two Batteries, one left with no path: it stops relaying, the other carries on.
    #[test]
    fn a_battery_with_no_path_left_stops_and_the_other_carries_on() {
        let (_pk, mut t) = field(&[NORTH, SOUTH], &[B, C, T]);
        relay(&mut t, &[1, 2], 5);
        assert_eq!((lock(&t, 1), lock(&t, 2)), (chain(&[3, 5]), chain(&[4, 5])));
        freeze(&mut t, 3, 20);
        t.step();
        assert_eq!(lock(&t, 1), None);
        assert!(!ordered(&t, 1), "its order ends");
        assert_eq!(lock(&t, 2), chain(&[4, 5]));
        assert_eq!(lock(&t, 5), armed_by(&[2]));
        assert!(hits(&mut t, 5, 40) >= 2);
    }

    /// A lock that holds is kept: a nearer Prism leading to the target, put down after the lock, changes nothing; only
    /// a break re-locks, onto it.
    #[test]
    fn a_lock_that_holds_is_kept() {
        let (_pk, mut t) = field(&[A], &[C, T]);
        relay(&mut t, &[1], 3);
        assert_eq!(lock(&t, 1), chain(&[2, 3]));
        let tick = t.sim().tick() + 1;
        t.spawn_unit_at(tick, ObjectKind::Prism, P1, Vec2::new(900.0, Y - 100.0));
        t.run(10);
        assert_eq!(t.sim().object(ObjectId(5)).map(|o| o.kind), Some(ObjectKind::Prism));
        assert_eq!(lock(&t, 1), chain(&[2, 3]), "kept");
        remove(&mut t, 2);
        assert_eq!(lock(&t, 1), chain(&[5, 3]), "re-locked onto the nearest");
    }
}
