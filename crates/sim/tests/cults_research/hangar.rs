//! The Scrap Hangar's research (`factions/cults/structures/scrap_hangar.md > Research`): Recruits enter an own
//! Scrap Hangar and research each one-off there; Reliable Frames raises the Sparrow's and the Pilgrim's MaxHP, those
//! already made gaining as much HP (`factions/cults/augmentation.md > Increments`; a damaged one's in
//! `sc_sim`'s `sim/tests/max_hp_research.rs`), those made after it made full at the raised MaxHP.

use super::*;
use sc_sim::{ExitRule, SideLetter, SymmetryType};

const SCRAP_HANGAR: ObjectKind = ObjectKind::ScrapHangar;
const SPARROW: ObjectKind = ObjectKind::Sparrow;
const PILGRIM: ObjectKind = ObjectKind::Pilgrim;
const SECOND_CHANCE: Tech = Tech::SecondChance;
const RELIABLE_FRAMES: Tech = Tech::ReliableFrames;

const HANGAR: ObjectId = ObjectId(1);

/// [`base`]'s map with player 1's Scrap Hangar (1) where the Gunworks stands there.
fn hangar() -> ScenarioBuilder {
    cults(&flat(30, 22))
        .spawn(SCRAP_HANGAR, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
}

/// `id`'s HP and MaxHP now, its owner's research included.
fn hp(t: &TestSim, id: ObjectId) -> (Option<f32>, Option<f32>) {
    let o = t.sim().object(id).expect("the unit");
    (o.hp, o.max_hp_with(t.sim().research()))
}

/// `factions/cults/structures/scrap_hangar.md > Second Chance`,
/// `factions/cults/structures/scrap_hangar.md > Reliable Frames` and
/// `factions/cults/structures/scrap_hangar.md > Placeholder stats`: each a
/// one-off for 150 Space Crystals in 1920 frames, needing nothing beyond the Scrap Hangar; the Scrap Hangar holds 4
/// Recruits, entering by B and leaving by C (ABAC), and researches the two on a queue of 5.
#[test]
fn the_scrap_hangar_and_its_one_offs_follow_the_design() {
    for tech in [SECOND_CHANCE, RELIABLE_FRAMES] {
        let def = tech.def();
        assert_eq!((def.line, def.level), (None, 0), "{tech:?}: a one-off");
        assert_eq!((def.cost, def.supplies, def.frames), (150, 0, 1920), "{tech:?}");
        assert_eq!((def.requires, def.requires_structures), (None, &[][..]), "{tech:?}");
    }
    assert_eq!(SECOND_CHANCE.def().name, "Second Chance");
    assert_eq!(RELIABLE_FRAMES.def().name, "Reliable Frames");
    let def = SCRAP_HANGAR.def();
    let structure = def.structure.as_ref().expect("a structure");
    assert_eq!(structure.symmetry, SymmetryType::ABAC);
    let holds = def.doors().expect("Recruits staff it");
    assert_eq!(
        (holds.entrance, holds.exit, holds.capacity, holds.accepts),
        (SideLetter::B, ExitRule::Side(SideLetter::C), 4, &[RECRUIT][..])
    );
    let research = structure.research.expect("it researches");
    assert_eq!(
        (research.techs, research.queue),
        (&[SECOND_CHANCE, RELIABLE_FRAMES][..], 5)
    );
}

/// Two Recruits ordered into an own Scrap Hangar enter it; Second Chance and Reliable Frames, queued there (its
/// panel's Q and W), are paid at once and complete in turn. A full Sparrow of the player's reads 50/50 until Reliable
/// Frames completes, and 70/70 from that tick on; another player's stays at 50/50.
#[test]
fn recruits_enter_an_own_scrap_hangar_and_research_each_one_off() {
    let mut t = started(hangar());
    let sparrow = spawn(&mut t, SPARROW, P1, point(4, 16));
    let theirs = spawn(&mut t, SPARROW, P2, point(24, 4));
    let first = next_id(&t);
    let tick = t.sim().tick() + 1;
    for i in 0..2 {
        t.spawn_unit_at(tick, RECRUIT, P1, Vec2::new(1150.0, 704.0 + 32.0 * i as f32));
    }
    run_checked(&mut t, tick);
    let recruits = [id(first), id(first + 1)];
    t.at(tick + 1, P1, enter(&recruits, HANGAR));
    run_checked(&mut t, tick + 1);
    while inside(&t, HANGAR).len() < 2 {
        assert!(t.sim().tick() < tick + 300, "{} are in", inside(&t, HANGAR).len());
        step_checked(&mut t);
    }
    assert_eq!(t.sim().staff(HANGAR), 2);

    let start = t.sim().tick() + 1;
    t.at(start, P1, research(&[HANGAR], SECOND_CHANCE));
    t.at(start, P1, research(&[HANGAR], RELIABLE_FRAMES));
    run_checked(&mut t, start);
    let crystals = t.sim().player(P1).expect("in the game").crystals;
    assert_eq!(crystals, BANK - 300, "both paid as they are queued");
    while completed(&t).len() < 2 {
        assert!(t.sim().tick() < start + 2 * 1920, "not done: {:?}", completed(&t));
        assert_eq!(hp(&t, sparrow), (Some(50.0), Some(50.0)), "before Reliable Frames");
        step_checked(&mut t);
    }
    let done = completed(&t);
    assert_eq!((done[0].1, done[0].2), (HANGAR, SECOND_CHANCE));
    assert_eq!(done[1], (t.sim().tick(), HANGAR, RELIABLE_FRAMES));
    assert_eq!(hp(&t, sparrow), (Some(70.0), Some(70.0)), "full, and stays full");
    assert_eq!(hp(&t, theirs), (Some(50.0), Some(50.0)), "not their research");
    let techs = &t.sim().player(P1).expect("in the game").techs;
    assert!(techs.contains(&SECOND_CHANCE) && techs.contains(&RELIABLE_FRAMES));
}

/// A Pilgrim made after Reliable Frames is made full at its raised MaxHP, 800/800, and a Sparrow at 70/70; another
/// player's Pilgrim is made at 600/600.
#[test]
fn aircraft_made_after_reliable_frames_are_full_at_the_raised_max_hp() {
    let mut t = started(hangar());
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, RELIABLE_FRAMES);
    run_checked(&mut t, tick);
    let pilgrim = spawn(&mut t, PILGRIM, P1, point(4, 16));
    let sparrow = spawn(&mut t, SPARROW, P1, point(8, 16));
    let theirs = spawn(&mut t, PILGRIM, P2, point(22, 4));
    assert_eq!(hp(&t, pilgrim), (Some(800.0), Some(800.0)));
    assert_eq!(hp(&t, sparrow), (Some(70.0), Some(70.0)));
    assert_eq!(hp(&t, theirs), (Some(600.0), Some(600.0)));
    run_for(&mut t, 30);
    assert_eq!(hp(&t, pilgrim), (Some(800.0), Some(800.0)), "and stays so");
}

/// A unit's spawn point: the centre of tile (`x`, `y`).
fn point(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(x, y).center())
}
