//! **No way round** (`systems/controls/command_behaviors.md > AttackingObject > Blocked by its own side`;
//! `docs/movement.md > 6.5`, rule 2). The attacker with no way round (a corridor, a passage the front rank fills):
//! - **farther than 3 grid units from the target**, follows the Failure rule (`systems/controls/command_behaviors.md >
//!   MovingToLocation > Failure`): its attempts at a way round are the leg's three, and it gives up when it is still
//!   stuck `STUCK_TICKS` after the last, about 7 s after its last progress, as any stuck unit does. An Attack then
//!   completes, and the unit is idle;
//! - **within 3 grid units**, out of range (melee units behind the front rank), the approach counts as arrived, and
//!   the unit gives the target up.
//!
//! An idle unit then takes the target again by itself after 64 ticks (`systems/controls/behaviors.md >
//! BaseAutoTargeting > Unreachable auto-targets`), and fires once it is in range. An AttackMove treats the chase it
//! gave up as one it can't finish: it walks on along its leg, and takes the target again only within weapon range, or
//! once it has moved or the known obstacles have changed (`orders::reach`).

use super::*;
const GIVE_UP_TICKS: sc_sim::Tick = sc_sim::tuning::movement::BUILTIN.give_up_ticks();
const STUCK_GRACE_TICKS: sc_sim::Tick = sc_sim::tuning::movement::BUILTIN.stuck_grace_ticks;
const GIVE_UP_RETRY_TICKS: sc_sim::Tick = sc_sim::tuning::orders::BUILTIN.give_up_retry_ticks;
use sc_sim::{Faction, MoveStatus};

/// A corridor one tile wide leads east from player 1's Deployment Center (tiles (0, 1) to (3, 4)): tile row 3, y
/// from 192 to 256, x from 256 on, between water. A Guard fills it. Two Peacekeepers fit side by side, but not
/// beside one in the middle.
const CORRIDOR: &str = "
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ....~~~~~~~~~~~~~~~~~~~~
    ....~~~~~~~~~~~~~~~~~~~~
    ........................
    ....~~~~~~~~~~~~~~~~~~~~
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ........................
    ........................
";

/// The corridor of [`CORRIDOR`], two tiles wide: a row of three round Peacekeepers with one in its middle fills it.
const PASSAGE: &str = "
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ....~~~~~~~~~~~~~~~~~~~~
    ........................
    ........................
    ....~~~~~~~~~~~~~~~~~~~~
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ........................
    ........................
";

const SABRE: ObjectKind = ObjectKind::SabreLegionnaire; // melee: Range 0

/// What became of one attacker of the building (`id(1)`), from the order on ([`watch`]).
#[derive(Clone, Debug, Default)]
struct Story {
    /// Each change of (whether it has an order, whether it is engaged on the building): its tick, and the new pair.
    flips: Vec<(Tick, bool, bool)>,
    /// Each failed move: its tick, the ticks since the unit's last progress, and the attempts at another route it
    /// had left.
    failed: Vec<(Tick, Tick, u8)>,
    /// The ticks its attacks on the building took effect, and whether it had an order then.
    shots: Vec<(Tick, bool)>,
    /// The longest it went without progress while it was on its way somewhere (`MoveStatus::Moving`): to the
    /// building, or past it on an AttackMove.
    longest_stall: Tick,
    /// The ticks it let the building go on its order while it was still on its way (`MoveStatus::Moving` the tick
    /// before): an AttackMove's chase taking it past the leash (`orders::reach`), not a give-up.
    dropped_on_the_way: Vec<Tick>,
    /// Whether it was on its way in the last tick watched.
    moving: bool,
}

impl Story {
    /// The ticks it gave the building up on its order: engaged on it on its order one tick, and the next either no
    /// longer engaged (an AttackMove walks on) or no longer ordered (an Attack completes).
    fn gave_up(&self) -> Vec<Tick> {
        (self.flips.windows(2))
            .filter(|pair| pair[0].1 && pair[0].2 && !(pair[1].1 && pair[1].2))
            .map(|pair| pair[1].0)
            .collect()
    }

