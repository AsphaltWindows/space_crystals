mod armory;
mod garrison;
mod junkyard;

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, PlayerId,
    ProductionCommand, SpawnAt, Target, TilePos, TunnelCommand, Vec2,
};

use super::*;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BARRACKS: ObjectId = ObjectId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper;

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn production(command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![BARRACKS],
        command,
    }
}

/// The activity lines of player 1's structure `id`, as player 1 sees the world.
fn lines_of(sim: &Sim, id: ObjectId) -> Vec<String> {
    lines(sim, &Sight::new(sim, P1, true), sim.object(id).unwrap())
}

/// The Barracks' activity lines.
fn shown(sim: &Sim) -> Vec<String> {
    lines_of(sim, BARRACKS)
}

/// `core/entities.md > Object Type > InfoPanel`: a selected own Barracks that is producing shows its name, HP,
/// progress, queue length and rally point. Player 1's Deployment Center (1) and Barracks (2, at full power) with a
/// Generator (3) flush against its exit side, so the first Peacekeeper stays in the doorway and the second waits inside
/// at 100%; player 2's Peacekeeper (4) in sight.
#[test]
fn a_barracks_shows_its_unit_queue_and_rally_point() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(1, 1))
        .spawn(ObjectKind::Barracks, Some(P1), tile(8, 4))
        .spawn(ObjectKind::Generator, Some(P1), tile(11, 4))
        .spawn(PK, Some(P2), SpawnAt::Point(Vec2::new(600.0, 520.0)))
        .start();
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "idle, without a rally point");
    t.debug_at(1, DebugCommand::SetAutoTargeting { on: false });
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
    for _ in 0..3 {
        t.at(2, P1, production(ProductionCommand::Train(PK)));
    }
    t.run_until(113);
    assert_eq!(shown(t.sim()), ["Training Peacekeeper: 50%", "Queue: 3 / 20"]);
    t.at(
        114,
        P1,
        production(ProductionCommand::SetRally(Target::Point(Vec2::new(900.0, 320.0)))),
    );
    t.run_until(114);
    assert_eq!(
        shown(t.sim()),
        ["Training Peacekeeper: 50%", "Queue: 3 / 20", "Rally point: ground"]
    );
    t.at(
        115,
        P1,
        production(ProductionCommand::SetRally(Target::Object(ObjectId(4)))),
    );
    t.run_until(115);
    assert_eq!(shown(t.sim())[2], "Rally point: Peacekeeper (enemy)");
    t.at(
        116,
        P1,
        production(ProductionCommand::SetRally(Target::Object(ObjectId(1)))),
    );
    t.run_until(460);
    let status = t.sim().production_status(BARRACKS).unwrap();
    assert!(status.waiting, "the first one blocks the doorway");
    assert_eq!(
        shown(t.sim()),
        [
            "Training Peacekeeper: 100%",
            "Queue: 2 / 20",
            "Rally point: Deployment Center"
        ]
    );
    // The building itself clears the rally point.
    t.at(
        461,
        P1,
        production(ProductionCommand::SetRally(Target::Object(BARRACKS))),
    );
    t.run_until(461);
    assert_eq!(shown(t.sim()), ["Training Peacekeeper: 100%", "Queue: 2 / 20"]);
    let generator = ObjectId(3);
    assert_eq!(
        lines_of(t.sim(), generator),
        Vec::<String>::new(),
        "it produces nothing"
    );
}

/// A Barracks whose Peacekeeper waits at 0% for Unit Control says so under the unit, until it starts.
/// Player 1's Deployment Center (1) and Barracks (2) with 200 Peacekeepers (3 to 202), the cap, far off;
/// one of them removed gives the room, two frames later at 224 frames to train (the first one is 1% done then).
#[test]
fn a_waiting_barracks_says_what_it_waits_for() {
    let mut builder = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(1, 1))
        .spawn(ObjectKind::Barracks, Some(P1), tile(8, 4));
    for i in 0..200 {
        let at = Vec2::new(1000.0 + 30.0 * (i % 20) as f32, 80.0 + 30.0 * (i / 20) as f32);
        builder = builder.spawn(PK, Some(P1), SpawnAt::Point(at));
    }
    let mut t = builder.start();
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
    t.at(2, P1, production(ProductionCommand::Train(PK)));
    t.at(2, P1, production(ProductionCommand::Train(PK)));
    t.run_until(10);
    assert_eq!(
        shown(t.sim()),
        ["Training Peacekeeper: 0%", "Waiting for Unit Control", "Queue: 2 / 20"]
    );
    t.debug_at(12, DebugCommand::Remove { id: ObjectId(3) });
    t.run_until(15);
    assert_eq!(shown(t.sim()), ["Training Peacekeeper: 1%", "Queue: 2 / 20"]);
}

