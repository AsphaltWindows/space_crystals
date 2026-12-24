use super::*;
use crate::command::Ability;
use crate::defs::UnitBase;
use crate::ruleset::Ruleset;

fn patch(kind: PatchKind, centre: Vec2, until: Tick) -> Patch {
    Patch {
        kind,
        by: ObjectId(1),
        centre,
        radius: 24.0,
        until,
    }
}

/// The fields' table (`Ruleset::fields`): a row of each kind, the built-in rules' the Shadebringer's design's. A piece
/// of sludge lasts 320 ticks, and its slow 64 after the last tick in it, 65 in all; smoke's lasts 480 and slows no one.
/// A piece never lasts no tick, however short its life.
#[test]
fn each_kind_of_field_has_its_row() {
    let builtin = Ruleset::builtin_ref();
    for kind in PatchKind::ALL {
        assert_eq!(kind.def(), &builtin.fields[kind.field()], "{kind:?}");
        assert_eq!(
            kind.def(),
            &crate::defs::FieldKind::BUILTIN_DEFS[kind.field().index()],
            "{kind:?}"
        );
    }
    let sludge = PatchKind::Sludge.def();
    assert_eq!(life(sludge), 320);
    let slow = sludge.slow.expect("sludge slows");
    assert_eq!((slow_after(&slow), slow_duration()), (64, 65));
    assert_eq!(BuffKind::Sludge.duration(), 65);
    let smoke = PatchKind::Smoke.def();
    assert_eq!((life(smoke), smoke.radius, smoke.slow), (480, 32.0, None));
    let tiny = FieldDef { life: 1e-9, ..*sludge };
    assert_eq!(life(&tiny), 1);
}

/// The sludge slows by base and domain: infantry, non-hover vehicles, Mechs and surfaced Drill Units, not hover or air
/// units. A Drill Unit's base is underground, where it is unaffected: the burrowed Subterranean Transport's; above
/// ground, by its type's own Domain, the Transport is slowed.
#[test]
fn sludge_slows_the_ground_units_but_hover_units_and_aircraft() {
    let slowed = |base: UnitBase| {
        let kinds: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
            .filter(|kind| (kind.def().unit.as_ref()).is_some_and(|unit| unit.base == base && unit.domain.is_none()))
            .collect();
        let each: Vec<bool> = kinds.iter().map(|&kind| slows(kind)).collect();
        assert!(each.windows(2).all(|pair| pair[0] == pair[1]), "{base:?}: {kinds:?}");
        each.first().copied()
    };
    let rows: Vec<(UnitBase, Option<bool>)> = UnitBase::ALL.into_iter().map(|base| (base, slowed(base))).collect();
    assert_eq!(
        rows,
        [
            (UnitBase::LightInfantry, Some(true)),
            (UnitBase::HeavyInfantry, Some(true)),
            (UnitBase::WheeledVehicle, Some(true)),
            (UnitBase::TrackedVehicle, Some(true)),
            (UnitBase::DrillUnit, Some(false)),
            (UnitBase::HoverVehicle, Some(false)),
            (UnitBase::Mech, None),
            (UnitBase::HoverCraft, Some(false)),
            (UnitBase::Glider, Some(false)),
        ],
        "no type is a Mech yet"
    );
    assert!(!slows(ObjectKind::Tunnel), "a building");
    assert!(slows(ObjectKind::Shadebringer), "not immune");
    assert!(slows(ObjectKind::SubterraneanTransport), "a Drill Unit on the surface");
    assert!(!slows(ObjectKind::SubterraneanTransportBurrowed), "underground");
}

/// A unit is in a patch when its centre is in the disc, or on its edge (module docs): at 24 su from a 48 su patch's
/// centre, not a 64th more.
#[test]
fn a_patch_covers_its_disc_and_its_edge() {
    let p = patch(PatchKind::Sludge, Vec2::new(100.0, 100.0), 10);
    assert!(p.disc().covers(Vec2::new(100.0, 100.0)));
    assert!(p.disc().covers(Vec2::new(124.0, 100.0)));
    assert!(p.disc().covers(Vec2::new(100.0, 76.0)));
    assert!(!p.disc().covers(Vec2::new(124.0 + 1.0 / 64.0, 100.0)));
    assert!(
        !p.disc().covers(Vec2::new(117.0, 117.0)),
        "past the edge on the diagonal"
    );
}

