//! The arithmetic of a transformation (`crate::transform`): its progress, the interpolated maxima and what becomes
//! of the current values. A game's Warp Ins are `tests/warp_in/`.

use glam::Vec2;

use super::*;
use crate::economy::{Price, RATIO_ONE};
use crate::ids::ObjectId;
use crate::progress::Progress;
const MIN_HP_AFTER_CANCEL: f32 = crate::tuning::construction::BUILTIN.min_hp_after_cancel;
use crate::units::TilePos;

use ObjectKind::{Beacon, BioPortal, EgressNode, RoboPortal};

/// A transformation of a Beacon into `kind`, as a Warp In starts it.
fn warping(kind: ObjectKind) -> Transform {
    let beacon = Placement::new(TilePos::new(4, 4), Beacon.def().footprint);
    Transform::new(
        Beacon,
        Some(beacon),
        warp_in_recipe(Beacon, kind).expect("on the Beacon's list"),
    )
}

/// A `kind` with `transform`, undamaged as far as its kind goes.
fn object(kind: ObjectKind, transform: Option<Transform>) -> Object {
    Object {
        transform,
        ..Object::new(ObjectId(1), kind, None, Vec2::ZERO)
    }
}

/// `factions/colonists/economy.md > Warp In > Constructs List`: the Beacon's buildings, each with what it charges on
/// the built-in rules, its refined resources as Space Crystals (`ColonistsRules::refined_as_crystals`), and its
/// WarpInTime; nothing else warps anything in.
#[test]
fn the_beacon_warps_in_its_buildings() {
    let list: Vec<(ObjectKind, u32, u32)> = warp_in_recipes(Beacon)
        .iter()
        .map(|r| (r.kind, r.price().charged().crystals, r.frames))
        .collect();
    assert_eq!(
        list,
        [
            (EgressNode, 75, 640),
            (RoboPortal, 250, 1280),
            (BioPortal, 100, 960),
            (ObjectKind::ExophysicsEngine, 150, 1280),
            (ObjectKind::FusionCore, 150, 1280),
            (ObjectKind::RelayArray, 125, 960),
            (ObjectKind::NavigationSpire, 200, 1280),
            (ObjectKind::PsionicAmplifier, 225, 1600),
            (ObjectKind::StructuralAnalyzer, 150, 1280),
            (ObjectKind::Skysling, 150, 800),
            (ObjectKind::PlasmaTurret, 150, 800),
        ]
    );
    assert_eq!(warp_in_recipe(Beacon, ObjectKind::Barracks), None);
    for &kind in ObjectKind::ALL {
        if kind != Beacon {
            assert!(warp_in_recipes(kind).is_empty(), "{kind:?}");
        }
    }
}

/// Progress counts whole frames, as the design's "frames elapsed", and completes at the WarpInTime; what was paid
/// and what it was stay as they started.
#[test]
fn progress_counts_whole_frames_up_to_the_warp_in_time() {
    let mut t = warping(EgressNode);
    assert_eq!(
        (t.from, t.paid, t.progress.total),
        (Beacon, Price::of_crystals(75), 640)
    );
    assert_eq!((t.frames_done(), t.percent(), t.ratio()), (0, 0, 0.0));
    assert!(!t.advance(RATIO_ONE / 2));
    assert_eq!(t.frames_done(), 0, "half a frame isn't one");
    assert!(!t.advance(RATIO_ONE / 2));
    assert_eq!(t.frames_done(), 1);
    for _ in 1..639 {
        assert!(!t.advance(RATIO_ONE));
    }
    assert_eq!(
        (t.frames_done(), t.percent()),
        (639, 99),
        "rounded down: 100% only once complete"
    );
    assert!(t.advance(RATIO_ONE));
    assert_eq!((t.frames_done(), t.percent(), t.ratio()), (640, 100, 1.0));
    assert!(t.is_complete());
    // A hand-edited save's progress saturates.
    t.progress.elapsed = u32::MAX - 1;
    assert!(t.advance(RATIO_ONE) && t.progress.elapsed == u32::MAX && t.frames_done() == 640);
}

