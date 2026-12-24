//! The detectors of the factions' rosters (`systems/mechanics/stealth_and_detection.md > Detection`), each revealing
//! to its owner the hidden enemy objects within its DetectionRadius: the GDO's Missile Turret
//! (`factions/gdo/structures/missile_turret.md > Detector`), the Colonists' Skysling
//! (`factions/colonists/structures/skysling.md > Detector`), the Syndicate's Prism (`factions/syndicate/units/prism.md >
//! Detector`), and the Cults' Garrison and Bastion, empty or not (`factions/cults/structures/garrison.md > Detector`,
//! `factions/cults/units/bastion.md > Detector`); a Garrison under construction detects nothing. The Radar Station's
//! Scan is `radar/scans.rs`'s, the Null Chamber exit buff `null_chamber/buff.rs`'s.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    Reject, SimEvent, SpawnAt, Target, TilePos, Vec2,
};

use ObjectKind::{
    Armory, Bastion, Garrison, Generator, Militant, Mine, MissileTurret, Observer, Prism, Recruit, Skysling,
    SubterraneanTransportBurrowed, Talon,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GU: f32 = 64.0;

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// A flat map of 48 × 30 tiles, player 1 playing `mine` and player 2 `theirs`.
fn field(mine: Faction, theirs: Faction) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(48); 30].join("\n"))
        .faction(P1, mine)
        .faction(P2, theirs)
}

/// Whether object `n` is hidden from player 1: by its own rule, unrevealed, and not Visible to it.
fn hidden(t: &TestSim, n: u32) -> bool {
    let o = t.sim().object(id(n)).expect("alive");
    t.sim().hidden_from(o, P1) && !t.sim().is_visible(P1, o)
}

/// Whether object `n` is revealed to player 1 and Visible to it.
fn seen(t: &TestSim, n: u32) -> bool {
    let o = t.sim().object(id(n)).expect("alive");
    !t.sim().hidden_from(o, P1) && t.sim().is_visible(P1, o)
}

/// What the gate says to player 1's unit `unit` attacking `target` now.
fn attack(t: &TestSim, unit: u32, target: u32) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![id(unit)],
            kind: OrderKind::Attack(id(target)),
            queue: false,
        },
    })
}

/// The hits `attacker` landed on `target`.
fn hits(t: &TestSim, attacker: u32, target: u32) -> usize {
    (t.events().iter())
        .filter(
            |(_, e)| matches!(*e, SimEvent::Hit { attacker: a, target: b, .. } if a == id(attacker) && b == id(target)),
        )
        .count()
}

/// Player 1's complete Missile Turret (1, with a Generator, 2, for its Power) and player 2's always-invisible Observers
/// 4 grid units (3) and 9 (4) east of it: the near one is revealed to player 1 and the turret shoots it; the far one,
/// beyond the DetectionRadius of 6, stays hidden.
#[test]
fn a_missile_turret_reveals_an_observer_within_6_gu_and_shoots_it() {
    let at = Vec2::new(10.0 * GU + 32.0, 10.0 * GU + 32.0);
    let mut t = field(Faction::Gdo, Faction::Colonists)
        .spawn(MissileTurret, Some(P1), tile(10, 10))
        .spawn(Generator, Some(P1), tile(2, 2))
        .spawn(Observer, Some(P2), point(at.x + 4.0 * GU, at.y))
        .spawn(Observer, Some(P2), point(at.x + 9.0 * GU, at.y))
        .start();
    t.run(2);
    assert!(seen(&t, 3), "revealed within 6 GU");
    assert!(hidden(&t, 4), "hidden beyond");
    t.run(120);
    assert!(hits(&t, 1, 3) > 0, "the turret shoots the revealed Observer");
    assert_eq!(hits(&t, 1, 4), 0);
}

/// Player 1's Skysling (1) and player 2's burrowed Subterranean Transport (2) 4 grid units east of its centre: the
/// Transport is revealed to player 1, whose Talon (3), of a Universal attack (`systems/combat.md > ValidTarget`), may now
/// attack it, while the Skysling, which hits only air, never fires at it.
#[test]
fn a_skysling_reveals_a_burrowed_transport_it_cannot_shoot() {
    let at = Vec2::new(11.0 * GU, 11.0 * GU);
    let mut t = field(Faction::Colonists, Faction::Syndicate)
        .spawn(Skysling, Some(P1), tile(10, 10))
        .spawn(SubterraneanTransportBurrowed, Some(P2), point(at.x + 4.0 * GU, at.y))
        .spawn(Talon, Some(P1), point(at.x, at.y + 3.0 * GU))
        .start();
    t.without_auto_targeting();
    t.run(2);
    assert!(seen(&t, 2), "revealed within 6 GU");
    assert_eq!(attack(&t, 3, 2), Ok(()), "targetable for another of player 1's units");
    t.run(120);
    assert_eq!(hits(&t, 1, 2), 0, "the Skysling never fires at it");
}

/// Player 1's Prism (1) and player 2's mines (16 su wide) whose edges are 5.5 grid units east of it (2) and 6.5 west
/// (3): its DetectionRadius is its SightRange of 6, so only the near one is revealed, and targetable.
#[test]
fn a_prism_reveals_mines_within_its_sight_of_6_gu_and_not_beyond() {
    let at = Vec2::new(1000.0, 1000.0);
    let mut t = field(Faction::Syndicate, Faction::Gdo)
        .spawn(Prism, Some(P1), SpawnAt::Point(at))
        .spawn(Mine, Some(P2), point(at.x + 5.5 * GU + 8.0, at.y))
        .spawn(Mine, Some(P2), point(at.x - 6.5 * GU - 8.0, at.y))
        .start();
    t.without_auto_targeting();
    t.run(2);
    assert!(seen(&t, 2), "revealed within 6 GU");
    assert!(hidden(&t, 3), "hidden beyond 6 GU");
}