/// The store finds a patch from any point it covers, those in the cells round its centre's included, and only of its
/// kind; it counts its patches by kind.
#[test]
fn the_store_finds_a_patch_from_the_cells_round_it() {
    let mut patches = Patches::default();
    assert!(patches.is_empty() && !patches.covers(PatchKind::Sludge, Vec2::ZERO));
    // Just inside the corner of cell (1, 1), so that its disc reaches into the three cells round that corner.
    let centre = Vec2::new(CELL + 4.0, CELL + 4.0);
    patches.add(patch(PatchKind::Sludge, centre, 10));
    assert_eq!(
        (
            patches.len(),
            patches.count(PatchKind::Sludge),
            patches.count(PatchKind::Smoke)
        ),
        (1, 1, 0)
    );
    for point in [
        centre,
        Vec2::new(CELL - 10.0, CELL + 4.0),
        Vec2::new(CELL + 4.0, CELL - 10.0),
        Vec2::new(CELL - 8.0, CELL - 8.0),
    ] {
        assert!(patches.covers(PatchKind::Sludge, point), "{point}");
        assert!(!patches.covers(PatchKind::Smoke, point), "{point}");
    }
    assert!(!patches.covers(PatchKind::Sludge, Vec2::new(CELL - 21.0, CELL + 4.0)));
    // A second patch far off, and one wider than the map's cells: each found where it lies.
    patches.add(patch(PatchKind::Smoke, Vec2::new(5000.0, 300.0), 10));
    patches.add(Patch {
        radius: 100_000.0,
        ..patch(PatchKind::Sludge, Vec2::new(-3000.0, 9000.0), 10)
    });
    assert_eq!((patches.len(), patches.count(PatchKind::Sludge)), (3, 2));
    assert!(patches.covers(PatchKind::Smoke, Vec2::new(5010.0, 290.0)));
    assert!(
        patches.covers(PatchKind::Sludge, Vec2::new(40_000.0, 40_000.0)),
        "the wide one"
    );
}

/// A patch is on the ground at the end of every tick before its `until`, and its step's expiry in that tick removes it;
/// laid again, it lasts from the tick it is laid again (module docs). Only its layer's patch at its centre is.
#[test]
fn patches_expire_in_their_tick_and_last_on_when_laid_again() {
    let mut patches = Patches::default();
    let at = Vec2::new(300.0, 300.0);
    patches.add(patch(PatchKind::Sludge, at, 160));
    patches.add(patch(PatchKind::Sludge, Vec2::new(324.0, 300.0), 170));
    patches.expire(159);
    assert_eq!(patches.len(), 2);
    let theirs = Patch {
        by: ObjectId(2),
        ..patch(PatchKind::Sludge, at, 200)
    };
    assert!(!patches.relay(&theirs, at), "another layer's");
    assert!(!patches.relay(&patch(PatchKind::Smoke, at, 200), at), "another kind");
    let beside = at + Vec2::X;
    assert!(
        !patches.relay(&patch(PatchKind::Sludge, beside, 200), beside),
        "another place"
    );
    patches.expire(160);
    assert_eq!(patches.len(), 1, "the first patch's tick");
    assert!(!patches.covers(PatchKind::Sludge, at - Vec2::X * 10.0));
    let last = Vec2::new(324.0, 300.0);
    assert!(patches.relay(&patch(PatchKind::Sludge, last, 400), last));
    patches.expire(399);
    assert_eq!(patches.iter().map(|p| p.until).collect::<Vec<_>>(), [400]);
    patches.expire(400);
    assert!(patches.is_empty());
    assert_eq!((patches.count(PatchKind::Sludge), patches.grid.reach()), (0, 0.0));
}

/// The store saves as one list, cell by cell, each cell's in the order laid, and loads as it was: the same patches, in
/// the same order, the same hash.
#[test]
fn the_store_saves_as_one_list_and_loads_alike() {
    let mut patches = Patches::default();
    for (i, x) in [900.0, 10.0, 940.0, 20.0].into_iter().enumerate() {
        patches.add(patch(PatchKind::Sludge, Vec2::new(x, 50.0), 100 + i as Tick));
    }
    let order: Vec<Tick> = patches.iter().map(|p| p.until).collect();
    assert_eq!(order, [101, 103, 100, 102], "cell by cell, each in the order laid");
    let json = serde_json::to_string(&patches).unwrap();
    let back: Patches = serde_json::from_str(&json).unwrap();
    assert_eq!(back, patches);
    let hash = |patches: &Patches| {
        let mut h = StateHasher::new();
        patches.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(&back), hash(&patches));
    assert!(json.starts_with('['), "{json}");
}

