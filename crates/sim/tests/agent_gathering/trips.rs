//! Trip times and incomes against the design's table (`factions/syndicate/units/agent.md > Gathering > Space
//! Crystals`), with a tolerance of 15% on every figure except the Tunnel's intake ceiling, which must hold exactly.
//! Nothing is tuned to the table: the trips are pinned as measured.

use super::*;

/// The design's table: the trip time in seconds at 0 to 6 grid units from the hatch (for 4 seconds of mining).
const TABLE_TRIP_S: [f32; 7] = [8.0, 9.3, 10.7, 12.0, 13.3, 14.7, 16.0];
/// One Agent's trip as measured, ticks at 32 a second, at 0 to 6 grid units (a trip that comes to a stride more or
/// less lands a tick either side: the check allows one): 128 of mining, 128 of unloading and
/// the two legs. At 0 the Agent stands within both reaches at once and never walks. The legs are shorter than the
/// table's (which walks the whole distance both ways at 1.5 grid units per second): the Agent's own 36 su and the two
/// reaches come off. An Agent walks in strides (`systems/units.md > StrideMovement`) of 9.61, 9.59, 2.41 and 2.39 su
/// from a standing start, 48 su a cycle of 8 ticks, and each leg starts with a turn about walked as a small loop, its
/// first stride sideways: a leg ends on the first stride that brings it within reach, so the trips are a few ticks off
/// an even 3 su a tick (268, 312, 360, 404, 448 and 488 at 1 to 6 grid units, at twice the old frame rate).
const TRIP: [Tick; 7] = [256, 268, 312, 358, 404, 440, 486];

/// One Agent at 0 to 6 grid units from Side B: trip times measured against the table. Each is within the check's 15%
/// of the table's; the loads are 50, and the bank gets them.
#[test]
fn one_agent_trips_follow_the_table_at_every_distance() {
    for (distance, (&trip, &table)) in TRIP.iter().zip(&TABLE_TRIP_S).enumerate() {
        let mut t = field(1, distance as i32).start();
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
        assert!(
            gaps[3..].iter().all(|&gap| gap.abs_diff(trip) <= 1),
            "{distance} GU: {gaps:?}, not {trip} to a tick"
        );
        let seconds = trip as f32 / TICKS_PER_SECOND as f32;
        let off = (seconds - table) / table;
        assert!(
            off.abs() <= 0.15,
            "{distance} GU: {seconds} s against the table's {table} s"
        );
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
    assert!(gap_to_hatch(&t, 3, 1) <= REACH, "within DropOffReach of the hatch");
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
/// 12.0; three and four 6.0, one Agent's worth (10.67 and 5.33 with 160 frames). With the patch 1 grid unit from the
/// hatch the strip between them is 64 su wide, and an Agent is 36: Agents can't pass each other in it. Each works in
/// a lane of its own from the wall to the patch, and one that comes to stand behind another in its lane blocks it
/// head-on, for good: neither yields, having an order (`systems/units.md > Ground Collision > Friendly yielding`),
/// and neither gives up. From these starts, south-east of the Tunnel, two of three Agents end up so. Collision stays,
/// so rows 0 to 2 of the table are theoretical (`factions/syndicate/units/agent.md > Gathering > Space Crystals >
/// Close patches and traffic`); the ceiling and the hatch's rules hold all the same.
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
/// income is within the check's 15% of the table's. Measured with 128 frames of mining: at 2 grid units 10.17, 11.0 and
/// 11.33 for two, three and four Agents; at 3 grid units 9.0, 10.67 (14.7% short of the table's 12.5: they get in each
/// other's way at the hatch) and 11.83; at 4 grid units 11.17 and 12.17 for three and four; at 6 grid units 9.67 and
/// 12.5. With 160 frames three and four Agents at 2 grid units brought 9.8 and 10.0, more than 15% short.
#[test]
fn incomes_from_two_grid_units_on_follow_the_table() {
    // (Agents, grid units, the table's income, whether it is within 15%).
    let rows = [
        (2, 2, 9.4, true),
        (3, 2, 12.5, true),
        (4, 2, 12.5, true),
        (2, 3, 8.3, true),
        (3, 3, 12.5, true),
        (4, 3, 12.5, true),
        (3, 4, 11.3, true),
        (4, 4, 12.5, true),
        (3, 6, 9.4, true),
        (4, 6, 12.5, true),
    ];
    for (count, distance, table, within) in rows {
        let (income, each) = measured(count, distance);
        let (least, most) = (each.iter().min().unwrap(), each.iter().max().unwrap());
        assert!(
            most - least <= 6,
            "{count} Agents at {distance} GU share alike: {each:?}"
        );
        let off = (income - table) / table;
        assert!(income <= 12.5, "{count} Agents at {distance} GU: {income}");
        assert_eq!(
            off.abs() <= 0.15,
            within,
            "{count} Agents at {distance} GU: {income} against {table}"
        );
    }
}
