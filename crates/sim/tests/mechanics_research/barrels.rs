//! Reinforced Barrels (`factions/gdo/structures/advanced_mechanics.md > Research > Reinforced Barrels`): the Range of
//! the Peacekeeper, the Twister's machine gun and the deployed Artillery Rig, longer from the tick it completes, for
//! units already on the map; the acquisition reach with it (`systems/controls/behaviors.md > Acquisition reach`); the
//! Rig's MinRange as it was.

use super::*;

const BARRELS: Tech = Tech::ReinforcedBarrels;

/// Where each shooter stands, facing east, its target east of it.
const SHOOTER_AT: Vec2 = Vec2::new(400.0, 1200.0);

/// The ticks a shooter has to land a hit.
const WITHIN: Tick = 600;

/// The centre `gap` grid units east of the shooter's centre to a `target` kind's edge, both facing east
/// (`systems/combat.md > Range Measurement`: the shooter's own size adds nothing to its reach).
fn east_of_shooter(target: ObjectKind, gap: f32) -> Vec2 {
    let half = |kind: ObjectKind| kind.def().half_extents().expect("a unit").x;
    Vec2::new(SHOOTER_AT.x + gap * sc_sim::SU_PER_GU + half(target), SHOOTER_AT.y)
}

/// A `shooter` of player 1's, then, with Reinforced Barrels granted after it is on the map if `researched`, a `target`
/// of player 2's `gap` grid units from the shooter's centre to its edge, a Field Engineer of player 1's beside the
/// target so that player 1 sees it: the shooter is ordered to attack the target. Whether a hit lands within [`WITHIN`]
/// ticks with the shooter never having moved.
fn hits_from_where_it_stands(shooter: ObjectKind, target: ObjectKind, gap: f32, researched: bool) -> bool {
    let mut t = started(gdo());
    let shooter_id = spawn(&mut t, shooter, P1, SpawnAt::Point(SHOOTER_AT));
    if researched {
        let now = t.sim().tick() + 1;
        t.grant_at(now, P1, BARRELS);
        run_checked(&mut t, now);
        assert_eq!(techs(&t), [BARRELS]);
    }
    let at = east_of_shooter(target, gap);
    let target_id = spawn(&mut t, target, P2, SpawnAt::Point(at));
    spawn(
        &mut t,
        ObjectKind::FieldEngineer,
        P1,
        SpawnAt::Point(Vec2::new(at.x, at.y + 64.0)),
    );
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[shooter_id], sc_sim::OrderKind::Attack(target_id), false);
    run_checked(&mut t, now);
    while hits_on(&t, target_id).is_empty() {
        if t.sim().tick() >= now + WITHIN || t.sim().object(shooter_id).expect("the shooter").pos != SHOOTER_AT {
            return false;
        }
        step_checked(&mut t);
    }
    t.sim().object(shooter_id).expect("the shooter").pos == SHOOTER_AT
}

/// A Peacekeeper (Range 3, 4 with the research) and a target 3.5 grid units off: it hits from where it stands only
/// with Reinforced Barrels.
#[test]
fn a_researched_peacekeeper_hits_a_target_3_5_gu_off_without_moving() {
    let (shooter, target) = (ObjectKind::Peacekeeper, ObjectKind::FieldEngineer);
    assert!(
        !hits_from_where_it_stands(shooter, target, 3.5, false),
        "out of Range 3"
    );
    assert!(hits_from_where_it_stands(shooter, target, 3.5, true), "within Range 4");
}

/// A Twister's machine gun (Range 6, 8 with the research) and a Sparrow 7 grid units off: it hits from where it stands
/// only with Reinforced Barrels.
#[test]
fn a_researched_twister_hits_a_sparrow_7_gu_off_without_moving() {
    let (shooter, target) = (ObjectKind::Twister, ObjectKind::Sparrow);
    assert!(
        !hits_from_where_it_stands(shooter, target, 7.0, false),
        "out of Range 6"
    );
    assert!(hits_from_where_it_stands(shooter, target, 7.0, true), "within Range 8");
}

/// A deployed Artillery Rig (Range 12, 14 with the research) and a target 13 grid units off: it hits only with
/// Reinforced Barrels.
#[test]
fn a_researched_deployed_artillery_rig_hits_a_target_13_gu_off() {
    let (shooter, target) = (ObjectKind::ArtilleryRigDeployed, ObjectKind::FieldEngineer);
    assert!(
        !hits_from_where_it_stands(shooter, target, 13.0, false),
        "out of Range 12"
    );
    assert!(
        hits_from_where_it_stands(shooter, target, 13.0, true),
        "within Range 14"
    );
}

/// The deployed Rig's MinRange (3) stays as it was with Reinforced Barrels: a target 2.5 grid units off is never hit,
/// one 3.5 off is.
#[test]
fn reinforced_barrels_leave_the_rigs_min_range() {
    let (shooter, target) = (ObjectKind::ArtilleryRigDeployed, ObjectKind::FieldEngineer);
    assert!(
        !hits_from_where_it_stands(shooter, target, 2.5, true),
        "within MinRange 3"
    );
    assert!(hits_from_where_it_stands(shooter, target, 3.5, true), "past MinRange 3");
}

/// Auto-targeting on: an idle deployed Artillery Rig of player 1's (SightRange 6, Range 12, 14 with Reinforced Barrels:
/// its Range sets its acquisition reach, which the research widens; a Peacekeeper's reach is its sight less 1, past its
/// Range with or without the research) and a Field Engineer of player 2's whose edge is 832 su (13 grid units) from the
/// Rig's centre, past its acquisition reach of 768 su (the larger of its sight less 1 and its Range, 12 grid units) and
/// within the 896 su it reaches with Reinforced Barrels. It hits the target by itself only with the research, from
/// where it stands.
#[test]
fn a_researched_idle_rig_acquires_a_target_832_su_off() {
    for researched in [false, true] {
        let mut t = gdo().start();
        t.debug_at(1, resources(BANK, 10));
        run_checked(&mut t, 1);
        let rig = spawn(&mut t, ObjectKind::ArtilleryRigDeployed, P1, SpawnAt::Point(SHOOTER_AT));
        if researched {
            let now = t.sim().tick() + 1;
            t.grant_at(now, P1, BARRELS);
            run_checked(&mut t, now);
        }
        let half = ObjectKind::FieldEngineer.def().half_extents().expect("a unit").x;
        let at = Vec2::new(SHOOTER_AT.x + 832.0 + half, SHOOTER_AT.y);
        let target = spawn(&mut t, ObjectKind::FieldEngineer, P2, SpawnAt::Point(at));
        // Holding position: an idle Field Engineer would otherwise wander about.
        let now = t.sim().tick() + 1;
        t.order_at(now, P2, &[target], sc_sim::OrderKind::Hold, false);
        run_checked(&mut t, now);
        spawn(
            &mut t,
            ObjectKind::FieldEngineer,
            P1,
            SpawnAt::Point(Vec2::new(at.x, at.y + 64.0)),
        );
        run_for(&mut t, 200);
        assert_eq!(
            !hits_on(&t, target).is_empty(),
            researched,
            "researched: {researched}, hits: {:?}",
            hits_on(&t, target)
        );
        assert_eq!(t.sim().object(rig).expect("the Rig").pos, SHOOTER_AT);
    }
}