/// An own constructor shows its construction and its progress, then the building ready to place. Player
/// 1's Deployment Center (1) constructs a Generator (480 frames at full power: its own +30 power covers
/// it), which is ready after 480 frames.
#[test]
fn a_constructor_shows_its_construction_then_its_ready_building() {
    let dc = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(1, 1))
        .start();
    let shown = |sim: &Sim| lines_of(sim, dc);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "idle");
    t.at(
        1,
        P1,
        Command::Construction {
            objects: vec![dc],
            command: ConstructionCommand::Construct(ObjectKind::Generator),
        },
    );
    t.run_until(1);
    assert_eq!(shown(t.sim()), ["Constructing Generator: 0%"]);
    t.run_until(241);
    assert_eq!(shown(t.sim()), ["Constructing Generator: 50%"]);
    t.run_until(800);
    assert_eq!(shown(t.sim()), ["Generator ready to place"]);
}

/// A Beacon warping in a building shows the building and the Warp In's progress
/// (`factions/colonists/economy.md > Warp In > HP/Shields Interpolation`) in whole percent rounded down,
/// and nothing else (functions start at completion); cancelled, a Beacon again, it shows nothing. Player
/// 1's Beacon (1) warps in a Robo Portal (4 × 4 tiles centred on it, WarpInTime 1280 frames) ordered in
/// tick 1: at the end of tick 576, 576 frames are done, 45%.
#[test]
fn a_warp_in_shows_its_building_and_its_progress() {
    let beacon = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .spawn(ObjectKind::Beacon, Some(P1), tile(8, 6))
        .start();
    let shown = |sim: &Sim| lines_of(sim, beacon);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "a Beacon has nothing to show");
    let construction = |command| Command::Construction {
        objects: vec![beacon],
        command,
    };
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
    let warp_in = ConstructionCommand::WarpIn {
        kind: ObjectKind::RoboPortal,
        orientation: Default::default(),
    };
    t.at(1, P1, construction(warp_in));
    t.run_until(1);
    assert_eq!(shown(t.sim()), ["Warping in: Robo Portal 0%"]);
    t.run_until(576);
    assert_eq!(shown(t.sim()), ["Warping in: Robo Portal 45%"]);
    t.at(577, P1, construction(ConstructionCommand::CancelTransform));
    t.run_until(577);
    assert_eq!(t.sim().object(beacon).unwrap().kind, ObjectKind::Beacon);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "a Beacon again");
}

/// `factions/syndicate/tunnel_menus.md > Expansions under construction`. Player 1's Tunnel (1) builds a
/// Hideout (800 frames) in its area from tick 1: its line names the expansion and its site's progress, a
/// quarter after 200 frames, until the Tunnel's X cancels it.
#[test]
fn a_tunnel_shows_the_expansion_it_builds_and_its_progress() {
    let tunnel = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), tile(8, 6))
        .start();
    let shown = |sim: &Sim| lines_of(sim, tunnel);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "no operation");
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
    let command = |command| Command::Tunnel { tunnel, command };
    let expand = TunnelCommand::Expand {
        kind: ObjectKind::Hideout,
        origin: TilePos::new(6, 4),
        orientation: BuildingOrientation::default(),
    };
    t.at(1, P1, command(expand));
    t.run_until(1);
    assert_eq!(shown(t.sim()), ["Building Hideout: 0%"]);
    t.run_until(201);
    assert_eq!(shown(t.sim()), ["Building Hideout: 25%"]);
    t.at(202, P1, command(TunnelCommand::Cancel));
    t.run_until(202);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "cancelled");
}

