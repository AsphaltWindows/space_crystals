//! The soak sweep: every pairing on every Skirmish Default map ([`super::maps`]), each with every seed of [`SEEDS`]
//! (the game's, `GameSetup::seed`, and the script's choices, [`STREAM`]), in three parts:
//! 1. **The openings** ([`OPENINGS_TIME`]), as [`super::Pairing::play`] plays them, with its checks, but for the Cults,
//!    whose line trains [`MILITANTS`] Militants (`super::openings::cults_training`): gathering, the Armory's group
//!    Build, the Recruits' entry and their training. At a moment the seed picks while it holds units, each Cults
//!    player's Armory is destroyed (`DebugCommand::Remove`, the one way objects leave the game, `Sim::remove_objects`),
//!    and its units are evacuated (`destruction`; `factions/cults/economy.md > Cults Building Mechanics > Evacuation
//!    on Destruction`).
//! 2. **A fight** ([`FIGHT_TIME`], `fight`): each player's extras, debug spawns by their home, sent to meet the next
//!    player's halfway; the Cults' Hand of Heaven driving through, a Sparrow circling a corner first, the Prayer-mobile
//!    casting Suppress and Inspire, a Shrine casting its two abilities, the Disciples channelling Shroud, and the GDO's
//!    Rocketmen locking on; the GDO's, the Syndicate's and the Cults' labs research, Recruits staffing the Cults' and
//!    one of them destroyed with its staff inside (`labs`). The openings play on, their books balanced.
//! 3. **The end** ([`super::end`]): player 2's buildings removed, and player 1 wins.
//!
//! After every tick, beside `TestSim`'s invariants (among them that no unit overlaps a building (I1), that reserved
//! Recruits are held in their Armory (R1), E1, C1, A1, T1, H1 and B1, and the tread law, S1) and the pairings' own
//! ([`super::check`]), the soak's (`watch`):
//! - **Unit Control**: the sum of the Cults usages plus the orphans equals the Cults units alive: for each Cults
//!   player, their Halls' usages and their orphaned points (`Lineages`) are the Unit Control costs of their units, on
//!   the map and held, but for their illusions, and of their Halls' Recruits in production, and the HUD's figure
//!   (`Sim::army_cap`).
//! - **Held units**: held units are only in buildings that exist: a unit held in a building is in one that is on the
//!   map, holds units, and is its owner's; one held at a site, in a site.
//! - **Sites**: a site's progress is never above its total.
//! - **Gliders**: air units stay within the overshoot bound: a Glider is never farther off the map than its overshoot
//!   bound (`watch::overshoot_bound`).
//! - **Crushing**: a crushed unit is gone in the tick, removed with no Hit and no Died, crushable, and the
//!   crusher's enemy, by a kind that crushes; the soak counts them.
//! - **Suppress**: a unit that holds its fire doesn't aim, and fires only a shot under way as it was
//!   suppressed (`sc_sim::suppress`).
//! - **Buffs**: a buff works until its time is up, never less (F1 checks it ends then): one held in a
//!   tick whose time isn't up after the next is held after it, of a unit that is still there and still of a kind its
//!   ability affects.
//!
//! Each game runs on one of [`WORKERS`] threads, and is named in the output and in a failure by its command line and
//! seed. `SOAK_ONLY=<text>` plays only the games whose name contains it.

mod destruction;
mod fight;
mod grenades;
mod labs;
mod watch;

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

use sc_sim::testing::TestSim;
use sc_sim::testing::build_order::Books;
use sc_sim::testing::syndicate::SupplyBooks;
use sc_sim::{Faction, Object, PlayerCommand, PlayerId, Rng, Sim, TICKS_PER_SECOND, Tick};

use super::openings::{self, Opening};
use super::{Map, Pairing, Side, check, end, followable, gate_takes, maps, panic_message};
use destruction::Destruction;
use fight::Fight;
use watch::Watch;