    /// The ticks it took the building up by itself after giving it up: with no order (idle), or on its AttackMove.
    fn took_it_again(&self) -> Vec<Tick> {
        let Some(&first) = self.gave_up().first() else {
            return Vec::new();
        };
        (self.flips.iter())
            .filter(|&&(tick, _, engaged)| tick >= first && engaged)
            .map(|&(tick, ..)| tick)
            .collect()
    }

    /// The first tick its order ended.
    fn order_ended(&self) -> Option<Tick> {
        (self.flips.iter())
            .find(|&&(_, ordered, _)| !ordered)
            .map(|&(tick, ..)| tick)
    }
}

/// Steps `t` up to tick `until`, or until the building falls, and tells in `stories` what became of the attackers
/// `FIRST`, `FIRST + 1` and so on while it stood (as it falls, their orders end). Returns the paths planned
/// meanwhile: searches and flow fields.
fn watch(t: &mut TestSim, stories: &mut [Story], until: Tick) -> u32 {
    let mut planned = 0;
    while t.sim().tick() < until && t.sim().object(id(1)).is_some() {
        t.step();
        if t.sim().object(id(1)).is_none() {
            break;
        }
        let tick = t.sim().tick();
        let nav = t.sim().nav_counters();
        planned += nav.searches + nav.fields;
        for (unit, story) in (FIRST..).zip(stories.iter_mut()) {
            let Some(o) = t.sim().object(id(unit)) else {
                continue;
            };
            let ordered = o.orders.as_ref().is_some_and(|orders| !orders.is_idle());
            let engaged = o.attack.as_ref().and_then(|attack| attack.target) == Some(id(1));
            if story.flips.last().is_none_or(|&(_, o, e)| (o, e) != (ordered, engaged)) {
                let dropped = story.flips.last().is_some_and(|&(_, o, e)| o && e) && !(ordered && engaged);
                if dropped && story.moving {
                    story.dropped_on_the_way.push(tick);
                }
                story.flips.push((tick, ordered, engaged));
            }
            let mover = t.mover(unit);
            story.moving = mover.status == MoveStatus::Moving;
            if story.moving {
                story.longest_stall = story.longest_stall.max(tick - mover.last_progress);
            }
            for event in t.sim().events() {
                match *event {
                    SimEvent::MoveFailed { unit: failed } if failed == id(unit) => {
                        let mover = t.mover(unit);
                        story
                            .failed
                            .push((tick, tick - mover.last_progress, mover.repaths_left));
                    }
                    SimEvent::Attacked { attacker, target, .. } if attacker == id(unit) && target == id(1) => {
                        story.shots.push((tick, ordered));
                    }
                    _ => {}
                }
            }
        }
    }
    planned
}

/// `story`'s unit followed the Failure rule (`systems/controls/command_behaviors.md > MovingToLocation > Failure`), and
/// waited nowhere: it was never on its way for longer than `GIVE_UP_TICKS` without progress (with
/// `STUCK_GRACE_TICKS` more for each attempt and the giving up that finds it not touching its blocker,
/// `docs/movement.md > 6.5`), and each of its failed moves came after the leg's three attempts at another route
/// (here, at a way round), when it was still stuck `STUCK_TICKS` after the last of them.
fn assert_failure_rule(unit: u32, story: &Story) {
    // The grace four times over: each of the three attempts at another route and the giving up waits up to
    // `STUCK_GRACE_TICKS` for a unit that touches nobody in the tick it is due, and each attempt is timed from the one
    // before. A unit shuffling a step along its blocker touched it in every tick; one that takes a contact step across
    // the corridor, a whole width, has nobody ahead of it for some ticks of the step (`docs/movement.md > 6.3`).
    // It still gives up by the Failure rule.
    assert!(
        story.longest_stall < GIVE_UP_TICKS + 4 * STUCK_GRACE_TICKS,
        "#{unit} went {} ticks without progress: {story:?}",
        story.longest_stall
    );
    for &(tick, waited, attempts_left) in &story.failed {
        assert!(
            attempts_left == 0 && waited < GIVE_UP_TICKS + 4 * STUCK_GRACE_TICKS,
            "#{unit}'s move failed in tick {tick}, {waited} ticks after its last progress, with {attempts_left} \
             attempts left: {story:?}"
        );
    }
}

