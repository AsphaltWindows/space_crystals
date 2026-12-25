//! A surfacing Subterranean Transport's reserved spot (`systems/units.md > UnitCollision > Underground Collision`;
//! `sc_sim::underground::reserves`): nothing is built over it until it is up, by an Agent's Build, placed or
//! lingering, or by a Prospector's deploy into its Outpost; refused as over a ground unit (`core/entities.md >
//! Placement Validation`).

use sc_sim::{Target, TileProblem, underground};

use super::*;

const TRANSPORT: ObjectKind = ObjectKind::SubterraneanTransport;
const BURROWED: ObjectKind = ObjectKind::SubterraneanTransportBurrowed;
/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: Surface's frames.
const FRAMES: Tick = 96;

fn reserves(t: &TestSim, n: u32) -> bool {
    underground::reserves(object(t, id(n)))
}

fn on_unit(problems: &PlacementCheck) -> bool {
    problems.tiles.iter().any(|&(_, problem)| problem == TileProblem::Unit)
}

/// Player 1's Tunnel (1), its Agent 2 and its burrowed Transport 3 under the middle of [`SITE`], and `more`; 10
/// Supplies.
fn surfacing_base(more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario =
        (base().spawn(AGENT, Some(P1), point(12, 16))).spawn(BURROWED, Some(P1), SpawnAt::Point(SITE_CENTRE));
    let mut t = more(scenario).start();
    t.without_auto_targeting().debug_at(1, supplies_of(P1, 10));
    step(&mut t);
    t
}

/// Player 1's Surface to Transport `n`, in the next tick, then the ticks until its spot is reserved: the Surface's tick.
fn surface(t: &mut TestSim, n: u32) -> Tick {
    next(t, P1, order(&[n], OrderKind::VehicleDeploy { into: TRANSPORT }, false));
    let given = t.sim().tick();
    while !reserves(t, n) {
        assert!(t.sim().tick() < given + 3, "reserved from its first frame");
        step(t);
    }
    given
}

/// While the Transport surfaces, Agent 2's ghost over its spot shows the unit's problem, with Shift or without, and
/// the gate refuses the Build; burrowed before, it was allowed. A Move held meanwhile takes the Transport off the site
/// once it is up, and then the same Build is taken and its site starts.
#[test]
fn a_build_over_its_spot_is_refused_while_it_surfaces_and_taken_once_it_has_gone() {
    let mut t = surfacing_base(|b| b);
    assert!(ghost(&t, 2, SITE).is_valid(), "burrowed, it is in no one's way");
    let given = surface(&mut t, 3);
    let away = Target::Point(Vec2::new(30.0 * 64.0, 16.0 * 64.0));
    next(&mut t, P1, order(&[3], OrderKind::Move(away), false));
    let unturned = BuildingOrientation::default();
    while object(&t, id(3)).kind == BURROWED {
        assert!(reserves(&t, 3));
        for queued in [false, true] {
            let check = (t.sim().build_check(id(2), TUNNEL, SITE, unturned, queued)).expect("an Agent");
            assert!(on_unit(&check), "tick {}, Shift {queued}: {check:?}", t.sim().tick());
            let refused = gate(&t, P1, build(&[2], SITE, queued));
            assert!(
                matches!(refused, Err(Reject::Unplaceable(_))),
                "Shift {queued}: {refused:?}"
            );
        }
        step(&mut t);
    }
    assert!(t.sim().tick() <= given + FRAMES + 1, "up after its frames");
    let end = t.sim().tick() + WALK;
    while !ghost(&t, 2, SITE).is_valid() {
        assert!(t.sim().tick() < end, "it drove off the site");
        step(&mut t);
    }
    next(&mut t, P1, build(&[2], SITE, false));
    let end = t.sim().tick() + WALK;
    while sites(&t).is_empty() {
        assert!(t.sim().tick() < end, "the site started");
        step(&mut t);
    }
    assert_eq!(failures(&t), []);
}

/// Agent 4, a tile off [`SITE`], is given its Build, and then the Transport under the site its Surface: the lingering
/// ghost's site is checked as the Agent arrives, while the spot is reserved, and the Build fails with the unit's
/// problem; no site starts.
#[test]
fn a_lingering_ghost_over_its_spot_fails_as_its_agent_arrives_while_it_surfaces() {
    let mut t = surfacing_base(|b| b.spawn(AGENT, Some(P1), point(14, 10)));
    next(&mut t, P1, build(&[4], SITE, false));
    assert_eq!(ghosts(&t, P1), [(id(4), SITE)]);
    surface(&mut t, 3);
    let problems = until_failed(&mut t, 4);
    assert_eq!(object(&t, id(3)).kind, BURROWED, "while it surfaces");
    assert!(on_unit(&problems), "{problems:?}");
    assert_eq!((ghosts(&t, P1), sites(&t)), (vec![], vec![]));
}

/// Player 2's Prospector (2), beside [`SITE`], is ordered to deploy into its Outpost there over player 1's burrowed
/// Transport (1), which player 2 doesn't see, so the gate takes the order; then the Transport surfaces under it, and
/// player 2, who now sees it (`systems/units.md > UnitCollision > Underground Collision`), would be refused the same
/// order. The site is checked on the truth as the Prospector arrives, and the deploy fails with the unit's problem:
/// it stays a Prospector.
#[test]
fn a_prospectors_outpost_over_its_spot_fails_on_arrival_while_it_surfaces() {
    let scenario = (ScenarioBuilder::new(&flat(40, 20)))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(BURROWED, Some(P1), SpawnAt::Point(SITE_CENTRE))
        .spawn(ObjectKind::Prospector, Some(P2), point(16, 8));
    let mut t = scenario.start();
    t.without_auto_targeting();
    step(&mut t);
    let into = ObjectKind::Outpost;
    let deploy = order(
        &[2],
        OrderKind::VehicleDeployAt {
            into,
            origin: SITE,
            orientation: Default::default(),
        },
        false,
    );
    assert_eq!(gate(&t, P2, deploy.clone()), Ok(()), "unseen");
    next(&mut t, P2, deploy.clone());
    surface(&mut t, 1);
    assert!(gate(&t, P2, deploy).is_err(), "seen while it surfaces");
    let problems = until_failed(&mut t, 2);
    assert_eq!(object(&t, id(1)).kind, BURROWED, "while it surfaces");
    assert!(on_unit(&problems), "{problems:?}");
    assert_eq!(object(&t, id(2)).kind, ObjectKind::Prospector);
}