/// `factions/colonists/economy.md > HP/Shields Interpolation`, the same for Shields, at 0, 25, 50 and 100% of each
/// WarpInTime: a Robo Portal at 50% has 360 HP and 15 Shields. Once complete, the maxima are the
/// building's own.
#[test]
fn the_maxima_interpolate_by_the_formulas() {
    let cases = [
        (RoboPortal, [120.0, 240.0, 360.0, 600.0], [10.0, 12.5, 15.0, 20.0]),
        (EgressNode, [120.0, 140.0, 160.0, 200.0], [10.0; 4]),
        (BioPortal, [120.0, 152.5, 185.0, 250.0], [10.0, 11.25, 12.5, 15.0]),
    ];
    for (kind, hp, shields) in cases {
        let mut t = warping(kind);
        for (i, quarter) in [0, 1, 2, 4].into_iter().enumerate() {
            t.progress.elapsed = t.progress.total / 4 * quarter * RATIO_ONE;
            let o = object(kind, Some(t.clone()));
            assert_eq!(
                (o.max_hp(), o.max_shields()),
                (Some(hp[i]), Some(shields[i])),
                "{kind:?} at {}%",
                quarter * 25
            );
        }
        let done = object(kind, None);
        assert_eq!((done.max_hp(), done.max_shields()), (Some(hp[3]), Some(shields[3])));
    }
}

/// Each frame the current HP gains what the maximum gains. Undamaged, it stays exactly at the maximum;
/// damaged, it keeps the damage; a maximum that falls takes it down by as much, but doesn't kill.
#[test]
fn the_current_value_follows_its_maximum() {
    assert_eq!(follow_max(120.0, 120.0, 120.75), 120.75);
    assert_eq!(follow_max(100.0, 120.0, 360.0), 340.0);
    assert_eq!(follow_max(100.0, 120.0, 90.0), 70.0);
    assert_eq!(follow_max(20.0, 120.0, 90.0), 20.0, "not killed");
    // Never above its maximum, whatever it was.
    assert_eq!(follow_max(130.0, 120.0, 200.0), 200.0);
    // Frame by frame, undamaged, a Robo Portal stays at exactly its interpolated maximum.
    let mut t = warping(RoboPortal);
    let mut hp = 120.0;
    for _ in 0..1280 {
        let before = t.interpolate(120.0, 600.0);
        t.advance(RATIO_ONE);
        hp = follow_max(hp, before, t.interpolate(120.0, 600.0));
        assert_eq!(hp, t.interpolate(120.0, 600.0), "frame {}", t.frames_done());
    }
    assert_eq!(hp, 600.0);
}

/// The current HP of a transformation of `t` from `from` to `to` HP, starting at `hp`, through `frames` frames, each
/// one's maximum followed ([`follow_max`]).
fn follow(t: &mut Transform, (from, to): (f32, f32), mut hp: f32, frames: u32) -> f32 {
    for _ in 0..frames {
        let before = t.interpolate(from, to);
        t.advance(RATIO_ONE);
        hp = follow_max(hp, before, t.interpolate(from, to));
    }
    hp
}

/// A Drone at 10/20 HP deploys undisturbed and completes at 110/120; a deploying Beacon hit for 30 at 50% shows 40/70
/// and completes at 90/120 (a deployment of 96 frames, `factions/colonists/economy.md > Beacon Deployment`: 3
/// seconds). The same arithmetic holds for a Warp In: a Beacon 40 short of its 120 is 40 short of each building's
/// MaxHP once warped in, exactly.
#[test]
fn damage_is_carried_through_unchanged() {
    let deploying = || Transform {
        from: ObjectKind::Drone,
        from_placement: None,
        progress: Progress::new(96),
        paid: Price::default(),
        load: 0,
    };
    let drone_to_beacon = (20.0, 120.0);
    assert_eq!(follow(&mut deploying(), drone_to_beacon, 10.0, 96), 110.0);
    let mut t = deploying();
    let hp = follow(&mut t, drone_to_beacon, 20.0, 48);
    assert_eq!((hp, t.interpolate(20.0, 120.0)), (70.0, 70.0), "at 50%");
    assert_eq!(follow(&mut t, drone_to_beacon, hp - 30.0, 48), 90.0);
    for (kind, to) in [(EgressNode, 200.0), (RoboPortal, 600.0), (BioPortal, 250.0)] {
        let mut t = warping(kind);
        let frames = t.progress.total;
        assert_eq!(follow(&mut t, (120.0, to), 80.0, frames), to - 40.0, "{kind:?}");
    }
}