/// `map` with player 1's Deployment Center at the end of its corridor, and `n` units of `kind` of player 2 in it,
/// one behind the other along the row `y` from x `x`, `spacing` su apart, facing west down the corridor
/// ([`TestSim::face`]: a walker facing away would walk its U-turn as a small loop, off the corridor's middle, and
/// leave room beside the first to pass it), who are ordered to `order` in tick 2. Returns the game in tick 2.
fn in_corridor(map: &str, kind: ObjectKind, n: u32, (x, y): (f32, f32), spacing: f32, order: OrderKind) -> TestSim {
    let mut builder = ScenarioBuilder::new(map)
        .spawn(DC, Some(P1), SpawnAt::Tile(TilePos::new(0, 1)))
        // Out of the units' sight of 7: it only keeps its owner in the game.
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    for i in 0..n {
        builder = builder.spawn(kind, Some(P2), SpawnAt::Point(Vec2::new(x + spacing * i as f32, y)));
    }
    let mut t = builder.start();
    let units: Vec<ObjectId> = (FIRST..FIRST + n).map(id).collect();
    for unit in FIRST..FIRST + n {
        t.face(unit, std::f32::consts::PI);
    }
    t.order_at(2, P2, &units, order, false);
    t.run_until(2);
    t
}

/// Four Peacekeepers in a 1-tile corridor attack a building: the front ones fire. The ones behind with no way round
/// stop after about 7 s, idle, and fire by themselves if the target is in range. Here under an explicit Attack (an
/// AttackMove: the next test).
///
/// The first stops in range and fires; the three behind it can't get past it (`CORRIDOR`). Each of them gives up by the
/// Failure rule, its Attack completing in the next tick, and is idle from then on, rather than keeping its order and
/// waiting behind the first for as long as the building stood. Idle, it leaves the target it gave up alone for
/// `GIVE_UP_RETRY_TICKS` and then goes for it again by itself, and gives it up again the same way. The first unit
/// leaves (it is removed in tick 601): the three behind, chasing it again by then, walk up and fire with no order. The
/// second and the third stop as they come into range (Range 4 from their centres, along the line to the building's
/// centre), at x 510 and 508, and fire from there; the last, which needs x 511 or less along the corridor's north side
/// and 510 along its south side, finds no room behind them: a unit attacking from where it stands doesn't make way
/// (`systems/units.md > Ground Collision`, Who yields). Its chase holds (its reach for acquiring the building, its
/// SightRange from its centre, `systems/combat.md > Range Measurement`, covers where its contact steps take it), and it
/// gets in once the two ahead of it, asked aside while Reloading, free of their attack sequences
/// (`movement::yielding`), have stepped on to x 429 and 473: along the south side, 20 su across from where it was. It
/// fires in tick 1001, as measured.
#[test]
fn four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up() {
    // On the inset at 0 (`reach_inset/main.rs`): the Failure rule behind its own side does not depend on the reach.
    let _one = one_at_a_time();
    let mut t = in_corridor(CORRIDOR, GUARD, 4, (540.0, 224.0), 45.0, OrderKind::Attack(id(1)));
    let mut stories = vec![Story::default(); 4];
    watch(&mut t, &mut stories, 600);
    let front = &stories[0];
    assert!(
        front.shots.len() > 10 && front.flips == [(3, true, true)],
        "the first fires, on its order: {front:?}"
    );
    for (unit, story) in (FIRST..).zip(&stories).skip(1) {
        assert_eq!(story.shots, [], "#{unit} can't get into range behind the first");
        assert_failure_rule(unit, story);
        let failed = story.failed.first().map(|&(tick, ..)| tick);
        let ended = story.order_ended();
        assert!(
            // By tick 520: walking in strides, the three behind fail their moves (a unit
            // asked to make way that has no clear spot out of the way, boxed in by the first and the wall, stands;
            // its sidesteps and turns are walked too). A walker closes to contact before it goes round
            // (`systems/units.md > StrideMovement`, Rules: Collisions), so each time the line ahead of it closes up it
            // gets a little nearer and its stuck clock starts again.
            failed.is_some_and(|failed| ended == Some(failed + 1) && failed < 520),
            "#{unit} doesn't wait behind the first: its move fails, and then its Attack completes: {story:?}\n{}",
            t.ascii(None)
        );
    }
    let gone = t.sim().tick() + 1;
    t.debug_at(gone, DebugCommand::Remove { id: id(FIRST) });
    watch(&mut t, &mut stories, gone + 420);
    for (unit, story) in (FIRST..).zip(&stories).skip(1) {
        assert!(
            story
                .flips
                .iter()
                .all(|&(tick, ordered, _)| !ordered || tick < story.order_ended().unwrap()),
            "#{unit} stays idle: {story:?}"
        );
        let ended = story.order_ended().unwrap();
        assert_eq!(
            story.took_it_again().first().copied(),
            Some(ended + GIVE_UP_RETRY_TICKS),
            "#{unit} takes it up again by itself 64 ticks after it gave it up: {story:?}"
        );
        // The last too, once the one ahead of it is asked aside while Reloading: no chase drops, and it walks up and
        // fires like the rest.
        assert!(
            matches!(story.shots.first(), Some(&(tick, false)) if tick > gone),
            "#{unit} fires by itself once there is room: {story:?}"
        );
    }
}