/// A toggle's press says which toggle it switches, by the field it lays, and which way ([`Ability::toggle`], [`Ability::switching`]).
#[test]
fn each_press_names_its_toggle_by_its_field() {
    for kind in PatchKind::ALL {
        for on in [false, true] {
            assert_eq!(Ability::switching(kind, on).toggle(), Some((kind, on)));
        }
    }
    assert_eq!(
        Ability::switching(PatchKind::Sludge, true),
        Ability::Sludge { on: true }
    );
    assert_eq!(
        Ability::switching(PatchKind::Smoke, false),
        Ability::Cover { on: false }
    );
    assert_eq!(Ability::Mirage.toggle(), None);
}

/// Lays a sludge trail from tick 1 through `ticks` by the module's rule ([`extend`]), `step(t)` giving tick `t`'s point
/// and its unit's move, with the built-in spacing (24 su) and a piece's life (320 ticks); `check` sees the store and
/// the toggle after each tick's laying.
fn drive(ticks: Tick, step: impl Fn(Tick) -> (Vec2, Vec2), mut check: impl FnMut(Tick, &Patches, &Toggle)) {
    let mut patches = Patches::default();
    let mut toggle = Toggle {
        on: true,
        ..Toggle::default()
    };
    let spacing = rules().tuning.patches.spacing;
    for tick in 1..=ticks {
        patches.expire(tick);
        let (at, moved) = step(tick);
        let piece = Patch {
            radius: 32.0,
            ..patch(PatchKind::Sludge, at, tick + 320)
        };
        extend(&mut patches, &mut toggle, piece, moved, spacing);
        check(tick, &patches, &toggle);
    }
}

/// The patch at `centre`, if there is one.
fn at_centre(patches: &Patches, centre: Vec2) -> Option<Patch> {
    patches.iter().find(|p| p.centre == centre).copied()
}

/// `factions/syndicate/units/shadebringer.md > Trail rules`: driving east at 240 su/s (7.5 su a tick), the trail's head
/// is laid every tick at the unit's point, lasting from that tick, and the trail covers the whole way behind it with no
/// gap, to within 2.4 su of its 64 su width (the dip between two discs 24 su apart, `32 - sqrt(32² - 12²)`): a disc
/// each 22.5 su (three ticks' drive, the most within the 24 su spacing) rather than one each tick.
#[test]
fn the_trail_s_head_is_laid_every_tick_and_the_way_behind_it_is_covered() {
    let point = |tick: Tick| Vec2::new(100.0 + 7.5 * tick as f32, 300.0);
    let step = |tick: Tick| (point(tick), Vec2::new(if tick == 1 { 0.0 } else { 7.5 }, 0.0));
    drive(200, step, |tick, patches, toggle| {
        let at = point(tick);
        assert_eq!(toggle.laid, Some(at), "tick {tick}");
        assert_eq!(at_centre(patches, at).map(|p| p.until), Some(tick + 320), "tick {tick}");
        let way = at.x - point(1).x;
        for su in 0..=(way as u32) {
            let x = point(1).x + su as f32;
            for y in [300.0, 300.0 + 29.6, 300.0 - 29.6] {
                assert!(
                    patches.covers(PatchKind::Sludge, Vec2::new(x, y)),
                    "tick {tick}: ({x}, {y})"
                );
            }
        }
        assert!(
            patches.len() as f32 <= way / 22.5 + 2.0,
            "tick {tick}: {} discs",
            patches.len()
        );
    });
}

/// Parked, the head is laid again on the same spot every tick: one disc, lasting from the last tick.
#[test]
fn parked_the_same_spot_is_laid_again_every_tick() {
    let spot = Vec2::new(300.0, 300.0);
    drive(
        100,
        |_| (spot, Vec2::ZERO),
        |tick, patches, toggle| {
            assert_eq!(patches.len(), 1, "tick {tick}");
            assert_eq!(at_centre(patches, spot).map(|p| p.until), Some(tick + 320));
            assert_eq!((toggle.laid, toggle.behind), (Some(spot), None));
        },
    );
}