/// A cancel restores the old maxima keeping the fraction of HP and Shields (a deploy cancelled at 90/120 leaves a
/// Drone at 15/20, a Warp In at 50% HP a Beacon at 60/120). The minimum of 1 HP ([`MIN_HP_AFTER_CANCEL`]) is the
/// cancel's (`tests/warp_in/`).
#[test]
fn a_cancel_keeps_the_fraction() {
    assert_eq!(keep_fraction(90.0, 120.0, 20.0), 15.0, "the deployment's example");
    assert_eq!(keep_fraction(180.0, 360.0, 120.0), 60.0, "the Warp In's example");
    assert_eq!(
        keep_fraction(360.0, 360.0, 120.0),
        120.0,
        "undamaged: exactly the Beacon's"
    );
    assert_eq!(keep_fraction(50.0, 200.0, 120.0), 30.0);
    assert!(
        keep_fraction(0.5, 200.0, 120.0) < MIN_HP_AFTER_CANCEL,
        "no minimum of its own: Shields have none"
    );
    assert_eq!(
        keep_fraction(10.0, 0.0, 120.0),
        120.0,
        "no maximum to take a fraction of"
    );
}

/// What [`warp_in_footprint`] gives: on a 2 × 2 Beacon at (8, 6), in every one of the 16 orientations, an Egress Node
/// covers the Beacon's own tiles and a Robo Portal one tile beyond them all round; a Bio Portal covers the Beacon and
/// one extra column and row, at the bottom-right unturned, moved by the flips and turns as the building's sides are
/// (flipped first, then turned clockwise). Each footprint carries its orientation, and has its size turned. A unit has
/// none, and a Beacon at the edge of the tile coordinates gives one without overflowing.
#[test]
fn the_warp_in_footprint_follows_the_beacon_and_the_orientation() {
    use crate::object::Rotation::{R0, R90, R180, R270};
    let beacon = Placement::new(TilePos::new(8, 6), Beacon.def().footprint);
    let turned = |rotation, flip_h, flip_v| BuildingOrientation {
        rotation,
        flip_h,
        flip_v,
    };
    let every: Vec<BuildingOrientation> = [R0, R90, R180, R270]
        .into_iter()
        .flat_map(|r| [(false, false), (true, false), (false, true), (true, true)].map(|(h, v)| turned(r, h, v)))
        .collect();
    let at = |kind, orientation| warp_in_footprint(&beacon, kind, orientation).unwrap();
    for &o in &every {
        let egress = at(EgressNode, o);
        assert_eq!((egress.origin, egress.w, egress.h), (TilePos::new(8, 6), 2, 2), "{o:?}");
        let robo = at(RoboPortal, o);
        assert_eq!((robo.origin, robo.w, robo.h), (TilePos::new(7, 5), 4, 4), "{o:?}");
        let bio = at(BioPortal, o);
        assert_eq!((bio.w, bio.h, bio.orientation()), (3, 3, o));
        assert!(
            beacon.tiles().all(|tile| bio.tiles().any(|t| t == tile)),
            "{o:?}: over the Beacon"
        );
    }
    // The Bio Portal's top-left tile, by the corner its extras are at.
    let (bottom_right, bottom_left, top_left, top_right) = (
        TilePos::new(8, 6),
        TilePos::new(7, 6),
        TilePos::new(7, 5),
        TilePos::new(8, 5),
    );
    let corners = |flip_h, flip_v| [R0, R90, R180, R270].map(|r| at(BioPortal, turned(r, flip_h, flip_v)).origin);
    assert_eq!(corners(false, false), [bottom_right, bottom_left, top_left, top_right]);
    assert_eq!(corners(true, false), [bottom_left, top_left, top_right, bottom_right]);
    assert_eq!(corners(false, true), [top_right, bottom_right, bottom_left, top_left]);
    assert_eq!(corners(true, true), [top_left, top_right, bottom_right, bottom_left]);
    assert_eq!(
        warp_in_footprint(&beacon, ObjectKind::Drone, BuildingOrientation::default()),
        None
    );
    let far = Placement::new(TilePos::new(i32::MAX - 1, i32::MIN), Beacon.def().footprint);
    for &o in &every {
        let p = warp_in_footprint(&far, BioPortal, o).unwrap();
        assert!(p.origin.x >= i32::MAX - 2 && p.origin.y <= i32::MIN + 1, "{o:?}: {p:?}");
    }
}

