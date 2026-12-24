//! The jam at the hatch: four or more Agents whose patch lies **to the side of the hatch** come to it along the
//! Tunnel's wall, and in many layouts could stop delivering for good.
//!
//! **The contact step ends it** (`docs/movement.md > 6.3`): a blocked Agent leaves its lane by a whole width (90°, one
//! body width) instead of shuffling a step along the Agent in its way, and the pocket below it opens. In 27 of the 30
//! layouts the income never stops
//! ([`the_income_never_stops_and_no_agent_waits_a_minute_but_in_accepted_layouts`]). In twelve an Agent may go a
//! minute without a load ([`WAITS`]): none of those is a lock-up. An oversaturated hatch is the player's job:
//! - **facing the hatch at 1 grid unit** (5 and 6 Agents): two or three Agents mine and unload between the patch and
//!   the hatch square, and keep the hatch at 12.0 and 9.7 Space Crystals per second; the others stand loaded behind
//!   them, out of the hatch's reach, so they aren't in its line and get no turn;
//! - **six Agents** at 2 to 5 grid units to the side and facing it, and five at 2 to 4 to the side: they take turns
//!   at a saturated hatch (12.4 to 12.5 per second). Walking in strides (`systems/units.md > StrideMovement`), and
//!   closing to contact before stepping aside (`systems/units.md > Ground Collision`), six to the side wait 44 to 77
//!   seconds for a turn (77 at 4 grid units, 73 at 2), facing it 44 to 60, and five to the side 36 to 48.
//!
//! An Agent waits at the hatch only once it is within reach of it (`factions/syndicate/units/agent.md > Gathering >
//! Gathering rules`, built in `orders::gather::legs::return_leg`); until then it keeps actively moving toward it.
//! That rule alone doesn't end the jam. What goes wrong without the contact step (traced in [`north_west`]'s layout
//! at 3 grid units with five Agents, and in the soak with six Agents on crystals):
//! 1. Every Agent's leg back heads for the point nearest to itself against the wall within DropOffReach of the hatch
//!    square. Coming along the wall, that is the same point for all of them: the near end of the stretch within reach.
//!    (Facing the hatch, as in the economy oracle's layout, the points spread over the square's front.)
//! 2. The Agent that has just unloaded stands at the wall, at that near end or in front of the square, and wants back
//!    to the patch: through the loaded Agents coming for its place. One stops north of it against the wall, one or
//!    two west of it. It is in a pocket. Its steering never steps back along a face (`docs/movement.md > 6.3`), so it
//!    doesn't leave by the open south, and its attempts at another route bring back the path it has
//!    (`docs/movement.md > 6.5`: the Agents in its way stand in its own tile or the next). Its leg to the patch ends
//!    as arrived or failed, it waits at its patch where it stands, and tries again every
//!    `tuning::gathering::Gathering::recheck_ticks`, for ever.
//! 3. The loaded Agents are out of reach (in the soak the nearest one by 1 space unit, held by the corner of the
//!    next), and they **press on** and set off again every 32 ticks. Pressing isn't making way: each heads for a
//!    point the pocketed Agent's Silhouette covers, or for a place beside it that another loaded Agent is in the way
//!    of, and none of them heads away from it.
//! 4. Nobody yields: all of them have an order (`systems/units.md > UnitCollision > Ground Collision > Who yields`).
//!    The hatch is free and nobody is within reach of it.
//! 5. **In the worst cases the pressing Agents don't even look for another route.** The pocketed Agent's legs to the
//!    patch begin again every second and shuffle a few space units each, which is progress, and those blocked by it
//!    take over its progress clock (`docs/movement.md > 6.5`). In the soak the five loaded Agents were each on one
//!    leg from about tick 4,800 to the end, without a step. Where the clocks do stand still, a leg fails after 104
//!    ticks and the next begins at once from where the Agent is by then; those legs creep along the pocketed Agent's
//!    face, and that is what opens some jams after a while.
//!
//! **At 1 grid unit** the patch's faces and the stretch within reach of the hatch are the same few places: the loaded
//! Agents stand where they mined, each head-on with an unloaded one that wants that place, and no load is ever
//! delivered. **Facing the hatch at 1 grid unit**, four Agents lock up the same way but for one, which mines and
//! unloads alone and keeps half the income going: the income never stops, and the others never deliver.
//!
//! **The design settles it** (`factions/syndicate/units/agent.md > Gathering rules`, Hatch jams, and
//! `factions/syndicate/units/agent.md > Gathering rules > Close patches and traffic`): the sidestep
//! (`systems/units.md > Ground Collision`) is the best effort to get unstuck, and a lock-up it can't clear is
//! accepted and left to the player, who orders an Agent away or moves the Tunnel. No gathering Agent is pushed aside
//! like an idle unit, Agents never pass through each
//! other, and gathering has no other unsticking rule. Four layouts are such lock-ups ([`LOCKS`]): with the patch 1 grid
//! unit to the side four, five and six Agents stop delivering for good, and facing it at 1 grid unit four keep one
//! working. The `ordering_*_away_frees_*` tests are the player's way out of the first three: one Agent ordered away
//! frees four, two free five, and three six.

