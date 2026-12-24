//! One Recruit's trips against the design's formula (`factions/cults/units/recruit.md > Gathering > Expected
//! throughput`). Nothing is tuned to it: the trips are pinned as measured.

use super::*;

/// The design's trip at a gap of `tiles` between the patch and the Storage (`factions/cults/units/recruit.md >
/// Gathering > Expected throughput`): 1.625 s at a gap of 1 tile, 52 ticks, and each further tile adds 64 su of walk
/// each way at 144 su/s, 4.5 su a tick.
fn formula(tiles: u32) -> f32 {
    52.0 + 2.0 * 64.0 * (tiles - 1) as f32 / 4.5
}

/// One Recruit's trip as measured, ticks at 32 a second, at gaps of 1, 2 and 3 tiles: 32 of mining, 4 of unloading
/// and two legs. A Recruit walks in strides from a standing start, and each leg starts by turning about in place
/// (`systems/units.md > StrideMovement > Rules`, Turning): a leg of 7 ticks at a gap of 1, then 64 su more a leg at
/// 4.5 su a tick, 14 ticks and a stride's rounding: 50, 80 and 110 ticks. 1.28, 0.80 and 0.58 Space Crystals per
/// second.
const TRIP: [Tick; 3] = [50, 80, 110];

/// The single-Recruit rates against the design's 1.23, 0.80 and 0.59 Space Crystals per second at gaps of 1, 2 and 3
/// tiles. Measured: 4.0% over, 0.5% over and 1.0% under. All within the tolerance of `factions/cults/economy.md >
/// Economy check`; the checks' band stays at 16%.
#[test]
fn one_recruits_rate_follows_the_formula_at_gaps_of_one_to_three_tiles() {
    let table = [1.23, 0.8, 0.59];
    for (i, &trip) in TRIP.iter().enumerate() {
        let tiles = i as u32 + 1;
        let (mut t, _) = face_at_work(1, tiles as i32, 1, 0);
        t.run_until(3200);
        let delivered = deliveries(&t);
        assert!(
            delivered.iter().all(|d| (d.1, d.2, d.3) == (3, 1, LOAD)),
            "{tiles} tiles"
        );
        let gaps: Vec<Tick> = delivered.windows(2).map(|d| d[1].0 - d[0].0).collect();
        assert!(gaps.len() >= 10, "{tiles} tiles: {gaps:?}");
        // The first four trips come from its start (where and which way it stood); then every trip is the same.
        assert!(
            gaps[4..].iter().all(|&gap| gap == trip),
            "{tiles} tiles: {gaps:?}, not {trip}"
        );
        let per_second = |frames: f32| LOAD as f32 * TICKS_PER_SECOND as f32 / frames;
        let (rate, expected) = (per_second(trip as f32), per_second(formula(tiles)));
        assert!(
            (expected - table[i]).abs() < 0.005,
            "{tiles} tiles: the formula gives {expected}"
        );
        let off = (rate - expected) / expected;
        assert!(
            off.abs() <= 0.16,
            "{tiles} tiles: {rate} against the formula's {expected} Space Crystals per second"
        );
        assert_eq!(bank(&t), LOAD * delivered.len() as u32, "the Cults start with 0");
        assert_eq!(remaining(&t, 2) + load(&t, 3) + bank(&t), 1_000_000, "nothing lost");
        assert_eq!(
            order(&t, 3),
            Some(OrderKind::Gather(id(2))),
            "a Gather never ends on its own"
        );
    }
}

/// One trip, phase by phase, at a gap of 1 tile: MiningDuration 32 ticks within MiningReach of the patch, then the
/// load of 2 as the mining ends; DropOffDuration 4 frames within DropOffReach of the Storage's edge, then the bank
/// (`economy::gathering`, by the recipe timing).
#[test]
fn a_recruit_mines_for_16_frames_and_unloads_for_4() {
    let (mut t, _) = face_at_work(1, 1, 1, 0);
    let gap_to = |t: &TestSim, n: u32| Shape::of(object(t, 3)).gap(&Shape::of(object(t, n)));
    // Its first load comes from the patch's far side, where it came from; from then on it works between the two.
    run_to(&mut t, 600, "the first load is in", |t| deliveries(t).len() == 1);
    let began = run_to(&mut t, 400, "it mines", |t| is_mining(t, 3));
    assert!(gap_to(&t, 2) <= REACH, "within MiningReach");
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
    assert_eq!((load(&t, 3), remaining(&t, 2)), (LOAD, 1_000_000 - 2 * LOAD));
    let unloading = run_to(&mut t, 200, "it unloads", |t| is_unloading(t, 3));
    assert!(gap_to(&t, 1) <= REACH, "within DropOffReach of the Storage's edge");
    assert_eq!(
        unloading - (began + MINING - 1),
        8,
        "the leg: 21 su (64 - 27 - 8 - 8) in three steps of 7.2 su after its turn about, the first tick's step beside it"
    );
    assert_eq!((bank(&t), load(&t, 3)), (LOAD, LOAD));
    t.run(DROP_OFF - 1);
    assert_eq!(deliveries(&t)[1], (unloading + DROP_OFF - 1, 3, 1, LOAD));
    assert_eq!((bank(&t), load(&t, 3)), (2 * LOAD, 0));
}

/// `factions/cults/units/recruit.md > Gathering > Expected throughput`: a lone Recruit at a gap of 1 tile completes a
/// trip in about 1.625 s. A trip is MiningDuration 1 s (32 ticks) and DropOffDuration 2 frames (4 ticks), and a walk
/// of the section's 29 su each way (a tile's 64 less the Recruit's width and both reaches), at 144 su/s, 4.5 su a
/// tick. A stride cycle is 16 ticks of 4.5 su, its first four steps 1.6 × 4.5 = 7.2 su
/// (`systems/units.md > StrideMovement`): the 29 su take 5 ticks (4 × 7.2 = 28.8, then the
/// fifth), so the legs are at least 2 × 5 ticks. Each leg begins with a turn about in place at 8π a second, π in
/// 4 ticks, so the trip is at most 2 × 4 ticks longer: between 46 and 54 ticks, 1.44 s and 1.69 s, with the design's
/// 1.625 s (52 ticks) inside.
#[test]
fn a_lone_recruit_completes_a_trip_at_a_gap_of_one_tile_in_about_a_second_and_a_half() {
    let (mining, drop_off, leg, turn) = (32, 4, 5, 4);
    let (least, most) = (mining + drop_off + 2 * leg, mining + drop_off + 2 * (leg + turn));
    let (mut t, _) = face_at_work(1, 1, 1, 0);
    t.run_until(3200);
    let delivered = deliveries(&t);
    let gaps: Vec<Tick> = delivered.windows(2).map(|d| d[1].0 - d[0].0).collect();
    assert!(gaps.len() >= 10, "{gaps:?}");
    // The first four trips come from its start; then every trip is the same.
    assert!(
        gaps[4..].iter().all(|&gap| (least..=most).contains(&gap)),
        "{gaps:?}, not within {least} to {most} ticks"
    );
}