/// The seeds each pairing plays with.
const SEEDS: [u64; 4] = [1, 2, 3, 4];
/// The stream of the script's choices (`Rng::new(seed, STREAM)`), apart from the game's own.
const STREAM: u64 = 0x50a4_5eed;
/// The openings' game time.
const OPENINGS_TIME: Tick = 3 * 60 * TICKS_PER_SECOND;
/// The fight's game time: long enough for a Prayer-mobile to cast Suppress (`fight`).
const FIGHT_TIME: Tick = 150 * TICKS_PER_SECOND;
/// The Militants the soak's Cults train (`openings::cults_training`): enough for their Armory to hold Recruits for a
/// while.
const MILITANTS: usize = 6;
/// The most ticks with units inside an Armory that pass before it is destroyed: the seed picks how many.
const SKIP: u32 = 48;
/// The threads the games run on.
const WORKERS: usize = 8;

/// Every pairing on every map with every seed, for the openings, a fight and the end (module docs).
#[test]
#[ignore = "every pairing, map and seed: cargo test -p sc_sim --release --test sim_game pairings::soak -- --ignored --nocapture"]
fn soak_sweep() {
    let maps = maps();
    assert!(!maps.is_empty(), "there is no Skirmish Default map");
    let games: Vec<(Pairing, u64)> = (maps.iter())
        .flat_map(|map: &Map| {
            (Faction::ALL.iter())
                .flat_map(move |&a| Faction::ALL.iter().map(move |&b| Pairing { map, factions: [a, b] }))
        })
        .flat_map(|pairing| {
            SEEDS.map(|seed| {
                (
                    Pairing {
                        map: pairing.map,
                        factions: pairing.factions,
                    },
                    seed,
                )
            })
        })
        .collect();
    assert_eq!(
        games.len(),
        16 * maps.len() * SEEDS.len(),
        "16 pairings a map, each with every seed"
    );
    let only = std::env::var("SOAK_ONLY").ok();
    let mut games = games;
    games.retain(|(pairing, seed)| {
        only.as_ref()
            .is_none_or(|only| name(pairing, *seed).contains(only.as_str()))
    });
    let started = now();
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Played>> = Mutex::new(Vec::new());
    thread::scope(|s| {
        for worker in 0..WORKERS {
            let (games, next, results) = (&games, &next, &results);
            let thread = thread::Builder::new().name(format!("soak worker {worker}"));
            thread
                .spawn_scoped(s, move || {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((pairing, seed)) = games.get(i) else { break };
                        let name = name(pairing, *seed);
                        let result = panic::catch_unwind(AssertUnwindSafe(|| soak(pairing, *seed)));
                        let result = result.map_err(|payload: Box<dyn Any + Send>| panic_message(payload));
                        results.lock().expect("the results").push((i, name, result));
                    }
                })
                .expect("a worker thread");
        }
    });
    let mut results = results.into_inner().expect("the results");
    results.sort_by_key(|&(i, _, _)| i);
    let mut total = Tally::default();
    for (_, name, result) in &results {
        match result {
            Ok((came, tally)) => {
                println!("{name}: {came}");
                total.add(tally);
            }
            Err(message) => println!("{name}: FAILED: {message}"),
        }
    }
    let failed: Vec<String> = (results.iter())
        .filter_map(|(_, name, result)| Some(format!("{name}: {}", result.as_ref().err()?)))
        .collect();
    println!(
        "{} games in {:.1} s: {} ticks; {}",
        results.len(),
        started.elapsed().as_secs_f32(),
        total.ticks,
        total.summary()
    );
    assert!(
        failed.is_empty(),
        "{} of {} games failed:\n{}",
        failed.len(),
        results.len(),
        failed.join("\n")
    );
    if games
        .iter()
        .any(|(pairing, _)| pairing.factions.contains(&Faction::Gdo))
    {
        for (count, what) in [
            (total.researched, "technologies completed"),
            (total.weapon_line_hits, "hits raised by a weapon line"),
            (total.armour_line_hits, "hits on armour raised by a line"),
            (total.gated, "Riot Shield presses refused by a tech gate"),
            (total.raises, "Raises taken"),
        ] {
            assert!(count > 0, "no {what} in the GDO sides' games");
        }
    }
    if games
        .iter()
        .any(|(pairing, _)| pairing.factions.contains(&Faction::Syndicate))
    {
        for (count, what) in [
            (total.grenades_thrown, "Sonic Grenades thrown"),
            (total.slowed, "infantry units slowed by a burst"),
            (total.grenades_rearmed, "grenades rearmed at a Vault"),
            (total.syndicate_researched, "technologies completed"),
            (total.refracts, "Refracts cast"),
            (total.refract_gated, "Refract presses refused by its tech gate"),
            (total.emp_thrown, "EMP Grenades thrown"),
            (total.emp_disabled, "vehicles disabled by an EMP burst"),
        ] {
            assert!(count > 0, "no {what} in the Syndicate sides' games");
        }
    }
    if games
        .iter()
        .any(|(pairing, _)| pairing.factions.contains(&Faction::Colonists))
    {
        for (count, what) in [
            (total.colonists_researched, "technologies completed"),
            (total.stasis_gated, "Stasis presses refused by its tech gate"),
        ] {
            assert!(count > 0, "no {what} in the Colonists sides' games");
        }
    }
    if games
        .iter()
        .any(|(pairing, _)| pairing.factions.contains(&Faction::Cults))
    {
        for (count, what) in [
            (total.cults_researched, "technologies completed"),
            (total.lab_entries, "Recruit entries into a lab"),
            (total.held_research, "lab ticks held with research queued and no staff"),
            (total.labs_destroyed, "labs destroyed with staff inside"),
        ] {
            assert!(count > 0, "no {what} in the Cults sides' games");
        }
    }
}

