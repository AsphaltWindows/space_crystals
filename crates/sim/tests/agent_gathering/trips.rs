//! Trip times and incomes, measured. The design's table (`factions/syndicate/units/agent.md > Gathering > Space
//! Crystals`) is a playtest reference whose check the design closed (`> Economy check`): nothing here is compared with
//! it. The trips are pinned to a tick and the incomes with a margin; the Tunnel's intake ceiling must hold exactly.

use super::*;

/// One Agent's trip as measured, ticks at 32 a second, at 0 to 6 grid units (a trip that comes to a stride more or
/// less lands a tick either side: the check allows one): 128 of mining, 128 of unloading and the two legs. At 0 the
/// patch covers the hatch's one face outside the Tunnel, and the round Agent stands in the corner between the patch and
/// the Tunnel's wall, against the patch and within DropOffReach of the hatch's corner, its radius times √2 − 1 off it
/// (`factions/syndicate/units/agent.md > Gathering > Space Crystals`): it mines and unloads there and never walks. The
/// legs are shorter than the table's (which walks the whole distance both ways at 1.5 grid units per second): the
/// Agent walks at its MaxSpeed of 192 su/s, 6 su a tick (`factions/syndicate/units/agent.md > UnitBaseAttributes`),
/// and its own width and the two reaches come off. A leg is walked in strides (`systems/units.md > StrideMovement`)
/// with no loop at its start, the Agent turning only between strides, and ends on the first stride that brings it
/// within reach.
const TRIP: [Tick; 7] = [256, 264, 284, 304, 328, 348, 368];

/// One Agent at 0 to 6 grid units from Side B: trip times, a measure ([`TRIP`]). The loads are 50, and the bank gets
/// them.
#[test]
fn one_agent_trips_follow_the_table_at_every_distance() {
    let mut off = Vec::new();
    for (distance, &trip) in (0..).zip(&TRIP) {
        let mut t = field(1, distance).start();
        let start = bank(&t);
        gather(&mut t, 1, &[3], 2);
        t.run_until(16 * 256);
        let delivered = deliveries(&t);
        assert!(delivered.len() >= 7, "{distance} GU: {delivered:?}");
        assert!(
            delivered.iter().all(|d| (d.1, d.2, d.3) == (3, 1, LOAD)),
            "{distance} GU"
        );
        let gaps: Vec<Tick> = delivered.windows(2).map(|d| d[1].0 - d[0].0).collect();
        // The first trip or three settle (the Agent comes from its start, and finds its spots); then every trip is
        // the same.
        if !gaps[3..].iter().all(|&gap| gap.abs_diff(trip) <= 1) {
            off.push((distance, trip, gaps));
        }
        assert_eq!(bank(&t), start + LOAD * delivered.len() as u32);
        assert_eq!(
            remaining(&t, 2) + load(&t, 3) + bank(&t) - start,
            1_000_000,
            "nothing lost"
        );
        assert_eq!(
            order(&t, 3),
            Some(OrderKind::Gather(id(2))),
            "a Gather never ends on its own"
        );
    }
    assert!(
        off.is_empty(),
        "not the pinned trip to a tick (grid units, pinned, gaps): {off:?}"
    );
}

