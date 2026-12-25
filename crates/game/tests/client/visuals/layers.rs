//! Parts drawn in a drawing layer (`artifacts/director/art/contract.md > The model's names`), with the render tool's
//! layer fixtures as the sprites folder (`tests/fixtures/layers`): a Twister drawn by
//! `tools/render/tests/assets/test_rig`, whose turret holds a long barrel raised while it stands (`idle`, the only
//! animation its turret is raised in) and level while it moves; a Subterranean Transport drawn by `test_transport`,
//! whose ramp, a part of its own on the ground, lies lowered behind it while it stands.

use space_crystals::coords::DrawLayer;
use space_crystals::fog::Sight;
use space_crystals::selection::Selectables;
use space_crystals::sprites::{RaisedReach, RaisedReaches, SpritePart, SpriteRole, SpritedVisual, Sprites};

use super::sprites::{app_with, order, spawn};
use super::*;

/// The turret's part in the Twister's sheets, the ramp's and the body's in the Transport's.
const TURRET: usize = 1;
const RAMP: usize = 0;
const BODY: usize = 1;
/// How far a turret is drawn above its hull in the plain order, z (`crate::sprites::draw`).
const TURRET_Z: f32 = 0.0002;

/// The z of `object`'s part `part` (not its shadow) as drawn.
fn part_z(app: &mut App, object: ObjectId, part: usize) -> f32 {
    let mut query = app.world_mut().query::<(&SpritePart, &GlobalTransform)>();
    query
        .iter(app.world())
        .find(|(p, _)| p.object == object && p.part == part && p.role == SpriteRole::Part)
        .map(|(_, t)| t.translation().z)
        .expect("the part is drawn")
}

/// The row `object`'s part `part` shows.
fn part_row(app: &mut App, object: ObjectId, part: usize) -> u32 {
    let mut query = app.world_mut().query::<&SpritePart>();
    query
        .iter(app.world())
        .find(|p| p.object == object && p.part == part && p.role == SpriteRole::Part)
        .map(|p| p.cell.0)
        .expect("the part is drawn")
}

/// The z of `object`'s visual itself.
fn visual_z(app: &App, object: ObjectId) -> f32 {
    let entity = app.world().resource::<ObjectVisuals>().by_id[&object];
    app.world().get::<GlobalTransform>(entity).unwrap().translation().z
}

/// The z of `object`'s visual and of everything it carries.
fn visual_zs(app: &App, object: ObjectId) -> Vec<f32> {
    let mut out = Vec::new();
    let mut stack = vec![app.world().resource::<ObjectVisuals>().by_id[&object]];
    while let Some(entity) = stack.pop() {
        out.extend(app.world().get::<GlobalTransform>(entity).map(|t| t.translation().z));
        stack.extend(app.world().get::<Children>(entity).into_iter().flat_map(|c| c.iter()));
    }
    out
}

/// The raised part of `object` drawn this frame.
fn reach(app: &App, object: ObjectId) -> Option<RaisedReach> {
    let reaches = &app.world().resource::<RaisedReaches>().0;
    reaches.iter().find(|r| r.id == object).cloned()
}

fn object(app: &App, id: ObjectId) -> sc_sim::Object {
    app.world().resource::<SimRes>().object(id).expect("alive").clone()
}

/// A Twister of player 1 standing at `at`, facing south as its turret's cell shows it: it drove there from 500 su
/// north and 200 su west, setting off east, the way it is spawned facing, and turned south on the way.
fn twister_facing_south(app: &mut App, at: Vec2) -> ObjectId {
    let id = spawn(app, ObjectKind::Twister, 1, at - Vec2::new(200.0, 500.0));
    order(app, 1, id, OrderKind::Move(Target::Point(at)));
    for _ in 0..600 {
        app.update();
        let twister = object(app, id);
        if twister.pos == twister.prev_pos && twister.pos.distance(at) < 4.0 {
            let south = std::f32::consts::FRAC_PI_2;
            assert!(
                (twister.facing - south).abs() < std::f32::consts::FRAC_PI_4,
                "it faces south: {}",
                twister.facing
            );
            return id;
        }
    }
    panic!("the Twister never stopped at {at}");
}

/// Where Twister `id`'s barrel is drawn near its far end, nine tenths of the way from its breech to its muzzle (view
/// space): its ground point, plus its turret's offset and each point lifted to its height, as its turret's cell
/// shows them.
fn far_end(app: &App, id: ObjectId) -> Vec2 {
    let visual = app.world().resource::<ObjectVisuals>().by_id[&id];
    let cell = app.world().get::<SpritedVisual>(visual).unwrap().cells[TURRET];
    let sprites = app.world().resource::<Sprites>().of(ObjectKind::Twister).unwrap();
    let turret = &sprites.file.parts[TURRET];
    let point = |name| Vec2::from(turret.lifted_point(name, cell.row, cell.column).unwrap());
    object(app, id).pos + (cell.offset + point("breech").lerp(point("muzzle"), 0.9)) * sprites.su_per_px
}