/// A game played: its place in the sweep, its name, and what came of it or why it failed.
type Played = (usize, String, Result<(String, Tally), String>);

/// The wall clock, for the sweep's time in the output. Only tests read a clock: nothing in the sim can
/// (`ARCHITECTURE.md > Determinism`).
#[expect(
    clippy::disallowed_methods,
    reason = "the sweep reports its time; the sim itself never reads a clock"
)]
fn now() -> Instant {
    Instant::now()
}

/// A game's name: its pairing's command line, and its seed.
fn name(pairing: &Pairing, seed: u64) -> String {
    format!("{} (seed {seed})", pairing.name())
}

/// What a game, or the sweep, saw happen.
#[derive(Clone, Debug, Default)]
struct Tally {
    ticks: u64,
    /// Armories destroyed with units inside, the units evacuated, and the trainings refunded.
    destroyed: u32,
    evacuated: u32,
    refunded: u32,
    /// Casts, by ability: Perseverance, Empowerment, Inspire, Suppress, Scan, Sonic Grenade (bursts).
    casts: [u32; 7],
    shrouds: u32,
    /// Mirages cast.
    mirages: u32,
    /// The Psions' Disables, launched anchors and Phase Shifts, from the events; their commands the gate took and
    /// refused, and the Preservations among those taken (the sim has no event for a Preservation).
    disables: u32,
    anchors: u32,
    shifts: u32,
    psion_taken: u32,
    psion_refused: u32,
    preservations: u32,
    crushed: u32,
    /// The Carriers' arm (`fight`, `Fight::carriers`): boardings of a Carrier, and of them the units delivered aboard
    /// by the Star Portal's rally; the Launch Talons the gate took, and the Talons launched; the launches whose enemy
    /// was lost with Talons still aboard; the Talons that left a Carrier (launched or thrown out) Charged, and
    /// overcharged as they came out; the Talons thrown out; the Launch Talons refused with nothing aboard, and in
    /// stasis.
    boardings: u32,
    delivered: u32,
    launches: u32,
    launched: u32,
    launches_stopped: u32,
    left_charged: u32,
    left_overcharged: u32,
    thrown_out: u32,
    launch_refused_empty: u32,
    launch_refused_stasis: u32,
    /// Unit ticks spent holding fire, and buffs that ended as their time was up.
    suppressed: u64,
    ended: u32,
    /// The attacks made and the units that died, in the fight.
    attacks: u32,
    deaths: u32,
    /// Glider ticks off the map, and the farthest off it one went, in space units.
    off_map: u64,
    farthest: f32,
    /// The GDO sides' research (`labs`): the technologies completed; the hits raised by a weapon line, and those on
    /// armour raised by a line (the Syndicate's too); the Riot Shield presses refused by a tech gate, and the Raises
    /// the gate took.
    researched: u32,
    weapon_line_hits: u32,
    armour_line_hits: u32,
    gated: u32,
    raises: u32,
    /// The Syndicate sides' research and Refract (`labs`): the technologies completed; the Refracts cast; the Refract
    /// presses refused by its tech gate.
    syndicate_researched: u32,
    refracts: u32,
    refract_gated: u32,
    /// The Cults sides' research (`labs`): the technologies completed; the Recruits' entries into a lab; the lab ticks
    /// with research queued and no staff, held; the labs destroyed with staff inside, and the staff evacuated.
    cults_researched: u32,
    /// The Colonists sides' research (`labs`): the technologies completed; the Stasis presses refused by its tech gate.
    colonists_researched: u32,
    stasis_gated: u32,
    lab_entries: u32,
    held_research: u32,
    labs_destroyed: u32,
    staff_evacuated: u32,
    /// The Syndicate sides' Sonic Grenades (`grenades`): thrown; the throws the gate refused; the infantry units a
    /// burst slowed, each unit each burst; the grenades rearmed at a Vault.
    grenades_thrown: u32,
    grenades_refused: u32,
    slowed: u32,
    grenades_rearmed: u32,
    /// The Syndicate sides' EMP Grenades (`grenades`): thrown; the throws the gate refused; the vehicles a burst
    /// disabled, each vehicle each burst.
    emp_thrown: u32,
    emp_refused: u32,
    emp_disabled: u32,
}

