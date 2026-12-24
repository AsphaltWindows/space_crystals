//! A target scan's acquisition reach (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`,
//! [`Acquisition`]): one radius per unit type, from the unit's centre to the nearest point of the target's shape, the
//! larger of its SightRange less 1 grid unit and its weapon's Range (from the centre, whatever its width); and the
//! idle unit's target dropped once it leaves that reach or is no longer seen.

use glam::Vec2;

use crate::combat::weapons_of;
use crate::command::DebugCommand;
use crate::defs::ObjectKind;
use crate::elevation::Elevation;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::OrderKind;
use crate::orders::world::scan::Acquisition;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{SU_PER_GU, TilePos};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const SCANNER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);
const SPOTTER: ObjectId = ObjectId(3);
const LOW: Elevation = Elevation::Level(0);
const HIGH: Elevation = Elevation::Level(1);

/// 16 × 10 open tiles, level 0.
fn flat() -> String {
    "................\n".repeat(10)
}

/// 24 × 10 open tiles, level 0: room for a Hand of Heaven's Range.
fn wide() -> String {
    "........................\n".repeat(10)
}

/// [`flat`], but level 1 west of x = 448 su; tile 7 ramps down to level 0 eastwards, level 0 from x = 512 on.
fn plateau() -> String {
    format!("{}\n{}", flat(), "11111111000000000\n".repeat(11))
}

/// On `map`, player 1's idle `scanner` at `at`, player 2's `target` at `spawn`, on Hold, and, if `spotter` is given,
/// player 1's Shadebringer (no weapon) there, which sees the target from the start: the game after the first scans.
fn scanned(
    map: &str,
    scanner: ObjectKind,
    at: Vec2,
    target: ObjectKind,
    spawn: SpawnAt,
    spotter: Option<Vec2>,
) -> TestSim {
    let mut builder = ScenarioBuilder::new(map)
        .spawn(scanner, Some(P1), SpawnAt::Point(at))
        .spawn(target, Some(P2), spawn);
    if let Some(spotter) = spotter {
        builder = builder.spawn(ObjectKind::Shadebringer, Some(P1), SpawnAt::Point(spotter));
    }
    let mut t = builder.start();
    if target.def().unit.is_some() {
        t.order_at(1, P2, &[TARGET], OrderKind::Hold, false);
    }
    t.run_until(3);
    if spotter.is_some() {
        assert!(
            t.sim().is_visible(P1, t.sim().object(TARGET).unwrap()),
            "the spotter sees it"
        );
    }
    t
}

/// Whether the scanner's auto-targeting holds the target (its base's engagement, not a turret's lock).
fn holds(t: &TestSim) -> bool {
    t.sim().object(SCANNER).unwrap().attack.as_ref().unwrap().target == Some(TARGET)
}

/// Whether the scanner has fired: a shot, a projectile or a blast of its own.
fn fired(t: &TestSim) -> bool {
    t.events().iter().any(|(_, event)| match *event {
        SimEvent::Attacked { attacker, .. } => attacker == SCANNER,
        SimEvent::ProjectileLaunched { shooter, .. } => shooter == SCANNER,
        SimEvent::Blast { attacker, .. } => attacker == Some(SCANNER),
        _ => false,
    })
}

/// Asserts that `scanner` on `map`, its centre `d` su west of `edge` (the point of the target's west edge on its
/// row), takes the target exactly while `d` is at most `reach`, the boundary included: swept 1 su at a time across it.
/// If `spotted`, a Shadebringer on tile (14, 7), south-east of the target, sees it.
fn takes_from_its_reach(
    map: &str,
    scanner: ObjectKind,
    reach: f32,
    edge: Vec2,
    target: ObjectKind,
    spawn: SpawnAt,
    spotted: bool,
) {
    let spotter = spotted.then(|| TilePos::new(14, 7).center());
    for d in (0..=40).map(|i| reach - 20.0 + i as f32) {
        let t = scanned(map, scanner, edge - Vec2::new(d, 0.0), target, spawn, spotter);
        assert_eq!(
            holds(&t),
            d <= reach,
            "{scanner:?} on {target:?}, its centre {d} su off its edge"
        );
    }
}