/// (a) A Twister standing faces south, its barrel raised over a Peacekeeper standing south of it, under the barrel's
/// far end: drawn over the unit, though its hull, north of the unit, is drawn behind it.
#[test]
fn a_raised_barrel_is_drawn_over_a_ground_unit_south_of_its_vehicle() {
    let mut app = app_with("layers");
    let at = Vec2::new(500.0, 600.0);
    let twister = twister_facing_south(&mut app, at);
    let far = far_end(&app, twister);
    assert!(
        far.y > at.y + 40.0,
        "the barrel's far end is drawn south of the Twister: {far}"
    );
    // The Twister reaches 52 su from its centre, the Peacekeeper 13.5 su from its own: it stands just clear, under
    // the barrel's far end.
    let south = spawn(&mut app, ObjectKind::Peacekeeper, 1, Vec2::new(far.x, at.y + 72.0));
    app.update();
    let barrel = reach(&app, twister).expect("its turret is raised while it stands");
    let sim = app.world().resource::<SimRes>();
    let alpha = app.world().resource::<RenderAlpha>().0;
    let units = Selectables::new(sim, &Sight::new(sim, PlayerId(1), false), alpha);
    let over = (0..=60).any(|i| {
        (0..=60).any(|j| {
            let p = far + Vec2::new(i as f32 - 30.0, j as f32 - 30.0);
            barrel.holds(p) && units.at(p).is_some_and(|o| o.id == south)
        })
    });
    assert!(over, "the barrel passes over the unit's Silhouette");
    let (turret, hull) = (part_z(&mut app, twister, TURRET), part_z(&mut app, twister, 0));
    // The unit's body and what it carries on the ground: its overlays stay over everything.
    let zs = visual_zs(&app, south);
    let unit: Vec<f32> = zs.iter().copied().filter(|&z| z < DrawLayer::Air.base_z()).collect();
    assert!(
        !unit.is_empty() && unit.iter().all(|&z| turret > z),
        "the barrel over all of the unit: {turret} {zs:?}"
    );
    assert!(hull < visual_z(&app, south), "the hull behind the unit");
    assert!(
        turret < DrawLayer::Air.base_z() - 20.0,
        "under the shroud's clouds and the air units: {turret}"
    );
}

/// (b) A Transport standing has its ramp lowered behind it; a Peacekeeper standing on the ramp is drawn over it, and
/// the ramp over the terrain and the shadows.
#[test]
fn a_ground_part_is_drawn_under_a_unit_standing_on_it() {
    let mut app = app_with("layers");
    let at = Vec2::new(500.0, 300.0);
    let transport = spawn(&mut app, ObjectKind::SubterraneanTransport, 1, at);
    // The lowered ramp lies from the Silhouette's rear edge, 64 su behind the centre, to 93 su: the unit stands on it.
    let on = spawn(&mut app, ObjectKind::Peacekeeper, 1, at - Vec2::new(80.0, 0.0));
    app.update();
    let ramp = part_z(&mut app, transport, RAMP);
    let unit = visual_zs(&app, on);
    assert!(
        unit.iter().all(|&z| ramp < z),
        "the unit over the ramp: {ramp} {unit:?}"
    );
    assert!(ramp < part_z(&mut app, transport, BODY), "the body over its ramp");
    assert!(ramp > DrawLayer::Shadows.base_z(), "the ramp over the shadows: {ramp}");
    assert!(
        ramp < DrawLayer::GroundObjects.base_z(),
        "and under the structures: {ramp}"
    );
    assert!(
        ramp > DrawLayer::Terrain.z_at(sc_sim::map::MAX_MAP_SIDE as f32 * sc_sim::SU_PER_GU),
        "over the terrain"
    );
    assert!(reach(&app, transport).is_none(), "a ground part picks nothing");
}