impl Tally {
    fn add(&mut self, other: &Tally) {
        self.ticks += other.ticks;
        self.destroyed += other.destroyed;
        self.evacuated += other.evacuated;
        self.refunded += other.refunded;
        for (mine, theirs) in self.casts.iter_mut().zip(other.casts) {
            *mine += theirs;
        }
        self.shrouds += other.shrouds;
        self.mirages += other.mirages;
        self.disables += other.disables;
        self.anchors += other.anchors;
        self.shifts += other.shifts;
        self.psion_taken += other.psion_taken;
        self.psion_refused += other.psion_refused;
        self.preservations += other.preservations;
        self.crushed += other.crushed;
        self.boardings += other.boardings;
        self.delivered += other.delivered;
        self.launches += other.launches;
        self.launched += other.launched;
        self.launches_stopped += other.launches_stopped;
        self.left_charged += other.left_charged;
        self.left_overcharged += other.left_overcharged;
        self.thrown_out += other.thrown_out;
        self.launch_refused_empty += other.launch_refused_empty;
        self.launch_refused_stasis += other.launch_refused_stasis;
        self.suppressed += other.suppressed;
        self.ended += other.ended;
        self.attacks += other.attacks;
        self.deaths += other.deaths;
        self.off_map += other.off_map;
        self.farthest = self.farthest.max(other.farthest);
        self.researched += other.researched;
        self.weapon_line_hits += other.weapon_line_hits;
        self.armour_line_hits += other.armour_line_hits;
        self.gated += other.gated;
        self.raises += other.raises;
        self.grenades_thrown += other.grenades_thrown;
        self.grenades_refused += other.grenades_refused;
        self.slowed += other.slowed;
        self.grenades_rearmed += other.grenades_rearmed;
        self.syndicate_researched += other.syndicate_researched;
        self.refracts += other.refracts;
        self.refract_gated += other.refract_gated;
        self.cults_researched += other.cults_researched;
        self.colonists_researched += other.colonists_researched;
        self.stasis_gated += other.stasis_gated;
        self.lab_entries += other.lab_entries;
        self.held_research += other.held_research;
        self.labs_destroyed += other.labs_destroyed;
        self.staff_evacuated += other.staff_evacuated;
        self.emp_thrown += other.emp_thrown;
        self.emp_refused += other.emp_refused;
        self.emp_disabled += other.emp_disabled;
    }