/// Player 2's Peacekeeper (24 su wide) whose west edge runs through `edge`: its spawn.
fn peacekeeper_off(edge: Vec2) -> SpawnAt {
    SpawnAt::Point(edge + Vec2::new(ObjectKind::Peacekeeper.def().half_extents().unwrap().x, 0.0))
}

/// The radius of a unit of `kind` from `source` against a target on `target`, space units.
fn radius(kind: ObjectKind, source: Elevation, target: Elevation) -> f32 {
    Acquisition::of(kind, weapons_of(kind).cycling().unwrap()).radius(source, target)
}

/// The radius, part by part: the Guard's sight part (7 − 1 grid units, over its Range 4); the Militant's (7 − 1, over
/// its Range 3); the Gunner's (7 − 1, over its Range 5); the Rocketman's Range (7, over 7 − 1); the deployed Artillery
/// Rig's Range, 12 grid units, whatever its width: the weapon part is the Range alone, from the centre. The
/// ElevationModifier (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, Acquisition reach):
/// from high ground the Guard's sight part is 7 grid units, from low ground
/// 5; the Rocketman's ranged weapon part takes it too.
#[test]
fn the_radius_is_the_larger_part_from_the_units_centre() {
    let gu = |n: f32| n * SU_PER_GU;
    assert_eq!(radius(ObjectKind::Guard, LOW, LOW), gu(6.0));
    assert_eq!(radius(ObjectKind::Militant, LOW, LOW), gu(6.0));
    assert_eq!(radius(ObjectKind::Gunner, LOW, LOW), gu(6.0));
    assert_eq!(radius(ObjectKind::Rocketman, LOW, LOW), gu(7.0));
    assert_eq!(radius(ObjectKind::ArtilleryRigDeployed, LOW, LOW), gu(12.0));
    assert_eq!(radius(ObjectKind::Guard, HIGH, LOW), gu(7.0));
    assert_eq!(radius(ObjectKind::Guard, LOW, HIGH), gu(5.0));
    assert_eq!(radius(ObjectKind::Rocketman, HIGH, LOW), gu(8.0));
}

/// The weapon part reads the Range of the attrs it is given, the attack's current effective Range
/// (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, Acquisition reach), so a range bonus
/// moves it: a Gunner 2 grid units more reaches 7, its weapon part past its sight part of 7 − 1; a Militant 2 more
/// (Range 5) still reaches its sight part.
#[test]
fn a_range_bonus_moves_the_weapon_part() {
    let gu = |n: f32| n * SU_PER_GU;
    let raised = |kind: ObjectKind, bonus: f32| {
        let mut attrs = *weapons_of(kind).cycling().unwrap();
        attrs.range += bonus;
        Acquisition::of(kind, &attrs).radius(LOW, LOW)
    };
    assert_eq!(raised(ObjectKind::Gunner, 2.0), gu(7.0));
    assert_eq!(raised(ObjectKind::Militant, 2.0), gu(6.0));
}

/// A lone Guard (36 su wide; SightRange 7, Range 4) and a Peacekeeper whose west edge runs through the sight point of
/// tile (11, 3), which the Guard's own eye sees from 7 grid units: taken from 6 grid units off its edge, and no
/// farther.
#[test]
fn a_lone_guard_takes_a_target_from_its_sight_less_1_gu_off_the_targets_edge() {
    let edge = TilePos::new(11, 3).center();
    let target = ObjectKind::Peacekeeper;
    takes_from_its_reach(
        &flat(),
        ObjectKind::Guard,
        6.0 * SU_PER_GU,
        edge,
        target,
        peacekeeper_off(edge),
        false,
    );
}

/// A Rocketman (Range = Sight = 7: the infantry's one Range beyond its sight less 1) acquires a spotted enemy whose
/// edge is 7 grid units from its centre (its Range, beyond its own sight less 1), and not one just beyond.
#[test]
fn a_rocketman_acquires_a_spotted_enemy_at_its_range_from_its_centre() {
    let edge = TilePos::new(11, 3).center();
    let reach = 7.0 * SU_PER_GU;
    let target = ObjectKind::Peacekeeper;
    takes_from_its_reach(
        &flat(),
        ObjectKind::Rocketman,
        reach,
        edge,
        target,
        peacekeeper_off(edge),
        true,
    );
}