/// The same down the corridor under an AttackMove, with three Guards: the first stops in range and fires, and the units
/// behind can't get past it. Each of them gives up its chase by the Failure rule, which this test is about: no
/// indefinite wait in the mover.
///
/// **What an AttackMove then does** (`orders::reach`): a chase given up by the Failure rule puts the enemy in the reach
/// rule's rejected set, so the rear ones give up once (about 7 s), walk on, and don't turn back while the front one
/// still fires. Each unit behind gives the building up once, on its AttackMove, and never takes it up again on it; it
/// walks on along its leg, which is blocked by the first unit too, so that its AttackMove ends by the Failure rule in
/// its turn. Idle then, it tries for the building by itself every 64 ticks or so.
///
/// And they stay calm: once they have closed up (by tick 400), they don't step to and fro along the corridor, only
/// sideways across it, and they plan few paths, where the bound is one a second for each of them. When the first unit
/// leaves (removed in tick 1201), the next walks up and fires. Four start at x 536, 46 su apart: how far one of them
/// steps back depends on the layout, and in 4 of the 16 from x 536 to 548 and 44 to 48 su apart one steps back once
/// past the bound below, by up to 70 su, as measured.
#[test]
fn in_a_corridor_the_units_behind_give_up_the_chase() {
    // On the inset at 0 (`reach_inset/main.rs`): the Failure rule behind its own side does not depend on the reach.
    let _one = one_at_a_time();
    let order = OrderKind::AttackMove(Vec2::new(280.0, 224.0));
    for (kind, n, x, spacing) in [(GUARD, 3, 560.0, 60.0), (GUARD, 4, 536.0, 46.0)] {
        let mut t = in_corridor(CORRIDOR, kind, n, (x, 224.0), spacing, order);
        let mut stories = vec![Story::default(); n as usize];
        // Closed up by tick 480: the last Peacekeeper crosses the corridor by its contact step and back before it
        // closes the last 24 su.
        watch(&mut t, &mut stories, 480);
        let closed_up: Vec<f32> = (FIRST..FIRST + n).map(|unit| t.pos(unit).x).collect();
        let mut planned = 0;
        while t.sim().tick() < 1200 {
            let next = t.sim().tick() + 1;
            planned += watch(&mut t, &mut stories, next);
            let now: Vec<f32> = (FIRST..FIRST + n).map(|unit| t.pos(unit).x).collect();
            // Within two Peacekeepers' widths: once their AttackMoves have ended they are idle, and an idle unit
            // steps aside for one that tries for the building (`docs/movement.md > 6.6`). Walking in strides
            // (`systems/units.md > StrideMovement`), the last two Peacekeepers change places once that way
            // and stay so.
            assert!(
                now.iter().zip(&closed_up).all(|(now, then)| (now - then).abs() < 48.0),
                "{kind:?}: tick {}: {now:?} {closed_up:?}\n{}",
                t.sim().tick(),
                t.ascii(None)
            );
        }
        assert!(planned < 25 * (n - 1), "{kind:?}: {planned} paths in 25 s");
        let front = &stories[0];
        assert!(
            front.shots.len() > 10 && front.gave_up().is_empty(),
            "{kind:?}: the first fires all along: {front:?}"
        );
        for (unit, story) in (FIRST..).zip(&stories).skip(1) {
            assert_eq!(
                story.shots,
                [],
                "{kind:?}: #{unit} can't get into range behind the first"
            );
            assert_failure_rule(unit, story);
            let gave_up = story.gave_up();
            let failed: Vec<Tick> = story.failed.iter().map(|&(tick, ..)| tick + 1).collect();
            assert!(
                gave_up.len() == 1 && gave_up[0] < 400 && failed.first() == Some(&gave_up[0]),
                "{kind:?}: #{unit} gives up its chase once, as its move fails, by tick 400: {story:?}"
            );
            // On its AttackMove it never takes the building up again; the AttackMove ends.
            let on_its_order =
                (story.flips.iter()).filter(|&&(tick, ordered, engaged)| ordered && engaged && tick >= gave_up[0]);
            assert_eq!(on_its_order.count(), 0, "{kind:?}: #{unit}: {story:?}");
            assert!(
                story
                    .order_ended()
                    .is_some_and(|ended| ended > gave_up[0] && ended < 800),
                "{kind:?}: #{unit}'s AttackMove ends: {story:?}"
            );
        }
        t.debug_at(1201, DebugCommand::Remove { id: id(FIRST) });
        watch(&mut t, &mut stories, 1400);
        let next = &stories[1];
        assert!(
            matches!(next.shots.first(), Some(&(tick, false)) if tick < 1400),
            "{kind:?}: the next one walks up and fires, by itself: {next:?}"
        );
    }
}