/// A tick's move longer than the spacing is laid without a gap: a disc each 20 su along a move of 100 su, the head at
/// its end.
#[test]
fn a_move_longer_than_the_spacing_is_laid_without_a_gap() {
    let step = |tick: Tick| match tick {
        1 => (Vec2::new(100.0, 300.0), Vec2::ZERO),
        _ => (Vec2::new(200.0, 300.0), Vec2::new(100.0, 0.0)),
    };
    drive(2, step, |tick, patches, _| {
        if tick == 2 {
            let mut xs: Vec<f32> = patches.iter().map(|p| p.centre.x).collect();
            xs.sort_by(f32::total_cmp);
            assert_eq!(xs, [100.0, 120.0, 140.0, 160.0, 180.0, 200.0]);
        }
    });
}

/// The point jumps as its unit drives off or backs up (`lay_point`): back towards the trail, the head stays where it
/// was, lasting from the last tick it was laid there, and the trail goes on from the new point; on past the head, the
/// trail starts afresh there, with nothing laid over the jump, which no move made. Driving east 10 ticks at 7.5 su,
/// parked at x = 175 for 5, the point jumps back 30 su in tick 16 and 150 su on in tick 17, the unit moving 0.5 su.
#[test]
fn a_point_that_jumps_leaves_the_head_where_it_was_and_starts_afresh() {
    let step = |tick: Tick| match tick {
        1 => (Vec2::new(107.5, 300.0), Vec2::ZERO),
        ..=10 => (Vec2::new(100.0 + 7.5 * tick as f32, 300.0), Vec2::new(7.5, 0.0)),
        11..=15 => (Vec2::new(175.0, 300.0), Vec2::ZERO),
        16 => (Vec2::new(145.0, 300.0), Vec2::new(0.5, 0.0)),
        _ => (Vec2::new(295.0, 300.0), Vec2::new(0.5, 0.0)),
    };
    let parked = Vec2::new(175.0, 300.0);
    drive(17, step, |tick, patches, toggle| match tick {
        16 => {
            assert_eq!(at_centre(patches, parked).map(|p| p.until), Some(15 + 320), "kept");
            assert!(patches.covers(PatchKind::Sludge, parked + Vec2::X * 31.0));
            assert_eq!((toggle.laid, toggle.behind), (Some(step(16).0), Some(parked)));
        }
        17 => {
            assert_eq!(toggle.laid, Some(step(17).0));
            assert!(
                !patches.covers(PatchKind::Sludge, Vec2::new(235.0, 300.0)),
                "nothing over the jump"
            );
        }
        _ => {}
    });
}

/// A trail's head laid again in another cell of the store moves to it: found there, and no longer where it was.
#[test]
fn a_head_laid_again_in_another_cell_moves_to_it() {
    let mut patches = Patches::default();
    let (from, to) = (Vec2::new(120.0, 300.0), Vec2::new(130.0, 300.0));
    patches.add(patch(PatchKind::Sludge, from, 100));
    assert_ne!(patches.grid.cell(from), patches.grid.cell(to));
    assert!(patches.relay(&patch(PatchKind::Sludge, to, 101), from));
    assert_eq!(
        patches.iter().copied().collect::<Vec<_>>(),
        [patch(PatchKind::Sludge, to, 101)]
    );
    assert_eq!(patches.count(PatchKind::Sludge), 1);
}

/// The tick its unit comes to stand, its point jumps from behind it to where it stands (`lay_point`): the trail runs on
/// from its head to there, a disc each 21 su along the 84 su, and the head where it stands. Driving east 10 ticks at
/// 7.5 su, its point then 84 su on in tick 11, the tick's move none.
#[test]
fn coming_to_stand_the_trail_runs_on_from_its_head_to_where_it_stands() {
    let step = |tick: Tick| match tick {
        1 => (Vec2::new(107.5, 300.0), Vec2::ZERO),
        ..=10 => (Vec2::new(100.0 + 7.5 * tick as f32, 300.0), Vec2::new(7.5, 0.0)),
        _ => (Vec2::new(259.0, 300.0), Vec2::ZERO),
    };
    drive(11, step, |tick, patches, toggle| {
        if tick == 11 {
            assert_eq!(toggle.laid, Some(Vec2::new(259.0, 300.0)));
            for x in [196.0, 217.0, 238.0, 259.0] {
                assert_eq!(
                    at_centre(patches, Vec2::new(x, 300.0)).map(|p| p.until),
                    Some(11 + 320),
                    "{x}"
                );
            }
            for su in 0..=(259 - 107) {
                let at = Vec2::new(107.5 + su as f32, 300.0);
                assert!(patches.covers(PatchKind::Sludge, at), "{at}");
            }
        }
    });
}