/// The deployed Artillery Rig, 184 su long and 120 wide, facing east,
/// takes a spotted enemy dead ahead from 12 grid units off its edge, its Range from the centre whatever its width, and
/// no farther; from there it hits it without moving.
#[test]
fn a_wide_vehicle_s_weapon_part_is_its_range_alone() {
    let edge = TilePos::new(16, 3).center();
    let reach = 12.0 * SU_PER_GU;
    let rig = ObjectKind::ArtilleryRigDeployed;
    takes_from_its_reach(
        &wide(),
        rig,
        reach,
        edge,
        ObjectKind::Peacekeeper,
        peacekeeper_off(edge),
        true,
    );
}

/// A Deployment Center on tiles (10, 2) to (13, 5), spotted: taken from 6 grid units off its west edge, x 640.
#[test]
fn a_structure_is_taken_from_the_reach_off_its_edge() {
    let edge = TilePos::new(10, 3).corner() + Vec2::new(0.0, SU_PER_GU / 2.0);
    let spawn = SpawnAt::Tile(TilePos::new(10, 2));
    takes_from_its_reach(
        &flat(),
        ObjectKind::Guard,
        6.0 * SU_PER_GU,
        edge,
        ObjectKind::DeploymentCenter,
        spawn,
        true,
    );
}

/// The ElevationModifier (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, Acquisition
/// reach): the Guard on level 1, the Peacekeeper below on level 0, takes it from
/// 8 − 1 grid units off its edge, 1 grid unit farther than on flat ground. The Peacekeeper's west edge runs through
/// tile (12, 3)'s centre: the Guard, which sets off toward it on taking it, still stands on level 1 at the scan of tick
/// 3 after its first two strides, 16 su (`systems/units.md > StrideMovement`); from tile (13, 3) they would take it
/// onto the ramp, where it lets go.
#[test]
fn high_ground_grows_the_sight_part() {
    let edge = TilePos::new(12, 3).center();
    let target = ObjectKind::Peacekeeper;
    takes_from_its_reach(
        &plateau(),
        ObjectKind::Guard,
        7.0 * SU_PER_GU,
        edge,
        target,
        peacekeeper_off(edge),
        false,
    );
}

/// A Gunner just behind a line of Peacekeepers on Hold fires on an enemy of the
/// second row, out of the line's Range, spotted by the line, within the Gunner's Range (from its centre, 2 su inside
/// it) but beyond its SightRange less 1 grid unit and its own sight.
#[test]
fn a_gunner_behind_a_firing_line_fires_on_the_second_row() {
    let at = TilePos::new(3, 3).center();
    let edge = at + Vec2::new(5.0 * SU_PER_GU - 2.0, 0.0);
    let mut builder = ScenarioBuilder::new(&flat())
        .spawn(ObjectKind::Gunner, Some(P1), SpawnAt::Point(at))
        .spawn(ObjectKind::Peacekeeper, Some(P2), peacekeeper_off(edge));
    for dy in [-48.0, 0.0, 48.0] {
        let line = at + Vec2::new(32.0, dy);
        builder = builder.spawn(ObjectKind::Peacekeeper, Some(P1), SpawnAt::Point(line));
    }
    let mut t = builder.start();
    t.order_at(1, P2, &[TARGET], OrderKind::Hold, false);
    t.order_at(1, P1, &[ObjectId(3), ObjectId(4), ObjectId(5)], OrderKind::Hold, false);
    t.run_until(3);
    assert!(holds(&t), "acquired");
    t.run_until(80);
    assert!(fired(&t), "it fires");
    assert!(
        t.sim().object(SCANNER).unwrap().pos.distance(at) < 1.0,
        "from where it stands"
    );
}

/// An idle deployed Artillery Rig (SightRange 6, Range 12) acquires and fires on
/// an enemy 12 grid units off, beyond its own sight, that a Shadebringer spots.
#[test]
fn an_idle_artillery_rig_fires_on_an_enemy_another_spots_within_its_range() {
    let at = TilePos::new(1, 3).center();
    let edge = at + Vec2::new(12.0 * SU_PER_GU, 0.0);
    let spotter = edge + Vec2::new(0.0, 2.0 * SU_PER_GU);
    let rig = ObjectKind::ArtilleryRigDeployed;
    let mut t = scanned(
        &flat(),
        rig,
        at,
        ObjectKind::Peacekeeper,
        peacekeeper_off(edge),
        Some(spotter),
    );
    assert!(holds(&t), "acquired");
    t.run_until(120);
    assert!(fired(&t), "it fires");
}