use super::*;

const TEN_MINUTES: Tick = 10 * 60 * TICKS_PER_SECOND;
/// How long after the order away the last of the other three Agents of five delivers, at most, ticks. A measure: 605
/// ticks (19 seconds), pinned with a margin of about 50%, 900 ticks (28 seconds).
const FREED_WITHIN: Tick = 900;
/// The same for the layout of four Agents to the side. A measure: 418 ticks (13 seconds), pinned with a margin of about
/// 50%, 630 ticks (19.7 seconds).
const FREED_WITHIN_4: Tick = 630;
/// The same for the layout of six Agents to the side, three ordered away. A measure: 454 ticks (14 seconds), pinned
/// with a margin of about 50%, 680 ticks (21 seconds).
const FREED_WITHIN_6: Tick = 680;
/// No load delivered for this long, with crystals left, is a lock-up. 30 seconds.
const LOCKED_FOR: Tick = 30 * TICKS_PER_SECOND;
/// The income never stops for this long while crystals remain, and no Agent goes this long without delivering. 60
/// seconds.
const LONGEST_GAP: Tick = 60 * TICKS_PER_SECOND;

/// A layout of the measurements: whether the patch lies to the side of the hatch ([`north_west`]) or faces it
/// ([`field`]), its distance from the hatch in grid units, and the Agents.
type Layout = (bool, i32, u32);

/// The layouts that lock up after the sidestep has had its chance (`factions/syndicate/units/agent.md > Gathering
/// rules`, Hatch jams): the design accepts it and leaves it to the player, who orders an Agent away or moves the
/// Tunnel. No check applies to them; their measurements are printed. Every other layout goes 19 seconds without a load
/// at most.
const LOCKS: [Layout; 4] = [
    // To the side at 1 grid unit, five: the pocket of the module docs; no load from 2:52 on.
    (true, 1, 5),
    // To the side at 1 grid unit, four: the same, from 1:54 on.
    (true, 1, 4),
    // Facing at 1 grid unit, four: one Agent works alone; two loaded ones each press for a spot the other stands on,
    // for good, and the fourth stands behind them (6.02 Space Crystals per second).
    (false, 1, 4),
    // To the side at 1 grid unit, six: three unloaded Agents stand by the hatch, wanting back to the patch, and the
    // three loaded ones, between them and the patch, press for the spots they stand on; no load from 1:26 on.
    (true, 1, 6),
];

/// The least an oversaturated hatch takes in, Space Crystals per second ([`WAITS`]): 75% of its full rate of 12.5. A
/// measure: the lowest of the layouts is 9.72 (facing the hatch at 1 grid unit, six Agents), a margin of about 4%.
const OVERSATURATED: f32 = 9.375;