/// **A narrow passage**: the corridor two tiles wide ([`PASSAGE`]), and seven Peacekeepers on an AttackMove onto the
/// building. The first row of three (Range 3) stops in range and fires: the first in the middle of the passage, along
/// its path, and one on each side of it, in the lane clear of it (`docs/movement.md > 6.3`), which leaves 17 su between
/// each of those two and the wall, too little for a fourth of 27 su. The four behind stand against it, out of range,
/// with no way round, and farther than 3 grid units from the building (about 279 su from their centres). So they follow
/// the Failure rule rather than wait until the building falls: each of them fails its move after its attempts at
/// another route ([`assert_failure_rule`]) and gives up its chase in the next tick, at least 2 s before the building
/// falls (the test asks for it).
#[test]
fn in_a_narrow_passage_the_second_row_gives_up_the_chase() {
    // On the inset at 0 (`reach_inset/main.rs`): the Failure rule behind its own side does not depend on the reach.
    let _one = one_at_a_time();
    let order = OrderKind::AttackMove(Vec2::new(280.0, 192.0));
    let mut t = in_corridor(PASSAGE, PK, 7, (620.0, 192.0), 40.0, order);
    let mut stories = vec![Story::default(); 7];
    watch(&mut t, &mut stories, 1800);
    assert!(t.sim().object(id(1)).is_none(), "the building falls by tick 1800");
    let fell = t.sim().tick();
    let fired = stories.iter().filter(|story| !story.shots.is_empty()).count();
    assert_eq!(fired, 3, "three abreast are in range\n{}", t.ascii(None));
    for (unit, story) in (FIRST..).zip(&stories) {
        assert_failure_rule(unit, story);
        if story.shots.is_empty() {
            let failed = story.failed.first().map(|&(tick, ..)| tick);
            assert!(
                failed.is_some_and(|failed| {
                    story.gave_up().first() == Some(&(failed + 1)) && failed + 1 + sc_sim::secs(2.0) <= fell
                }),
                "#{unit}'s move fails, and it gives up its chase in the next tick, at least 2 s before the building \
                 falls in tick {fell}: {story:?}"
            );
        }
    }
}