    fn summary(&self) -> String {
        let [health, energy, inspire, suppress, scan, sonic, _emp] = self.casts;
        format!(
            "{} Armories destroyed, {} units evacuated, {} trainings refunded; casts: {health} Perseverance, \
             {energy} Empowerment, {inspire} Inspire, {suppress} Suppress, {scan} Scan, {sonic} Sonic Grenade; {} Shrouds; {} Mirages; Psions: {} Disables, {} anchors, {} Phase Shifts, {} Preservation commands, {} commands taken, {} refused; {} buffs ended on time; \
             Carriers: {} boardings, {} delivered aboard, {} launches, {} Talons launched, {} launches stopped, {} left \
             Charged, {} overcharged, {} thrown out, {} launches refused empty, {} in stasis; \
             {} unit ticks suppressed; {} crushed; {} attacks, {} deaths; {} Glider ticks off the map, at most {:.0} su; research: {} technologies completed, {} hits raised by a \
             weapon line, {} on armour raised by a line, {} presses refused by a tech gate, {} Raises; Sonic Grenades: {} thrown, {} throws \
             refused, {} infantry slowed, {} rearmed at a Vault; Syndicate research: {} technologies completed, \
             {} Refracts cast, {} Refract presses refused by its tech gate; Cults research: {} technologies completed, \
             {} Recruit entries into a lab, {} lab ticks held with no staff, {} labs destroyed with {} staff \
             evacuated; Colonists research: {} technologies completed, {} Stasis presses refused by its tech gate; \
             EMP Grenades: {} thrown, {} throws refused, {} vehicles disabled",
            self.destroyed,
            self.evacuated,
            self.refunded,
            self.shrouds,
            self.mirages,
            self.disables,
            self.anchors,
            self.shifts,
            self.preservations,
            self.psion_taken,
            self.psion_refused,
            self.ended,
            self.boardings,
            self.delivered,
            self.launches,
            self.launched,
            self.launches_stopped,
            self.left_charged,
            self.left_overcharged,
            self.thrown_out,
            self.launch_refused_empty,
            self.launch_refused_stasis,
            self.suppressed,
            self.crushed,
            self.attacks,
            self.deaths,
            self.off_map,
            self.farthest,
            self.researched,
            self.weapon_line_hits,
            self.armour_line_hits,
            self.gated,
            self.raises,
            self.grenades_thrown,
            self.grenades_refused,
            self.slowed,
            self.grenades_rearmed,
            self.syndicate_researched,
            self.refracts,
            self.refract_gated,
            self.cults_researched,
            self.lab_entries,
            self.held_research,
            self.labs_destroyed,
            self.staff_evacuated,
            self.colonists_researched,
            self.stasis_gated,
            self.emp_thrown,
            self.emp_refused,
            self.emp_disabled
        )
    }
}

