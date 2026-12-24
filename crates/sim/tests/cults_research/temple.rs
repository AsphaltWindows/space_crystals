//! The Temple's one-offs (`factions/cults/structures/temple.md > Research (one-offs)`): Fervor raises the energy
//! pools of the Disciple, the Prayer-mobile and the Shrine by 50; Empowerment needs a finished Shrine as it is queued.

use super::*;
use sc_sim::energy::{self, ONE};

const TEMPLE: ObjectKind = ObjectKind::Temple;
const SHRINE: ObjectKind = ObjectKind::Shrine;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
const MOBILE: ObjectKind = ObjectKind::PrayerMobile;
const FERVOR: Tech = Tech::Fervor;
const TEMPLE_ID: ObjectId = ObjectId(1);

/// [`base`]'s map with player 1's Temple (1).
fn temple() -> ScenarioBuilder {
    cults(&flat(30, 22))
        .spawn(TEMPLE, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
}

fn pool(t: &TestSim, id: ObjectId) -> (u32, u32) {
    let o = t.sim().object(id).expect("the unit");
    (o.energy.expect("a pool"), energy::max_of(o).expect("a pool"))
}

fn point(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(x, y).center())
}

/// Fervor and Empowerment are one-offs for 150 Space Crystals in 1920 frames, on the Temple's panel after its six;
/// Empowerment needs a Shrine, Fervor nothing beyond the Temple.
#[test]
fn the_temple_one_offs_follow_the_design() {
    for tech in [FERVOR, Tech::Empowerment] {
        let def = tech.def();
        assert_eq!((def.line, def.level), (None, 0), "{tech:?}: a one-off");
        assert_eq!((def.cost, def.supplies, def.frames), (150, 0, 1920), "{tech:?}");
        assert_eq!(def.requires, None, "{tech:?}");
    }
    assert_eq!(FERVOR.def().requires_structures, &[][..]);
    assert_eq!(Tech::Empowerment.def().requires_structures, &[SHRINE][..]);
    let research = TEMPLE
        .def()
        .structure
        .as_ref()
        .and_then(|s| s.research)
        .expect("it researches");
    assert_eq!(&research.techs[6..], &[FERVOR, Tech::Empowerment][..]);
}

/// A Disciple and a Prayer-mobile at their start, of 200 room, read 250 room when Fervor completes and regenerate to
/// 250; one made after
/// it starts at its def's start with 250 room; another player's keep 200.
#[test]
fn fervor_gives_the_disciple_and_the_prayer_mobile_50_more_energy() {
    let mut t = started(temple());
    let disciple = spawn(&mut t, DISCIPLE, P1, point(4, 16));
    let mobile = spawn(&mut t, MOBILE, P1, point(6, 16));
    let theirs = spawn(&mut t, DISCIPLE, P2, point(24, 4));
    let full = 200 * ONE;
    let (disciple_now, mobile_now) = (pool(&t, disciple).0, pool(&t, mobile).0);
    for unit in [disciple, mobile] {
        assert_eq!(pool(&t, unit).1, full, "{unit:?}");
    }
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, FERVOR);
    run_checked(&mut t, tick);
    for unit in [disciple, mobile] {
        assert_eq!(pool(&t, unit).1, 250 * ONE, "{unit:?}: the 50 are empty");
    }
    assert!(pool(&t, disciple).0 >= disciple_now && pool(&t, mobile).0 >= mobile_now);
    assert_eq!(pool(&t, theirs).1, full, "not their research");
    let newer = spawn(&mut t, DISCIPLE, P1, point(8, 16));
    let start = energy::start(DISCIPLE).expect("a pool");
    let (now, max) = pool(&t, newer);
    assert!(
        now <= start + ONE && max == 250 * ONE,
        "starts as its def says, at 250 room"
    );
    let from = t.sim().tick();
    while pool(&t, disciple).0 < 250 * ONE || pool(&t, mobile).0 < 250 * ONE {
        assert!(t.sim().tick() < from + 20_000, "regenerates to 250");
        step_checked(&mut t);
    }
    assert_eq!(pool(&t, disciple), (250 * ONE, 250 * ONE));
    assert_eq!(pool(&t, theirs).1, full);
}

/// Fervor raises the regeneration of the pools it raises by a quarter as much
/// (`systems/mechanics/energy_and_effects.md > Energy pools`): a Disciple and a Prayer-mobile regenerate 0.75 a
/// second before it and 0.9375 after, exactly in units over a second; another player's Disciple stays at 0.75.
#[test]
fn fervor_raises_the_disciple_s_and_the_prayer_mobile_s_regeneration_to_0_9375() {
    let mut t = started(temple());
    let units = [
        spawn(&mut t, DISCIPLE, P1, point(4, 16)),
        spawn(&mut t, MOBILE, P1, point(6, 16)),
        spawn(&mut t, DISCIPLE, P2, point(24, 4)),
    ];
    let a_second = |t: &mut TestSim| {
        let before = units.map(|unit| pool(t, unit).0);
        for _ in 0..sc_sim::TICKS_PER_SECOND {
            step_checked(t);
        }
        (units.iter().zip(before))
            .map(|(&unit, before)| pool(t, unit).0 - before)
            .collect::<Vec<_>>()
    };
    assert_eq!(a_second(&mut t), [ONE * 3 / 4; 3], "0.75 a second before it");
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, FERVOR);
    run_checked(&mut t, tick);
    assert_eq!(
        a_second(&mut t),
        [ONE * 15 / 16, ONE * 15 / 16, ONE * 3 / 4],
        "0.9375 after it"
    );
}

/// Empowerment is refused as it is queued without a finished Shrine of the player's (`Reject::Requires`), and
/// taken once one stands.
#[test]
fn empowerment_is_refused_without_a_finished_shrine_and_taken_with_one() {
    let mut t = started(temple());
    let queue = research(&[TEMPLE_ID], Tech::Empowerment);
    assert_eq!(validate(&t, queue.clone()), Err(Reject::Requires(SHRINE)));
    assert_eq!(
        validate(&t, research(&[TEMPLE_ID], FERVOR)),
        Ok(()),
        "Fervor needs nothing more"
    );
    spawn(&mut t, SHRINE, P1, tile(20, 4));
    assert_eq!(validate(&t, queue), Ok(()));
}