/// Placeholder wording: Player 1's Tunnel (1) upgrades to Tier 2 (960 frames) from tick 1; its line
/// names the tier and the progress, a quarter after 240 frames, until the Tunnel's X cancels it.
#[test]
fn a_tunnel_shows_the_tier_it_upgrades_to_and_its_progress() {
    let tunnel = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), tile(10, 6))
        .start();
    let shown = |sim: &Sim| lines_of(sim, tunnel);
    let supplies = DebugCommand::SetResources {
        player: P1,
        crystals: 0,
        supplies: 10,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, supplies);
    let command = |command| Command::Tunnel { tunnel, command };
    t.at(1, P1, command(TunnelCommand::Upgrade));
    t.run_until(1);
    assert_eq!(shown(t.sim()), ["Upgrading to Tier 2: 0%"]);
    t.run_until(241);
    assert_eq!(shown(t.sim()), ["Upgrading to Tier 2: 25%"]);
    t.at(242, P1, command(TunnelCommand::Cancel));
    t.run_until(242);
    assert_eq!(shown(t.sim()), Vec::<String>::new(), "cancelled");
}

/// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > Rally point`: player 1's Tunnel (1) shows its
/// rally point as a producer does, none at first, and nothing once a rally point on the Tunnel itself clears it.
#[test]
fn a_tunnel_shows_its_rally_point() {
    let tunnel = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), tile(8, 6))
        .start();
    assert_eq!(lines_of(t.sim(), tunnel), Vec::<String>::new(), "none at first");
    let rally = |target| Command::Production {
        objects: vec![tunnel],
        command: ProductionCommand::SetRally(target),
    };
    t.at(1, P1, rally(Target::Point(Vec2::new(1200.0, 400.0))));
    t.run_until(1);
    assert_eq!(lines_of(t.sim(), tunnel), ["Rally point: ground"]);
    t.at(2, P1, rally(Target::Object(tunnel)));
    t.run_until(2);
    assert_eq!(lines_of(t.sim(), tunnel), Vec::<String>::new(), "cleared");
}

/// Placeholder wording; `factions/cults/structures/recruitment_hall.md > RecruitmentHallInstanceState`:
/// player 1's Recruitment Hall in the map's top right corner, its side B open, claims the 49 tiles of its area on the
/// map, so 49% and a capacity of 9.8, 9 (the part of its area beyond the map edge yields no Recruitable tiles, but
/// Effectiveness still divides by the full 100, and capacity is rounded down). From its first step its Recruit is in
/// production at 49 tiles a frame, and counts; out at 784 frames (384 × 100 / 49, rounded up), when its next Recruit
/// starts at once: the Hall's usage is 2. No queue line: a Hall has none to fill.
#[test]
fn a_recruitment_hall_shows_its_effectiveness_unit_control_and_recruit() {
    let hall = ObjectId(1);
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(P1, Faction::Cults)
        .spawn(ObjectKind::RecruitmentHall, Some(P1), tile(20, 0))
        .start();
    let shown = |sim: &Sim| lines_of(sim, hall);
    assert_eq!(
        shown(t.sim()),
        ["Effectiveness: 49% (49/100 tiles)", "Unit Control: 0 / 9"]
    );
    t.run_until(392);
    assert_eq!(
        shown(t.sim()),
        [
            "Effectiveness: 49% (49/100 tiles)",
            "Unit Control: 1 / 9",
            "Recruiting Recruit: 50%"
        ]
    );
    let rally = ProductionCommand::SetRally(Target::Point(Vec2::new(900.0, 900.0)));
    t.at(
        393,
        P1,
        Command::Production {
            objects: vec![hall],
            command: rally,
        },
    );
    t.run_until(784);
    assert_eq!(
        shown(t.sim()),
        [
            "Effectiveness: 49% (49/100 tiles)",
            "Unit Control: 2 / 9",
            "Recruiting Recruit: 0%",
            "Rally point: ground"
        ]
    );
}