/// The layouts in which some Agent still goes a minute or more without a load (module docs): an oversaturated hatch,
/// where the Tunnel's income never stops and extra Agents wait without a turn. Sorting it out is the player's job
/// (`factions/syndicate/units/agent.md > Gathering`), as with Recruits. A measure: in four an Agent waits over a
/// minute (the whole run facing the hatch at 1 grid unit, 73 and 77 seconds to the side), in the other eight 36 to 60
/// seconds, kept as a margin.
const WAITS: [Layout; 12] = [
    (false, 1, 5),
    (false, 1, 6),
    (true, 3, 6),
    (false, 4, 6),
    (false, 2, 6),
    (false, 5, 6),
    (true, 2, 6),
    (true, 4, 6),
    (true, 5, 6),
    (true, 3, 5),
    (true, 4, 5),
    (true, 2, 5),
];

/// Tunnel 1 turned Side A south at tiles (6, 6) to (9, 9), its crystal hatch (6, 7) facing west, as player 1's in
/// `dev_skirmish`; patch 2 north-west of the hatch, `distance` grid units north of the hatch's row and one less west
/// of its wall (`dev_skirmish`'s patch on (3, 3), where the soak jams, is `distance` 3); the Agents, ids from 3, in a
/// row south of the Tunnel.
fn north_west(agents: u32, distance: i32) -> TestSim {
    let mut builder = flat(30, 20)
        .spawn(TUNNEL, Some(P1), tile(6, 6))
        .spawn_with(patch_of(1_000_000), tile(6 - distance, 6 - distance));
    for i in 0..agents as i32 {
        builder = builder.spawn(AGENT, Some(P1), centre(2 + i, 12));
    }
    TestSim::new(turned(builder.build(), 0, Rotation::R180, false))
}

/// What ten minutes of gathering came to.
struct Measured {
    /// The longest stretch without a delivery, ticks: from the start to the first, between two, and from the last to
    /// the end.
    longest: Tick,
    /// The longest any one Agent went without delivering, ticks, likewise.
    worst_agent: Tick,
    /// The income after the first minute, Space Crystals per second.
    income: f32,
}

/// Ten minutes of `count` Agents on patch 2 of `t`.
fn ten_minutes(mut t: TestSim, count: u32) -> Measured {
    gather(&mut t, 1, &agents(count), 2);
    t.run(TEN_MINUTES);
    let delivered = deliveries(&t);
    let gap = |of: Option<u32>| {
        let mine = delivered.iter().filter(|d| of.is_none_or(|n| d.1 == n));
        let ticks: Vec<Tick> = [0].into_iter().chain(mine.map(|d| d.0)).chain([TEN_MINUTES]).collect();
        ticks
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .max()
            .unwrap_or(TEN_MINUTES)
    };
    Measured {
        longest: gap(None),
        worst_agent: agents(count)
            .into_iter()
            .map(|n| gap(Some(n)))
            .max()
            .unwrap_or(TEN_MINUTES),
        income: income(&t, 60 * TICKS_PER_SECOND, TEN_MINUTES),
    }
}

/// Ten minutes of the layout `(sideways, distance, count)`.
fn measure((sideways, distance, count): Layout) -> Measured {
    let t = if sideways {
        north_west(count, distance)
    } else {
        field(count, distance).start()
    };
    ten_minutes(t, count)
}

/// Every layout of the measurements: 4, 5 and 6 Agents at one hatch, the patch 1 to 5 grid units from it, facing it
/// and to its side.
fn layouts() -> Vec<Layout> {
    let mut layouts = Vec::new();
    for distance in 1..=5 {
        for count in 4..=6 {
            layouts.extend([(false, distance, count), (true, distance, count)]);
        }
    }
    layouts
}

/// The focused repro: four Agents, the patch 2 grid units north-west of the hatch. They work: 12.41 Space Crystals
/// per second, no stretch without a delivery beyond the walk to the first load, and no Agent more than 25 seconds
/// without one.
#[test]
fn four_agents_coming_along_the_wall_keep_delivering() {
    let measured = measure((true, 2, 4));
    assert!(
        measured.longest <= LONGEST_GAP && measured.worst_agent <= LONGEST_GAP,
        "no delivery for {} ticks, an Agent's {}; {:.2} Space Crystals per second",
        measured.longest,
        measured.worst_agent,
        measured.income
    );
}