/// (c) Two Twisters on one ground y, their raised barrels crossed over the gap as each aims at a Hornet between them:
/// the same barrel stays in front, the later id's, while the camera pans and the turrets follow the Hornets, moved
/// every 10 frames from over the gap, where the turrets' cells show the barrels crossed, to north of it, where they
/// show them turned north.
#[test]
fn two_crossing_raised_barrels_keep_their_order() {
    let mut app = app_with("layers");
    let (west_at, east_at) = (Vec2::new(300.0, 400.0), Vec2::new(460.0, 400.0));
    let west = spawn(&mut app, ObjectKind::Twister, 1, west_at);
    let east = spawn(&mut app, ObjectKind::Twister, 1, east_at);
    // Each Twister aims at the Hornet nearer the other, so that one Twister's fire alone wears each down.
    let hornets = [
        spawn(&mut app, ObjectKind::Hornet, 2, Vec2::new(400.0, 340.0)),
        spawn(&mut app, ObjectKind::Hornet, 2, Vec2::new(360.0, 340.0)),
    ];
    order(&mut app, 1, west, OrderKind::Attack(hornets[0]));
    order(&mut app, 1, east, OrderKind::Attack(hornets[1]));
    let swings = [[400.0, 360.0], [420.0, 340.0], [330.0, 430.0], [340.0, 420.0]];
    let mut crossed = false;
    let mut rows = BTreeSet::new();
    for frame in 0..120 {
        if frame % 10 == 0 {
            for (hornet, x) in hornets.into_iter().zip(swings[frame / 10 % 4]) {
                let command = debug(DebugCommand::SetPosition {
                    id: hornet,
                    pos: Vec2::new(x, 340.0),
                });
                app.world_mut().resource_mut::<PendingCommands>().0.push(command);
            }
        }
        app.world_mut().resource_mut::<CameraView>().center = Vec2::new(380.0 + 3.0 * frame as f32, 380.0);
        app.update();
        assert!(
            object(&app, west).pos == west_at && object(&app, east).pos == east_at,
            "the Twisters stand"
        );
        let (w, e) = (part_z(&mut app, west, TURRET), part_z(&mut app, east, TURRET));
        assert!(w < e, "frame {frame}: the later id's barrel in front: {w} {e}");
        assert!(w > DrawLayer::GroundUnits.z_at(sc_sim::map::MAX_MAP_SIDE as f32 * sc_sim::SU_PER_GU));
        rows.insert((part_row(&mut app, west, TURRET), part_row(&mut app, east, TURRET)));
        if frame % 10 == 5 {
            let (w, e) = (reach(&app, west).unwrap(), reach(&app, east).unwrap());
            crossed |= (0..60).any(|i| {
                (0..100).any(|j| {
                    let p = Vec2::new(320.0 + 2.0 * i as f32, 150.0 + 2.0 * j as f32);
                    w.holds(p) && e.holds(p)
                })
            });
        }
    }
    assert!(crossed, "the barrels crossed");
    assert!(rows.len() > 1, "the turrets turned: {rows:?}");
}

/// (d) A part declared in no layer keeps the plain order: a hull at its visual's z, a turret or a body a step above
/// the part before it; a Raptor, whose sheets declare none, in that plain order too.
#[test]
fn a_plain_part_keeps_its_z() {
    let mut app = app_with("layers");
    let twister = spawn(&mut app, ObjectKind::Twister, 1, Vec2::new(300.0, 300.0));
    let transport = spawn(&mut app, ObjectKind::SubterraneanTransport, 1, Vec2::new(600.0, 300.0));
    app.update();
    assert_eq!(part_z(&mut app, twister, 0), visual_z(&app, twister));
    let body = part_z(&mut app, transport, BODY) - visual_z(&app, transport);
    assert!((body - TURRET_Z).abs() < 1e-5, "{body}");

    let mut app = app_with("sprites");
    let raptor = spawn(&mut app, ObjectKind::Raptor, 1, Vec2::new(300.0, 300.0));
    app.update();
    let root = visual_z(&app, raptor);
    assert_eq!(part_z(&mut app, raptor, 0), root);
    assert!((part_z(&mut app, raptor, 1) - root - TURRET_Z).abs() < 1e-5);
    assert!(app.world().resource::<RaisedReaches>().0.is_empty());
}

/// (e) The Twister's turret is raised in `idle` alone: drawn in the plain order while it moves, raised again once it
/// stands.
#[test]
fn a_part_raised_in_some_animations_is_plain_in_the_others() {
    let mut app = app_with("layers");
    let at = Vec2::new(300.0, 300.0);
    let twister = spawn(&mut app, ObjectKind::Twister, 1, at);
    app.update();
    let raised = DrawLayer::RaisedParts.base_z();
    assert!(part_z(&mut app, twister, TURRET) > raised, "raised while it stands");
    order(
        &mut app,
        1,
        twister,
        OrderKind::Move(Target::Point(at + Vec2::new(300.0, 0.0))),
    );
    let mut moved = false;
    for _ in 0..60 {
        app.update();
        let unit = object(&app, twister);
        if unit.pos != unit.prev_pos {
            moved = true;
            let turret = part_z(&mut app, twister, TURRET) - visual_z(&app, twister);
            assert!((turret - TURRET_Z).abs() < 1e-5, "plain while it moves: {turret}");
            assert!(reach(&app, twister).is_none(), "and no click on its barrel");
            break;
        }
    }
    assert!(moved, "the Twister never moved");
    for _ in 0..600 {
        app.update();
        let unit = object(&app, twister);
        if unit.pos == unit.prev_pos {
            app.update();
            assert!(
                part_z(&mut app, twister, TURRET) > raised,
                "raised again once it stands"
            );
            return;
        }
    }
    panic!("the Twister never stopped");
}
