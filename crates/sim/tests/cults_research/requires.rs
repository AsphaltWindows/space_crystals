//! `factions/cults/structures/gunworks.md > Level requirements`: Level 2 needs a Junkyard and Level 3 a Grease Pit, as
//! well as the level before, checked at queue.

use super::*;

/// Level 2 is refused (`Reject::Requires`) with Level 1 done and no Junkyard, and accepted once one is finished;
/// Level 3 likewise with Level 2 done and a Grease Pit.
#[test]
fn level_2_needs_a_junkyard_and_level_3_a_grease_pit() {
    let mut t = started(base());
    assert_eq!(validate(&t, research(&[G1], GT1)), Ok(()));
    assert_eq!(
        validate(&t, research(&[G1], GT2)),
        Err(Reject::RequiresTech(GT1)),
        "the level before"
    );
    t.grant_at(t.sim().tick() + 1, P1, GT1);
    run_for(&mut t, 1);
    assert_eq!(
        validate(&t, research(&[G1], GT2)),
        Err(Reject::Requires(ObjectKind::Junkyard))
    );
    spawn(&mut t, ObjectKind::Junkyard, P1, tile(20, 4));
    assert_eq!(validate(&t, research(&[G1], GT2)), Ok(()));

    t.grant_at(t.sim().tick() + 1, P1, GT2);
    run_for(&mut t, 1);
    assert_eq!(
        validate(&t, research(&[G1], GT3)),
        Err(Reject::Requires(ObjectKind::GreasePit))
    );
    spawn(&mut t, ObjectKind::GreasePit, P1, tile(20, 12));
    assert_eq!(validate(&t, research(&[G1], GT3)), Ok(()));
}