/// Every layout of the measurements, as the design settles them (`factions/syndicate/units/agent.md > Gathering
/// rules`, Hatch jams, and Close patches and traffic): the sidestep is the best effort, and a lock-up it can't
/// clear is accepted ([`LOCKS`]).
/// - **the income never stops for 60 seconds**, in all but [`LOCKS`] (the longest stretch is 19 seconds: facing the
///   hatch at 1 grid unit with six Agents);
/// - **no Agent goes 60 seconds without delivering**, in every layout but [`WAITS`] and [`LOCKS`];
/// - **in the layouts of [`WAITS`]**: the income stays near the hatch's full rate of 12.5 Space Crystals per second,
///   [`OVERSATURATED`] at least (9.72 to 12.5 measured), and no limit is set on an extra Agent's wait.
///
/// It prints the measurements of `docs/playtest/m4.md > Known issues`.
#[test]
fn the_income_never_stops_and_no_agent_waits_a_minute_but_in_accepted_layouts() {
    let (mut stops, mut waits, mut low) = (Vec::new(), Vec::new(), Vec::new());
    for layout in layouts() {
        let measured = measure(layout);
        let (sideways, distance, count) = layout;
        let name = if sideways { "north-west" } else { "facing" };
        println!(
            "{name:>10}, {distance} GU, {count} Agents: {:5.2} per second, longest gap {:4} ticks, an Agent's {:4}",
            measured.income, measured.longest, measured.worst_agent
        );
        if LOCKS.contains(&layout) {
            continue;
        }
        if measured.longest > LONGEST_GAP {
            stops.push((layout, measured.longest));
        }
        if WAITS.contains(&layout) {
            if measured.income < OVERSATURATED {
                low.push((layout, measured.income));
            }
        } else if measured.worst_agent > LONGEST_GAP {
            waits.push((layout, measured.worst_agent));
        }
    }
    assert_eq!(stops, [], "((sideways, grid units, Agents), the longest gap in ticks)");
    assert_eq!(low, [], "((sideways, grid units, Agents), Space Crystals per second)");
    assert_eq!(
        waits,
        [],
        "((sideways, grid units, Agents), an Agent's longest gap in ticks)"
    );
}