/// Player 1's empty Garrison (1, tiles (12, 10) to (13, 11)) and player 2's always-invisible Observer (2) 4 grid units
/// east of its centre: the Observer is revealed to player 1, and its Militant (3) may attack it.
#[test]
fn an_empty_garrison_reveals_an_observer_within_5_gu() {
    let at = Vec2::new(13.0 * GU, 11.0 * GU);
    let mut t = field(Faction::Cults, Faction::Colonists)
        .spawn(Garrison, Some(P1), tile(12, 10))
        .spawn(Observer, Some(P2), point(at.x + 4.0 * GU, at.y))
        .spawn(Militant, Some(P1), point(at.x, at.y + 4.0 * GU))
        .start();
    t.without_auto_targeting();
    t.run(2);
    assert!(seen(&t, 2), "revealed within 5 GU");
    assert_eq!(attack(&t, 3, 2), Ok(()), "targetable for another Cults unit");
}

/// Player 1's Bastion (1), empty, drives east along y = 1000 past player 2's mines 3 grid units north (2) and 4 south
/// (3) of its road, and one 8 grid units south (4): each of the near two is revealed as it passes and hidden again once
/// it is past; the far one never is.
#[test]
fn a_moving_bastion_reveals_the_mines_it_passes_within_its_detection_radius() {
    let mut t = field(Faction::Cults, Faction::Gdo)
        .spawn(Bastion, Some(P1), point(300.0, 1000.0))
        .spawn(Mine, Some(P2), point(900.0, 1000.0 - 3.0 * GU))
        .spawn(Mine, Some(P2), point(1500.0, 1000.0 + 4.0 * GU))
        .spawn(Mine, Some(P2), point(1200.0, 1000.0 + 8.0 * GU))
        .start();
    t.without_auto_targeting();
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(2800.0, 1000.0))),
        false,
    );
    let mut revealed = [false; 3];
    for _ in 0..2000 {
        t.step();
        for (n, was) in (2..=4).zip(&mut revealed) {
            *was |= !hidden(&t, n);
        }
        if t.sim().object(id(1)).unwrap().pos.x > 2500.0 {
            break;
        }
    }
    assert!(t.sim().object(id(1)).unwrap().pos.x > 2500.0, "the Bastion drove past");
    assert_eq!(revealed, [true, true, false]);
    assert!(hidden(&t, 2) && hidden(&t, 3), "hidden again behind it");
}

/// Player 1's empty Bastion (1) and player 2's always-invisible Observer (2) 5.5 grid units east of its centre, past
/// the Garrison's radius: the Observer is revealed to player 1 and its Militant (3) may attack it
/// (`factions/cults/units/bastion.md > Detector`).
#[test]
fn an_empty_bastion_reveals_an_observer_5_and_a_half_gu_away() {
    let at = Vec2::new(800.0, 704.0);
    let mut t = field(Faction::Cults, Faction::Colonists)
        .spawn(Bastion, Some(P1), point(at.x, at.y))
        .spawn(Observer, Some(P2), point(at.x + 5.5 * GU, at.y))
        .spawn(Militant, Some(P1), point(at.x, at.y + 4.0 * GU))
        .start();
    t.without_auto_targeting();
    t.run(2);
    assert!(seen(&t, 2), "revealed within 6 GU");
    assert_eq!(attack(&t, 3, 2), Ok(()), "targetable for another Cults unit");
}

/// A detector under construction detects nothing (`systems/mechanics/stealth_and_detection.md > Detection`): two of
/// player 1's Recruits build a Garrison (its TechPrerequisite, an Armory, is player 1's) 4 grid units from player 2's
/// always-invisible Observer, which stays hidden from player 1 while the Garrison is a site and is revealed once it is
/// complete.
#[test]
fn a_garrison_under_construction_detects_nothing() {
    let origin = TilePos::new(12, 10);
    let mut t = field(Faction::Cults, Faction::Colonists)
        .spawn(Armory, Some(P1), tile(2, 2))
        .spawn(Observer, Some(P2), point(13.0 * GU + 4.0 * GU, 11.0 * GU))
        .spawn(Recruit, Some(P1), point(1100.0, 704.0))
        .spawn(Recruit, Some(P1), point(1100.0, 740.0))
        .start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    let build = OrderKind::Build {
        kind: Garrison,
        origin,
        orientation: BuildingOrientation::default(),
    };
    t.order_at(2, P1, &[id(3), id(4)], build, false);
    let garrison = |t: &TestSim| (t.sim().objects()).find(|o| o.kind == Garrison).map(|o| o.is_site());
    let mut sites = 0;
    while garrison(&t) != Some(false) {
        assert!(t.sim().tick() < 2000, "the Garrison built");
        t.step();
        if garrison(&t) == Some(true) {
            sites += 1;
            assert!(hidden(&t, 2), "tick {}: hidden while a site", t.sim().tick());
        }
    }
    assert!(sites > 0, "a site first");
    assert!(seen(&t, 2), "revealed once complete");
}