/// An idle Hand of Heaven (64 su long and 40 wide; SightRange 7, Range 14) and an enemy that a Shadebringer beside it
/// spots: the weapon part is the Range alone (`systems/controls/behaviors.md > Acquisition reach`), so the Hand of
/// Heaven ignores the enemy whose edge lies 2 su beyond its Range from its centre, and stays where it stands; 2 su
/// inside, it takes it and fires on it without moving.
#[test]
fn an_idle_artillery_piece_takes_only_what_it_can_hit_from_where_it_stands() {
    let at = TilePos::new(1, 3).center();
    for (inside, takes) in [(-2.0, false), (2.0, true)] {
        let edge = at + Vec2::new(14.0 * SU_PER_GU - inside, 0.0);
        let spotter = edge + Vec2::new(0.0, 2.0 * SU_PER_GU);
        let mut t = scanned(
            &wide(),
            ObjectKind::HandOfHeaven,
            at,
            ObjectKind::Peacekeeper,
            peacekeeper_off(edge),
            Some(spotter),
        );
        assert_eq!(holds(&t), takes, "its edge {inside} su inside the Range");
        t.run_until(120);
        assert_eq!(fired(&t), takes, "its edge {inside} su inside the Range");
        assert_eq!(
            t.sim().object(SCANNER).unwrap().pos,
            at,
            "its edge {inside} su inside the Range: where it stands"
        );
    }
}

/// Dropping a target: a Guard holding a Peacekeeper 200 su off lets go of it once it stands 420
/// su off, beyond the reach (6 grid units) though the Guard's owner still sees it, and takes nothing else.
#[test]
fn an_idle_unit_drops_a_target_that_leaves_its_reach() {
    let at = TilePos::new(3, 3).center();
    let near = at + Vec2::new(200.0, 0.0);
    let spotter = at + Vec2::new(8.0 * SU_PER_GU, 0.0);
    let mut t = scanned(
        &flat(),
        ObjectKind::Guard,
        at,
        ObjectKind::Peacekeeper,
        peacekeeper_off(near),
        Some(spotter),
    );
    assert!(holds(&t), "acquired");
    let far = match peacekeeper_off(at + Vec2::new(420.0, 0.0)) {
        SpawnAt::Point(p) => p,
        _ => unreachable!(),
    };
    t.debug_at(4, DebugCommand::SetPosition { id: TARGET, pos: far });
    t.run_until(6);
    assert!(t.sim().is_visible(P1, t.sim().object(TARGET).unwrap()), "still seen");
    assert_eq!(
        t.sim().object(SCANNER).unwrap().attack.as_ref().unwrap().target,
        None,
        "let go"
    );
}

/// Dropping a target: the deployed Artillery Rig of
/// [`an_idle_artillery_rig_fires_on_an_enemy_another_spots_within_its_range`] lets go of its target once the
/// Shadebringer that spotted it, 5.5 grid units north of it (beyond the Peacekeeper's Range, so that no shot of the
/// Peacekeeper's reveals it), is gone and the vision of the player has caught up, though it lies within the reach.
#[test]
fn an_idle_unit_drops_a_target_no_longer_seen() {
    let at = TilePos::new(1, 3).center();
    let edge = at + Vec2::new(12.0 * SU_PER_GU, 0.0);
    let spotter = edge + Vec2::new(12.0, 5.5 * SU_PER_GU);
    let rig = ObjectKind::ArtilleryRigDeployed;
    let mut t = scanned(
        &flat(),
        rig,
        at,
        ObjectKind::Peacekeeper,
        peacekeeper_off(edge),
        Some(spotter),
    );
    assert!(holds(&t), "acquired");
    t.debug_at(4, DebugCommand::Remove { id: SPOTTER });
    t.run_until(40);
    assert!(
        !t.sim().is_visible(P1, t.sim().object(TARGET).unwrap()),
        "no longer seen"
    );
    assert_eq!(
        t.sim().object(SCANNER).unwrap().attack.as_ref().unwrap().target,
        None,
        "let go"
    );
}