/// A patch flush against the crystal hatch (0 grid units): it covers the hatch square's one face outside the Tunnel,
/// and the corners between the patch and the Tunnel's wall, north and south of it, are the two places from which an
/// Agent reaches the hatch, its radius times √2 − 1 off the hatch's corner, beyond 8 su and within DropOffReach
/// (`factions/syndicate/units/agent.md > Gathering > Space Crystals`). Three Agents sent from the south-east: the
/// first takes the south corner and the third the north one, where each mines the patch and unloads without a step,
/// and they take turns at the hatch, one load each in turn: the Tunnel's full 12.5 Space Crystals per second, two
/// Agents' worth (`factions/syndicate/units/agent.md > Gathering > Space Crystals`, the table's row 0). The second
/// stands loaded behind the first, its corner taken, and never delivers: the close patch is oversaturated, a lock-up
/// the design accepts (`factions/syndicate/units/agent.md > Close patches and traffic`). Measured: 74 loads each in
/// ten minutes, a turn every 128 ticks.
#[test]
fn agents_at_a_patch_flush_against_the_hatch_take_turns_from_its_corners() {
    const TICKS: Tick = 10 * 60 * TICKS_PER_SECOND;
    let mut t = field(3, 0).start();
    let all = agents(3);
    gather(&mut t, 1, &all, 2);
    let mut spots: Vec<(u32, Vec2)> = Vec::new();
    let mut was = [false; 3];
    while t.sim().tick() < TICKS {
        watch(&mut t, 1, &all, &[1]);
        for (i, &n) in all.iter().enumerate() {
            let unloading = is_unloading(&t, n);
            if unloading && !was[i] {
                let gap = gap_to_hatch(&t, n, 1);
                assert!(
                    gap > 8.0 && gap <= DROP_OFF_REACH,
                    "tick {}: Agent {n} unloads {gap} su from the hatch",
                    t.sim().tick()
                );
                spots.push((n, object(&t, n).pos));
            }
            was[i] = unloading;
        }
    }
    assert_ceiling(&t, 1);
    let delivered = deliveries(&t);
    let each: Vec<usize> = all
        .iter()
        .map(|&n| delivered.iter().filter(|d| d.1 == n).count())
        .collect();
    assert_eq!(each, [74, 0, 74], "loads by Agent");
    let turns: Vec<u32> = delivered.iter().map(|d| d.1).collect();
    assert!(
        turns.windows(2).all(|pair| pair[0] != pair[1]),
        "one load each in turn: {turns:?}"
    );
    // Each from its own corner, the same every time: south of the hatch's row and north of it.
    for (n, south) in [(3, true), (5, false)] {
        let at: Vec<Vec2> = spots.iter().filter(|s| s.0 == n).map(|s| s.1).collect();
        assert!(at.windows(2).all(|pair| pair[0] == pair[1]), "Agent {n}: {at:?}");
        assert_eq!(at[0].y > 544.0, south, "Agent {n} at {}", at[0]);
    }
    assert_eq!(income(&t, TICKS / 2, TICKS), 12.5);
}

/// Two Agents sent from the same side to a patch flush against the hatch take the same corner: the first mines and
/// unloads there without a step, one Agent's worth of income, and the second stands loaded behind it, its corner
/// taken, and never delivers while the other corner stays empty
/// (`factions/syndicate/units/agent.md > Close patches and traffic`).
#[test]
fn two_agents_from_the_same_side_at_a_flush_patch_lock_up_behind_the_first() {
    const TICKS: Tick = 10 * 60 * TICKS_PER_SECOND;
    let mut t = field(2, 0).start();
    gather(&mut t, 1, &agents(2), 2);
    t.run_until(TICKS / 2);
    let halfway = object(&t, 4).pos;
    t.run_until(TICKS);
    let delivered = deliveries(&t);
    assert!(delivered.len() > 50, "{} deliveries", delivered.len());
    assert!(
        delivered.iter().all(|d| (d.1, d.2, d.3) == (3, 1, LOAD)),
        "only the first delivers"
    );
    assert_ceiling(&t, 1);
    // One load per 256-tick trip, 6.25 a second; the window holds 37 of them.
    assert_eq!(income(&t, TICKS / 2, TICKS), 50.0 * 37.0 / 300.0, "one Agent's worth");
    assert_eq!(
        object(&t, 3).pos,
        Vec2::new(660.5, 596.5),
        "the first at the south corner"
    );
    assert_eq!(load(&t, 4), LOAD, "the second stands loaded");
    assert_eq!(delivered.iter().filter(|d| d.1 == 4).count(), 0);
    let at = object(&t, 4).pos;
    assert!(
        at.distance(Vec2::new(716.28467, 595.4801)) < 0.01,
        "the second waits behind the first, at {at}"
    );
    assert_eq!(at, halfway, "and stands still there");
    assert_eq!(phase(&t, 4), Some(GatherPhase::ToDropOff));
}