/// 40 × 12 open tiles with player 1's Deployment Center on tiles (15, 3) to (18, 6), and eight Sabre Legionnaires
/// of player 2 (Colonists) east of it, as in [`super::assault`]: a column along the row `y`, or a line. They are
/// ordered to attack it (from 21.5 GU, where they see it) or to attack-move to the ground just east of it.
fn sabres(formation: Formation, spacing: f32, y: f32, attack: bool) -> TestSim {
    let row = ".".repeat(40);
    let map = vec![row; 12].join("\n");
    let mut builder = ScenarioBuilder::new(&map)
        .faction(P2, Faction::Colonists)
        .spawn(DC, Some(P1), SpawnAt::Tile(TilePos::new(15, 3)))
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(1, 9)));
    let x = if attack { 21.5 * 64.0 } else { 26.0 * 64.0 };
    for i in 0..8 {
        let at = match formation {
            Formation::Column => Vec2::new(x + spacing * i as f32, y),
            Formation::Line => Vec2::new(x + 64.0, 40.0 + spacing * i as f32),
        };
        builder = builder.spawn(SABRE, Some(P2), SpawnAt::Point(at));
    }
    let mut t = builder.start();
    let units: Vec<ObjectId> = (FIRST..FIRST + 8).map(id).collect();
    // Facing west, their way ([`TestSim::face`]), as in [`in_corridor`].
    for unit in FIRST..FIRST + 8 {
        t.face(unit, std::f32::consts::PI);
    }
    let order = if attack {
        OrderKind::Attack(id(1))
    } else {
        OrderKind::AttackMove(gu(19.6, 4.5))
    };
    t.order_at(2, P2, &units, order, false);
    t.run_until(2);
    t
}

/// Eight Sabre Legionnaires on a Deployment Center: the blocked ones give up, then re-acquire on their own. Under an
/// Attack and an AttackMove, in three layouts. The front rank strikes; the Sabres behind it, within 3 grid units of the
/// building and out of range, give it up (an Attack completes; an AttackMove walks on). Idle after an Attack, each of
/// them takes it up again by itself before the building falls. On an AttackMove the chase given up is one the unit
/// can't finish: it walks on along its leg, and engages the building again on its order only where it strikes it,
/// within weapon range. None of them waits behind the others ([`assert_failure_rule`]).
///
/// An AttackMove also lets the building go while the unit is still on its way, where its chase takes it farther than
/// the leash from its route, and takes it up again once back within it
/// (`systems/controls/command_behaviors.md > AttackMovingToLocation > Algorithm`, steps 2 and 3): such a drop
/// ([`Story::dropped_on_the_way`]) is no give-up. In layout Column 64 250 a unit stands 384.71 su from its
/// route, (2112, 250) to (1478, 288), past the leash's 384 su, and lets the building go while still moving; back within
/// the leash, it takes it up again; when its move ends it gives the building up by the Failure rule and stays off it.
#[test]
fn eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again() {
    // On the inset at 0 (`reach_inset/main.rs`): the Failure rule behind its own side does not depend on the reach.
    let _one = one_at_a_time();
    for attack in [true, false] {
        for (formation, spacing, y) in [
            (Formation::Column, 45.0, 288.0),
            (Formation::Column, 64.0, 250.0),
            (Formation::Line, 80.0, 0.0),
        ] {
            let mut t = sabres(formation, spacing, y, attack);
            let mut stories = vec![Story::default(); 8];
            watch(&mut t, &mut stories, 1200);
            let layout = format!("attack {attack}, {formation:?} {spacing} {y}");
            assert!(t.sim().object(id(1)).is_none(), "{layout}: the building still stands");
            let mut blocked = 0;
            for (unit, story) in (FIRST..).zip(&stories) {
                assert_failure_rule(unit, story);
                if story.gave_up().is_empty() {
                    assert!(
                        !story.shots.is_empty(),
                        "{layout}: #{unit} neither strikes nor gives up: {story:?}"
                    );
                    continue;
                }
                blocked += 1;
                if attack {
                    assert!(
                        !story.took_it_again().is_empty(),
                        "{layout}: #{unit} doesn't take it up again: {story:?}"
                    );
                } else {
                    // From its give-up by the Failure rule on: a drop on its way is the leash's, and the unit takes the
                    // building up again on its order once back within the leash.
                    let failure = (story.gave_up().into_iter()).find(|tick| !story.dropped_on_the_way.contains(tick));
                    let on_its_order = (story.flips.iter())
                        .filter(|&&(tick, ordered, engaged)| {
                            ordered && engaged && failure.is_some_and(|gave_up| tick >= gave_up)
                        })
                        .count();
                    assert!(
                        on_its_order == 0 || !story.shots.is_empty(),
                        "{layout}: #{unit} takes it up again out of its reach: {story:?}"
                    );
                }
            }
            // As measured: 1 or 2 of the eight in a layout under an Attack, up to 4 under an AttackMove.
            assert!(blocked >= 1, "{layout}: {blocked} gave up");
        }
    }
}