fn hash_of(transform: &Transform) -> u64 {
    let mut h = StateHasher::new();
    transform.hash(&mut h);
    h.finish()
}

/// Every field of a transformation is state, the load a deploying Drone keeps included: each
/// one changes the hash.
#[test]
fn the_hash_covers_every_field() {
    let t = Transform {
        load: 8,
        ..warping(RoboPortal)
    };
    let changed = [
        Transform { from: EgressNode, ..t },
        Transform {
            from_placement: None,
            ..t
        },
        Transform {
            progress: Progress {
                elapsed: t.progress.elapsed + 1,
                ..t.progress
            },
            ..t
        },
        Transform {
            progress: Progress {
                total: t.progress.total + 1,
                ..t.progress
            },
            ..t
        },
        Transform {
            paid: t.paid.plus(Price::of_crystals(1)),
            ..t
        },
        Transform {
            paid: t.paid.plus(Price {
                alloys: 1,
                ..Price::default()
            }),
            ..t
        },
        Transform { load: 7, ..t },
    ];
    for other in changed {
        assert_ne!(hash_of(&other), hash_of(&t), "{other:?}");
    }
}

/// A transformation keeps its progress as a [`Progress`], and its files and its hash are as they were: the frames done
/// and the total stand among its other fields, in the same order, and a file of before loads.
#[test]
fn its_file_and_its_hash_are_as_before_the_progress() {
    let t = Transform {
        from: ObjectKind::Drone,
        from_placement: None,
        progress: Progress {
            elapsed: 10 * RATIO_ONE,
            total: 48,
        },
        paid: Price::default(),
        load: 8,
    };
    let before = r#"{"from":"Drone","from_placement":null,"progress":655360,"total":48,"paid":0,"load":8}"#;
    assert_eq!(serde_json::to_string(&t).unwrap(), before);
    assert_eq!(serde_json::from_str::<Transform>(before).unwrap(), t);
    let no_load = r#"{"from":"Drone","from_placement":null,"progress":655360,"total":48,"paid":0}"#;
    assert_eq!(
        serde_json::from_str::<Transform>(no_load).unwrap().load,
        0,
        "optional in files"
    );
    let mut h = StateHasher::new();
    t.from.hash(&mut h);
    t.from_placement.hash(&mut h);
    for n in [10 * RATIO_ONE, 48, 0, 8] {
        n.hash(&mut h);
    }
    assert_eq!(
        hash_of(&t),
        h.finish(),
        "the progress, the total, what it paid and its load"
    );
    // A price in other banks too: every figure, in files and in the hash.
    let refined = Transform {
        paid: Price {
            crystals: 100,
            essence: 50,
            ..Price::default()
        },
        ..t
    };
    let file = serde_json::to_string(&refined).unwrap();
    assert!(file.contains(r#""paid":{"crystals":100,"#), "{file}");
    assert_eq!(serde_json::from_str::<Transform>(&file).unwrap(), refined);
}