/// The player's fix for the lock-up of the scene above: move the second Agent to the far corner, north of the hatch,
/// and order it to mine the patch. From then on both deliver, one load each in turn, each from its own corner, and the
/// income is the Tunnel's full 12.5 Space Crystals per second
/// (`factions/syndicate/units/agent.md > Close patches and traffic`; `factions/syndicate/units/agent.md > Gathering >
/// Space Crystals`, the table's row 0).
#[test]
fn moving_the_second_agent_to_the_far_corner_frees_the_lock_up() {
    const LOCKED: Tick = 3000;
    const FIRST_DELIVERY: Tick = 3242;
    const END: Tick = 10 * 60 * TICKS_PER_SECOND;
    let mut t = field(2, 0).start();
    gather(&mut t, 1, &agents(2), 2);
    t.run_until(LOCKED);
    assert!(
        deliveries(&t).iter().all(|d| d.1 == 3) && load(&t, 4) == LOAD,
        "locked up"
    );
    let far = Vec2::new(660.5, 491.5);
    let at = t.sim().tick() + 1;
    t.order_at(at, P1, &[id(4)], OrderKind::Move(Target::Point(far)), false);
    let arrived = run_to(&mut t, 600, "the second reaches the far corner", |t| {
        object(t, 4).pos.distance(far) < 1.0
    });
    let at = t.sim().tick() + 1;
    t.order_at(at, P1, &[id(4)], OrderKind::Gather(id(2)), false);
    t.run_until(END);
    assert_ceiling(&t, 1);
    let delivered = deliveries(&t);
    let first = delivered.iter().find(|d| d.1 == 4).expect("the second delivers").0;
    assert_eq!(
        first, FIRST_DELIVERY,
        "the second's first delivery (arrived at {arrived})"
    );
    let later: Vec<u32> = (delivered.iter().filter(|d| d.0 > first)).map(|d| d.1).collect();
    assert!(
        later.windows(2).all(|pair| pair[0] != pair[1]),
        "one load each in turn: {later:?}"
    );
    assert_eq!(income(&t, END / 2, END), 12.5);
}

/// One trip, phase by phase, at 2 grid units: MiningDuration 128 frames, then the load of 50 as the mining ends;
/// DropOffDuration 128 frames at the hatch, then the bank (`economy::gathering`, by the recipe timing).
#[test]
fn an_agent_mines_for_128_frames_and_unloads_for_128() {
    let mut t = field(1, 2).start();
    let start = bank(&t);
    gather(&mut t, 1, &[3], 2);
    let began = run_to(&mut t, 400, "it mines", |t| is_mining(t, 3));
    t.run_until(began + MINING - 2);
    assert_eq!(
        (load(&t, 3), phase(&t, 3)),
        (
            0,
            Some(GatherPhase::Mining {
                done: MINING - 1,
                load: None
            })
        )
    );
    t.step();
    assert_eq!((load(&t, 3), remaining(&t, 2)), (LOAD, 1_000_000 - LOAD));
    assert_eq!(
        object(&t, 3).worker.unwrap().drop_off,
        None,
        "no Tunnel before the first return starts"
    );
    let unloading = run_to(&mut t, 200, "it unloads", |t| is_unloading(t, 3));
    assert_eq!(object(&t, 3).worker.unwrap().drop_off, Some(id(1)));
    assert!(
        gap_to_hatch(&t, 3, 1) <= DROP_OFF_REACH,
        "within DropOffReach of the hatch"
    );
    t.run(DROP_OFF - 2);
    assert_eq!(
        (load(&t, 3), bank(&t)),
        (LOAD, start),
        "nothing enters the pool before the drop-off ends"
    );
    t.step();
    assert_eq!((load(&t, 3), bank(&t)), (0, start + LOAD));
    assert_eq!(deliveries(&t), [(unloading + DROP_OFF - 1, 3, 1, LOAD)]);
}