/// Plays `pairing` with `seed` (module docs), and says what came of it. Panics at the first check that fails.
fn soak(pairing: &Pairing, seed: u64) -> (String, Tally) {
    let mut scenario = pairing.scenario();
    scenario.setup.seed = seed;
    let problems = scenario.validate();
    assert!(problems.is_empty(), "the game can't start: {problems:?}");
    let mut t = TestSim::new(scenario);
    let mut rng = Rng::new(seed, STREAM);
    let players: Vec<(PlayerId, Faction)> = (t.sim().players().iter()).map(|p| (p.id, p.faction)).collect();
    let mut sides: Vec<Side> = (players.iter())
        .map(|&(player, _)| Side {
            player,
            opening: opening(t.sim(), player),
            gathered: 0,
        })
        .collect();
    let mut destructions: Vec<Destruction> = (players.iter())
        .filter(|&&(_, faction)| faction == Faction::Cults)
        .map(|&(player, _)| Destruction::new(player, rng.below(SKIP)))
        .collect();
    let mut fight = Fight::new(&players, OPENINGS_TIME + 1, &mut rng);
    let mut watch = Watch::default();
    watch.remember(t.sim());
    let mut tally = Tally::default();
    while t.sim().tick() < OPENINGS_TIME + FIGHT_TIME {
        let tick = t.sim().tick() + 1;
        let commands: Vec<PlayerCommand> = (sides.iter_mut())
            .filter_map(|side| side.opening.as_mut())
            .flat_map(|opening| opening.play(t.sim()))
            .collect();
        gate_takes(t.sim(), &commands);
        let mut extra: Vec<PlayerCommand> = (destructions.iter_mut())
            .filter_map(|d| d.before(t.sim(), &commands))
            .collect();
        extra.extend(fight.commands(t.sim()));
        gate_takes(t.sim(), &extra);
        let books: Vec<_> = (sides.iter())
            .map(|side| {
                let (paid, supplies) = side.opening.as_ref().map_or((0, 0), |opening| opening.paid_in(tick));
                // The fight's trainings and research too (`Fight::paid`).
                let (fight_crystals, fight_supplies) = fight.paid(side.player);
                let paid = (paid + fight_crystals, supplies + fight_supplies);
                // A grant of the research's means (`Fight::granting`) is no book entry: that step goes unchecked.
                let granted = fight.granting(side.player);
                let crystals =
                    (followable(t.sim(), side.player) && !granted).then(|| Books::open(t.sim(), side.player));
                (
                    crystals,
                    (!granted).then(|| SupplyBooks::open(t.sim(), side.player)),
                    paid,
                )
            })
            .collect();
        for c in commands.into_iter().chain(extra) {
            t.at(tick, c.player, c.command);
        }
        t.step();
        for (side, (crystals, supplies, (paid, paid_supplies))) in sides.iter_mut().zip(books) {
            if let Some(books) = crystals {
                let entry = books.close(t.sim(), paid);
                side.gathered += entry.mined + entry.delivered;
            }
            if let Some(books) = supplies {
                books.close(t.sim(), paid_supplies);
            }
        }
        check(t.sim());
        watch.check(t.sim(), &mut tally);
        for d in &mut destructions {
            d.after(t.sim(), &mut tally);
        }
        fight.after(t.sim(), &mut tally);
        let defeated: Vec<PlayerId> = (t.sim().players().iter())
            .filter(|p| p.is_defeated())
            .map(|p| p.id)
            .collect();
        assert!(defeated.is_empty(), "tick {tick}: {defeated:?} defeated before the end");
    }
    tally.ticks = u64::from(t.sim().tick());
    for side in sides.iter().filter(|side| side.opening.is_some()) {
        assert!(side.gathered > 0, "player {}'s opening gathered nothing", side.player.0);
    }
    let destroyed: Vec<String> = (destructions.iter())
        .map(|d| {
            let removal =
                (d.removal.as_ref()).unwrap_or_else(|| panic!("player {}'s Armory never held a unit", d.player.0));
            format!(
                "player {}'s Armory destroyed in tick {} with {} inside",
                d.player.0,
                removal.tick,
                removal.units.len()
            )
        })
        .collect();
    let gathered: Vec<String> = (sides.iter())
        .map(|side| format!("player {} {}", side.player.0, side.gathered))
        .collect();
    let (removed, won) = end(&mut t);
    let came = format!(
        "Space Crystals gathered: {}; {}{}; then {removed} buildings removed: player 1 won in tick {won}",
        gathered.join(", "),
        (destroyed.iter()).map(|d| format!("{d}; ")).collect::<String>(),
        tally.summary(),
    );
    (came, tally)
}

/// `player`'s opening (`super::opening`), the Cults' training [`MILITANTS`] (module docs).
fn opening(sim: &Sim, player: PlayerId) -> Option<Box<dyn Opening>> {
    match sim.player(player)?.faction {
        Faction::Cults => Some(openings::cults_training(sim, player, MILITANTS)),
        _ => super::opening(sim, player),
    }
}

/// Every object of the game: the map's, and the units held off it.
fn everything(sim: &Sim) -> impl Iterator<Item = &Object> {
    sim.objects().chain(sim.held().map(|held| &held.object))
}