/// The player's way out of the lock-up of one of [`LOCKS`]
/// (`factions/syndicate/units/agent.md > Gathering rules`, Hatch jams): the layout runs until no load has been
/// delivered for 30 seconds with crystals left, then the Agents nearest the hatch are ordered away, one to each of the
/// tiles `to`, a few grid units off, clear of the patch and the hatch. Returns the tick of
/// the lock-up and the ticks after the order in which the last of the other Agents delivers again. At every tick of the
/// run no two Agents' Silhouettes overlap (`systems/units.md > Ground Collision`), and no gathering Agent is asked
/// aside by the yield for idle units (`Mover::sidestep` stays unset): an Agent ordered away is idle once it arrives,
/// and is left out of that check from the order on.
fn way_out(layout: Layout, to: &[TilePos]) -> (Tick, Tick) {
    let (sideways, distance, count) = layout;
    let all = agents(count);
    let mut t = if sideways {
        north_west(count, distance)
    } else {
        field(count, distance).start()
    };
    gather(&mut t, 1, &all, 2);
    let mut last_load = 0;
    let checked = |t: &TestSim, idle: &[u32]| {
        let now = t.sim().tick();
        for &n in all.iter().filter(|&&n| !idle.contains(&n)) {
            assert!(t.mover(n).sidestep.is_none(), "tick {now}: Agent {n} is asked aside");
        }
        for (i, &a) in all.iter().enumerate() {
            for &b in &all[i + 1..] {
                let overlap = Shape::of(object(t, a)).overlaps(&Shape::of(object(t, b)));
                assert!(!overlap, "tick {now}: Agents {a} and {b} overlap");
            }
        }
    };
    let locked = loop {
        t.step();
        checked(&t, &[]);
        let now = t.sim().tick();
        last_load = deliveries(&t).last().map_or(last_load, |d| d.0);
        if now - last_load >= LOCKED_FOR {
            break now;
        }
        assert!(now < TEN_MINUTES, "{layout:?}: the hatch never locks up");
    };
    assert!(remaining(&t, 2) > 0, "crystals left");
    let mut by_gap = all.clone();
    by_gap.sort_by(|&a, &b| gap_to_hatch(&t, a, 1).total_cmp(&gap_to_hatch(&t, b, 1)));
    let away: Vec<u32> = by_gap[..to.len()].to_vec();
    println!("{layout:?}: locked from tick {locked}, last load at {last_load}; Agents {away:?} ordered away");
    let before = deliveries(&t).len();
    let at = locked + 1;
    for (&n, tile) in away.iter().zip(to) {
        t.order_at(at, P1, &[id(n)], OrderKind::Move(Target::Point(tile.center())), false);
    }
    for _ in 0..TEN_MINUTES / 2 {
        t.step();
        checked(&t, &away);
    }
    let mut first: Vec<(u32, Tick)> = Vec::new();
    for d in &deliveries(&t)[before..] {
        if !away.contains(&d.1) && !first.iter().any(|f| f.0 == d.1) {
            first.push((d.1, d.0 - at));
        }
    }
    println!("{layout:?}: first deliveries after the order, ticks: {first:?}");
    assert_eq!(
        first.len(),
        all.len() - away.len(),
        "{layout:?}: every other Agent delivers again: {first:?}"
    );
    (locked, first.iter().map(|f| f.1).max().expect("deliveries"))
}

/// The way out of the lock-up of five Agents with the patch 1 grid unit to the side: it locks in tick 6465. Ordering
/// one Agent away leaves one of the other four without a delivery for five minutes; ordering the two nearest the hatch
/// away frees it, and the last of the other three delivers again [`FREED_WITHIN`] ticks at most after the order.
#[test]
fn ordering_two_agents_away_frees_the_hatch_locked_by_five_to_the_side() {
    let (_, slowest) = way_out(LOCKS[0], &[TilePos::new(2, 10), TilePos::new(2, 12)]);
    println!("the last of the others delivers {slowest} ticks after the order");
    assert!(
        slowest <= FREED_WITHIN,
        "the last of the others delivers {slowest} ticks after the order"
    );
}

/// The way out of the lock-up of four Agents with the patch 1 grid unit to the side: it locks in tick 4605, and the
/// last of the other three delivers again [`FREED_WITHIN_4`] ticks at most after the order.
#[test]
fn ordering_one_agent_away_frees_the_hatch_locked_by_four_to_the_side() {
    let (_, slowest) = way_out(LOCKS[1], &[TilePos::new(2, 10)]);
    assert!(
        slowest <= FREED_WITHIN_4,
        "the last of the others delivers {slowest} ticks after the order"
    );
}

/// The way out of the lock-up of six Agents with the patch 1 grid unit to the side: it locks in tick 3720. Ordering one
/// Agent away frees none of the other five, and two free one of the other four (`factions/syndicate/units/agent.md >
/// Gathering rules`, Hatch jams: freeing a lock may take more than one Agent); ordering the three nearest the hatch
/// away frees it, and the last of the other three delivers again [`FREED_WITHIN_6`] ticks at most after the order.
#[test]
fn ordering_three_agents_away_frees_the_hatch_locked_by_six_to_the_side() {
    let away = [TilePos::new(2, 10), TilePos::new(2, 12), TilePos::new(2, 14)];
    let (_, slowest) = way_out(LOCKS[3], &away);
    println!("the last of the others delivers {slowest} ticks after the order");
    assert!(
        slowest <= FREED_WITHIN_6,
        "the last of the others delivers {slowest} ticks after the order"
    );
}