/// The income of `count` Agents at `distance` grid units over the second half of ten minutes, with the hatch's rules
/// checked in every tick ([`watch`]) and the ceiling on every pair of deliveries.
fn measured(count: u32, distance: i32) -> (f32, Vec<usize>) {
    const TICKS: Tick = 10 * 60 * TICKS_PER_SECOND;
    let mut t = field(count, distance).start();
    let agents = agents(count);
    gather(&mut t, 1, &agents, 2);
    watch(&mut t, TICKS, &agents, &[1]);
    assert_ceiling(&t, 1);
    let delivered = deliveries(&t);
    let each = (agents.iter())
        .map(|&n| delivered.iter().filter(|d| d.1 == n).count())
        .collect();
    (income(&t, TICKS / 2, TICKS), each)
}

/// Two, three and four Agents at 1 grid unit: income measured. It never passes 12.5 Space Crystals per second per
/// Tunnel, and never do two Agents drop off at one side at once.
///
/// **Measured** (Space Crystals per second, with 128 frames of mining; the table has 10.7, 12.5 and 12.5): two Agents
/// 11.83; three 11.5; four 6.0, one Agent's worth. With the patch 1 grid unit from the hatch the strip between them is
/// 64 su wide, and two Agents side by side are wider: Agents can't pass each other in it. Each works in a lane of its
/// own from the wall to the patch, and one that comes to stand behind another in its lane blocks it head-on, for good:
/// neither yields, having an order (`systems/units.md > Ground Collision > Friendly yielding`), and neither gives up.
/// From these starts, south-east of the Tunnel, three of four Agents end up so. Collision stays, so rows 0 to 2 of the
/// table are theoretical (`factions/syndicate/units/agent.md > Gathering > Space Crystals > Close patches and
/// traffic`); the ceiling and the hatch's rules hold all the same.
#[test]
fn incomes_at_one_grid_unit_never_pass_the_ceiling() {
    let (two, each) = measured(2, 1);
    assert!((two - 10.7).abs() / 10.7 <= 0.15, "{two} against the table's 10.7");
    assert!(each.iter().all(|&count| count >= 60), "{each:?}");
    for count in [3, 4] {
        let (income, each) = measured(count, 1);
        assert!((5.0..=12.5).contains(&income), "{count} Agents: {income}, {each:?}");
    }
}

/// The same from 2 to 6 grid units, where Agents walk round each other: every Agent delivers its share, and the
/// income is a measure, pinned with a margin of 0.3 Space Crystals per second and never past the Tunnel's 12.5.
/// Measured with 128 ticks of mining: two Agents 11.0 at 2 grid units and 9.67 at 3; three 12.33, 12.33, 12.5 and
/// 11.83 at 2, 3, 4 and 6; four 12.5 at each of them.
#[test]
fn incomes_from_two_grid_units_on_follow_the_table() {
    // (Agents, grid units, the measured income).
    let rows = [
        (2, 2, 11.0),
        (3, 2, 12.33),
        (4, 2, 12.5),
        (2, 3, 9.67),
        (3, 3, 12.33),
        (4, 3, 12.5),
        (3, 4, 12.5),
        (4, 4, 12.5),
        (3, 6, 11.83),
        (4, 6, 12.5),
    ];
    let mut off = Vec::new();
    for (count, distance, pinned) in rows {
        let (income, each) = measured(count, distance);
        let (least, most) = (each.iter().min().unwrap(), each.iter().max().unwrap());
        assert!(
            most - least <= 6,
            "{count} Agents at {distance} GU share alike: {each:?}"
        );
        assert!(income <= 12.5, "{count} Agents at {distance} GU: {income}");
        if (income - pinned).abs() > 0.3 {
            off.push((count, distance, pinned, income));
        }
    }
    assert!(
        off.is_empty(),
        "not the measure (Agents, grid units, pinned, measured): {off:?}"
    );
}
