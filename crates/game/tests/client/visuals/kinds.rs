//! How each kind is drawn: a structure as placed with a tag, a Peacekeeper turning with its facing and a
//! Guard's square axis-aligned with only its tick turning, the Colonists' kinds with their tags, the Robo Portal's
//! machines as their diamonds turning with their facing, the Peacekeepers' tags, upright and above the command
//! indicators, a Laser Turret's barrel turning to its target, and the Shield Battery's cabin turning on its hull.

use space_crystals::command_ui::indicators::INDICATORS_Z;
use space_crystals::coords::{DrawLayer, facing_to_rotation};
use space_crystals::object_render::TurretBarrel;

use super::*;

/// A structure is drawn as placed: its footprint, turned, a little inside its edge (8 su, clear of the selection
/// frame), with a tag naming its type. In the QA map, slot 2's Barracks is turned a quarter (2 × 3 tiles, not 3 ×
/// 2). Map resources have no tag; a plate draws over the patch it covers.
#[test]
fn structures_are_drawn_as_placed_with_a_tag() {
    let mut app = headless_app(scenarios::dev_structures());
    updates(&mut app, 2);
    let objects: Vec<_> = app
        .world()
        .resource::<SimRes>()
        .objects()
        .map(|o| (o.id, o.kind, o.placement))
        .collect();
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let mut sizes = BTreeSet::new();
    for (id, kind, placement) in objects {
        let entity = visuals[&id];
        if kind.def().structure.is_none() {
            assert_eq!(tags(&app, entity), [], "{kind:?}");
            continue;
        }
        let placement = placement.unwrap();
        let half = Vec2::new(placement.w as f32, placement.h as f32) * 32.0 - 8.0;
        let (lo, hi) = mesh_bounds(&app, entity);
        assert_eq!((lo.truncate(), hi.truncate()), (-half, half), "{kind:?}");
        assert_eq!(tags(&app, entity), [(id, short_label(kind).to_string())]);
        if kind == ObjectKind::Barracks {
            sizes.insert((placement.w, placement.h));
        }
    }
    assert_eq!(sizes, BTreeSet::from([(3, 2), (2, 3)]));
    // Where the mesh of object `id` starts and ends in depth.
    let depth = |id| {
        let anchor = app.world().get::<Transform>(visuals[&id]).unwrap().translation.z;
        let (lo, hi) = mesh_bounds(&app, visuals[&id]);
        (anchor + lo.z, anchor + hi.z)
    };
    let sim = app.world().resource::<SimRes>();
    let plates: Vec<_> = sim
        .objects()
        .filter(|o| o.kind == ObjectKind::ExtractionPlate)
        .collect();
    assert_eq!(plates.len(), 2);
    for plate in plates {
        let covered = |o: &&sc_sim::Object| o.kind == ObjectKind::CrystalPatch && o.placement == plate.placement;
        let patch = sim.objects().find(covered).unwrap();
        assert!(depth(plate.id).0 > depth(patch.id).1, "the plate over its patch");
    }
}

/// A Peacekeeper's visual turns with its facing. A Guard's square stays axis-aligned like its collision box, and only
/// its facing tick turns.
#[test]
fn a_guards_square_stays_axis_aligned_and_only_its_tick_turns() {
    let mut app = headless_app(small_scenario());
    app.update();
    let spawn = |kind, at| {
        debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(1)),
            at: SpawnAt::Point(at),
            orientation: Default::default(),
        })
    };
    let move_to = |id, to| PlayerCommand {
        player: PlayerId(1),
        command: Command::Order {
            units: vec![ObjectId(id)],
            kind: OrderKind::Move(Target::Point(to)),
            queue: false,
        },
    };
    let pending = |app: &mut App, command| app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    pending(&mut app, spawn(ObjectKind::Guard, Vec2::new(100.0, 650.0)));
    pending(&mut app, spawn(ObjectKind::Peacekeeper, Vec2::new(100.0, 560.0)));
    app.update();
    let (guard, pk) = (5, 6);
    pending(&mut app, move_to(guard, Vec2::new(500.0, 740.0)));
    pending(&mut app, move_to(pk, Vec2::new(500.0, 660.0)));
    updates(&mut app, 12);

    // Where local +x points after a visual's rotation, against the sim facing it should show.
    let facing = |app: &App, id: u32| {
        let o = app.world().resource::<SimRes>().object(ObjectId(id)).unwrap();
        assert!((o.prev_facing - o.facing).abs() < 1e-4, "unit {id} goes straight on");
        assert!(o.facing.abs() > 0.1, "unit {id} faces down-right: {}", o.facing);
        Vec3::new(o.facing.cos(), -o.facing.sin(), 0.0)
    };
    let front = |transform: &Transform| transform.rotation * Vec3::X;
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let body = |app: &App, id: u32| *app.world().get::<Transform>(visuals[&ObjectId(id)]).unwrap();
    assert!(
        front(&body(&app, pk)).distance(facing(&app, pk)) < 1e-3,
        "the Peacekeeper turns"
    );
    assert_eq!(body(&app, guard).rotation, Quat::IDENTITY, "the Guard's square doesn't");
    let mut ticks = app.world_mut().query::<(&FacingTick, &Transform, &ChildOf)>();
    let tick: Vec<_> = ticks
        .iter(app.world())
        .map(|(t, transform, parent)| (t.0, *transform, parent.0))
        .collect();
    assert_eq!(tick.len(), 1, "only the Guard has a separate tick");
    let (of, transform, parent) = tick[0];
    assert_eq!((of, parent), (ObjectId(guard), visuals[&ObjectId(guard)]));
    assert!(front(&transform).distance(facing(&app, guard)) < 1e-3, "its tick turns");
}

/// A Laser Turret, a structure that attacks, is drawn as a structure is, its 1 × 1
/// footprint unturned with its tag ("LT"), with a head on its roof and a barrel of its own (`TurretBarrel`,
/// `object_render::turret`; placeholders) that turns with the turret's facing, which the sim turns at once
/// to what it fires at: it picks its own target. Player 1's turret stands in its Tunnel's
/// area, where alone it is active; player 2's Peacekeeper, holding south-east of it within its
/// Range, draws its fire: the turret rises, and the barrel points at it.
#[test]
fn a_laser_turrets_barrel_turns_to_its_target() {
    let mut app = headless_app(scenarios::empty(16, 12));
    app.update();
    let spawn = |kind, owner, at| {
        debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(owner)),
            at,
            orientation: Default::default(),
        })
    };
    let pending = |app: &mut App, command| app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    // The Tunnel's Tier 1 area, (0, 4) to (7, 11), takes in the turret's tile.
    pending(
        &mut app,
        spawn(ObjectKind::Tunnel, 1, SpawnAt::Tile(TilePos::new(2, 6))),
    );
    let turret_at = SpawnAt::Tile(TilePos::new(5, 5)); // centred on (352, 352)
    pending(&mut app, spawn(ObjectKind::LaserTurret, 1, turret_at));
    pending(
        &mut app,
        spawn(ObjectKind::Peacekeeper, 2, SpawnAt::Point(Vec2::new(544.0, 480.0))),
    );
    app.update();
    let id_of = |app: &App, kind| {
        let sim = app.world().resource::<SimRes>();
        sim.objects().find(|o| o.kind == kind).expect("spawned").id
    };
    let (turret, target) = (
        id_of(&app, ObjectKind::LaserTurret),
        id_of(&app, ObjectKind::Peacekeeper),
    );
    let hold = PlayerCommand {
        player: PlayerId(2),
        command: Command::Order {
            units: vec![target],
            kind: OrderKind::Hold,
            queue: false,
        },
    };
    pending(&mut app, hold);
    updates(&mut app, 30);

    let sim = app.world().resource::<SimRes>();
    let (o, aimed_at) = (sim.object(turret).unwrap(), sim.object(target).unwrap());
    let aim = o.attack.as_ref().and_then(|attack| attack.target);
    assert_eq!(aim, Some(target), "it fires at the Peacekeeper");
    let to = aimed_at.pos - o.pos;
    assert!((o.facing - to.y.atan2(to.x)).abs() < 1e-3, "it faces it: {}", o.facing);
    assert_eq!(o.prev_facing, o.facing, "and holds still");
    let facing = Vec3::new(o.facing.cos(), -o.facing.sin(), 0.0);
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let entity = visuals[&turret];
    assert_eq!(tags(&app, entity), [(turret, "LT".to_string())]);
    assert_eq!(app.world().get::<Transform>(entity).unwrap().rotation, Quat::IDENTITY);
    let mut barrels = app.world_mut().query::<(&TurretBarrel, &Transform, &ChildOf)>();
    let barrels: Vec<_> = (barrels.iter(app.world()))
        .map(|(barrel, transform, parent)| (barrel.0, *transform, parent.0))
        .collect();
    let [(of, transform, parent)] = barrels.as_slice() else {
        panic!("one barrel: {barrels:?}");
    };
    assert_eq!((*of, *parent), (turret, entity));
    let front = transform.rotation * Vec3::X;
    assert!(front.distance(facing) < 1e-3, "the barrel points at it: {front}");
}

/// A pop-up Laser Turret (`factions/syndicate/structures/laser_turret.md > Pop-up turret`,
/// `object_render::turret`; placeholders), always one: there is no upright form. Inside its owner's Tunnel Area with no
/// target it is underground from its first tick: its visual is an
/// outline with its tag and no barrel. When player 2's Peacekeeper appears in its Range it rises: a visual made anew,
/// the raised body, from its first rising frame, with a barrel that already points at the target and grows to its
/// whole length over the rise.
#[test]
fn a_popup_turret_is_an_outline_while_lowered_and_its_barrel_comes_out_as_it_rises() {
    let mut app = headless_app(scenarios::empty(24, 16));
    app.update();
    let spawn = |kind, owner, at| {
        debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(owner)),
            at,
            orientation: Default::default(),
        })
    };
    let pending = |app: &mut App, command| app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    // The Tunnel's Tier 1 area is (4, 4) to (11, 11); the turret on its east edge, centred on (736, 480).
    pending(
        &mut app,
        spawn(ObjectKind::Tunnel, 1, SpawnAt::Tile(TilePos::new(6, 6))),
    );
    pending(
        &mut app,
        spawn(ObjectKind::LaserTurret, 1, SpawnAt::Tile(TilePos::new(11, 7))),
    );
    app.update();
    let turret = {
        let sim = app.world().resource::<SimRes>();
        let found = sim.objects().find(|o| o.kind == ObjectKind::LaserTurret);
        found.expect("spawned").id
    };
    let barrels = |app: &mut App| -> Vec<(ObjectId, Transform)> {
        let mut barrels = app.world_mut().query::<(&TurretBarrel, &Transform)>();
        (barrels.iter(app.world())).map(|(barrel, t)| (barrel.0, *t)).collect()
    };
    let state = |app: &App| app.world().resource::<SimRes>().object(turret).unwrap().popup;
    assert_eq!(state(&app), Some(sc_sim::popup::PopUp::LOWERED), "as the game finds it");
    assert_eq!(barrels(&mut app), [], "no barrel underground");
    updates(&mut app, 45);
    assert_eq!(state(&app), Some(sc_sim::popup::PopUp::LOWERED));
    let lowered = app.world().resource::<ObjectVisuals>().by_id[&turret];
    assert_eq!(barrels(&mut app), [], "still none");
    assert_eq!(tags(&app, lowered), [(turret, "LT".to_string())]);
    // An enemy 3 tiles east of it.
    pending(
        &mut app,
        spawn(
            ObjectKind::Peacekeeper,
            2,
            SpawnAt::Point(Vec2::new(736.0 + 224.0, 480.0)),
        ),
    );
    updates(&mut app, 8);
    assert!(
        matches!(state(&app), Some(sc_sim::popup::PopUp::Rising(_))),
        "{:?}",
        state(&app)
    );
    let rising = app.world().resource::<ObjectVisuals>().by_id[&turret];
    assert_ne!(rising, lowered, "the raised body, a new visual");
    let [(of, transform)] = barrels(&mut app)[..] else {
        panic!("one barrel");
    };
    assert_eq!(of, turret);
    assert!(
        (transform.rotation * Vec3::X).distance(Vec3::X) < 1e-3,
        "it points east, at its target"
    );
    assert!(
        transform.scale.x > 0.25 && transform.scale.x < 1.0,
        "part of the way out: {}",
        transform.scale.x
    );
    updates(&mut app, 16);
    assert!(matches!(state(&app), Some(sc_sim::popup::PopUp::Raised { .. })));
    assert_eq!(barrels(&mut app)[0].1.scale, Vec3::ONE, "all the way out");
    assert_eq!(
        app.world().resource::<ObjectVisuals>().by_id[&turret],
        rising,
        "the same visual"
    );
}

/// A unit with a turret (the Seeker's: all the way round, 12° a frame; `object_render::turret`) carries a
/// barrel on its body, turned to its turret's facing, which turns on the base's: idle, the Seeker engages a Drone of
/// player 2's due south of it, in range, and its turret turns to it while its base goes on facing east. Its body, which
/// turns with its facing as its Silhouette does (88 × 60), faces east, its facing tick drawn on it (no
/// `FacingTick` of its own); its barrel points south.
#[test]
fn a_units_turret_barrel_turns_on_its_base() {
    let mut app = headless_app(scenarios::empty(16, 12));
    app.update();
    let spawn = |kind, owner, at| {
        debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(owner)),
            at: SpawnAt::Point(at),
            orientation: Default::default(),
        })
    };
    let pending = |app: &mut App, command| app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    pending(&mut app, spawn(ObjectKind::Seeker, 1, Vec2::new(320.0, 320.0)));
    pending(&mut app, spawn(ObjectKind::Drone, 2, Vec2::new(320.0, 480.0)));
    app.update();
    let seeker = {
        let sim = app.world().resource::<SimRes>();
        sim.objects()
            .find(|o| o.kind == ObjectKind::Seeker)
            .expect("spawned")
            .id
    };
    let aim = |app: &App| {
        let o = app.world().resource::<SimRes>().object(seeker).unwrap();
        (sc_sim::combat::turret_facing(o).unwrap(), o.facing)
    };
    let south = std::f32::consts::FRAC_PI_2;
    for _ in 0..40 {
        if (aim(&app).0 - south).abs() < 1e-4 {
            break;
        }
        app.update();
    }
    assert_eq!(aim(&app), (south, 0.0), "its turret faces the Drone, its base east");
    app.update();
    let entity = app.world().resource::<ObjectVisuals>().by_id[&seeker];
    assert_eq!(app.world().get::<Transform>(entity).unwrap().rotation, Quat::IDENTITY);
    let front = |transform: &Transform| transform.rotation * Vec3::X;
    let mut barrels = app.world_mut().query::<(&TurretBarrel, &Transform, &ChildOf)>();
    let barrels: Vec<_> = (barrels.iter(app.world()))
        .map(|(barrel, transform, parent)| (barrel.0, *transform, parent.0))
        .collect();
    let [(of, transform, parent)] = barrels.as_slice() else {
        panic!("one barrel: {barrels:?}");
    };
    assert_eq!((*of, *parent), (seeker, entity));
    assert!(
        front(transform).distance(Vec3::NEG_Y) < 1e-3,
        "the barrel points south: {}",
        front(transform)
    );
    let mut ticks = app.world_mut().query::<&FacingTick>();
    assert!(
        !ticks.iter(app.world()).any(|t| t.0 == seeker),
        "its tick is on its body, which turns"
    );
}

/// The Shield Battery's cabin, its cast source (`sc_sim::cast_source`), is drawn as a unit's turret is, its barrel
/// turned to the cabin's facing, not the hull's: an Overcharge on its own Rifle Legionnaire 2 grid units behind it
/// turns the cabin round toward the west while the hull goes on facing east; just after the cast has gone off, the
/// cabin swinging back to the front is still turned well away from the hull, and its barrel points the cabin's way,
/// within the one tick's turn (180° a second) it is interpolated over, far from the hull's.
#[test]
fn the_shield_batterys_cabin_is_drawn_turning_on_its_hull() {
    let mut app = headless_app(scenarios::empty(16, 12));
    app.update();
    let spawn = |kind, at| {
        debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(1)),
            at: SpawnAt::Point(at),
            orientation: Default::default(),
        })
    };
    let pending = |app: &mut App, command| app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    pending(&mut app, spawn(ObjectKind::ShieldBattery, Vec2::new(320.0, 320.0)));
    pending(&mut app, spawn(ObjectKind::RifleLegionnaire, Vec2::new(192.0, 320.0)));
    app.update();
    let find = |app: &App, kind| {
        let sim = app.world().resource::<SimRes>();
        sim.objects().find(|o| o.kind == kind).expect("spawned").id
    };
    let (battery, rifle) = (
        find(&app, ObjectKind::ShieldBattery),
        find(&app, ObjectKind::RifleLegionnaire),
    );
    let cast = Command::Ability {
        units: vec![battery],
        ability: sc_sim::Ability::CastOn {
            spell: sc_sim::defs::OnUnitEffect::Overcharge,
            target: rifle,
        },
    };
    pending(
        &mut app,
        PlayerCommand {
            player: PlayerId(1),
            command: cast,
        },
    );
    let cast_on = |app: &App| {
        let sim = app.world().resource::<SimRes>();
        sim.object(rifle).and_then(|o| o.max_shields()) > Some(15.0)
    };
    for _ in 0..80 {
        if cast_on(&app) {
            break;
        }
        app.update();
    }
    assert!(cast_on(&app), "the Overcharge went off");
    app.update();
    app.update();
    let (cabin, hull) = {
        let o = app.world().resource::<SimRes>().object(battery).unwrap();
        (sc_sim::combat::turret_facing(o).unwrap(), o.facing)
    };
    assert_eq!(hull, 0.0, "its hull faces east");
    assert!(
        sc_sim::math::wrap_angle(cabin - hull).abs() > 2.0,
        "the cabin turned toward the west: {cabin}"
    );
    let entity = app.world().resource::<ObjectVisuals>().by_id[&battery];
    assert_eq!(app.world().get::<Transform>(entity).unwrap().rotation, Quat::IDENTITY);
    let mut barrels = app.world_mut().query::<(&TurretBarrel, &Transform, &ChildOf)>();
    let barrels: Vec<_> = (barrels.iter(app.world()))
        .filter(|(barrel, ..)| barrel.0 == battery)
        .map(|(_, transform, parent)| (*transform, parent.0))
        .collect();
    let [(transform, parent)] = barrels.as_slice() else {
        panic!("one barrel: {barrels:?}");
    };
    assert_eq!(*parent, entity);
    let front = transform.rotation * Vec3::X;
    let way = |facing| space_crystals::coords::facing_to_rotation(facing) * Vec3::X;
    let tick_turn = std::f32::consts::PI / sc_sim::TICKS_PER_SECOND as f32;
    assert!(
        front.angle_between(way(cabin)) < tick_turn + 1e-3,
        "the barrel points the cabin's way: {front}, not {}",
        way(cabin)
    );
    assert!(front.angle_between(way(hull)) > 1.5, "not the hull's: {front}");
}

/// The unit tags among `entity`'s children: whose they are, and what they say.
fn unit_tags(app: &App, entity: Entity) -> Vec<(ObjectId, String)> {
    let world = app.world();
    let Some(children) = world.get::<Children>(entity) else {
        return Vec::new();
    };
    let tag = |child| Some((world.get::<UnitTag>(child)?.0, world.get::<Text2d>(child)?.0.clone()));
    children.iter().filter_map(tag).collect()
}

/// The Colonists' kinds, placeholders until the art direction: a structure is its footprint with
/// a tag naming its type, as the GDO's are. A unit is its Silhouette's size (the Drone's 36 su square turned 45°, a
/// Legionnaire's round one), a square for a Legionnaire and its diamond for the Drone, with a tag naming its type;
/// moving off at an angle, a Legionnaire's body stays axis-aligned and only its own facing tick turns, and the Drone's
/// diamond turns with its facing, its tick drawn on it.
#[test]
fn the_colonists_kinds_are_drawn_with_tags() {
    let mut app = headless_app(scenarios::empty(40, 12));
    app.update();
    let kinds = [
        ObjectKind::Drone,
        ObjectKind::Beacon,
        ObjectKind::EgressNode,
        ObjectKind::RoboPortal,
        ObjectKind::BioPortal,
        ObjectKind::SabreLegionnaire,
        ObjectKind::RifleLegionnaire,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let tile = TilePos::new(1 + 5 * i as i32, 2);
        let at = if kind.def().unit.is_some() {
            SpawnAt::Point(tile.center())
        } else {
            SpawnAt::Tile(tile)
        };
        let spawn = debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(1)),
            at,
            orientation: Default::default(),
        });
        app.world_mut().resource_mut::<PendingCommands>().0.push(spawn);
    }
    app.update();
    let units = [1, 6, 7].map(ObjectId);
    let go = PlayerCommand {
        player: PlayerId(1),
        command: Command::Order {
            units: units.to_vec(),
            kind: OrderKind::Move(Target::Point(Vec2::new(1800.0, 700.0))),
            queue: false,
        },
    };
    app.world_mut().resource_mut::<PendingCommands>().0.push(go);
    updates(&mut app, 8);
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let objects: Vec<_> = app
        .world()
        .resource::<SimRes>()
        .objects()
        .map(|o| (o.id, o.kind, o.placement, o.facing))
        .collect();
    assert_eq!(objects.len(), kinds.len());
    for (id, kind, placement, facing) in objects {
        let entity = visuals[&id];
        let label = short_label(kind).to_string();
        let (lo, hi) = mesh_bounds(&app, entity);
        if let Some(placement) = placement {
            let half = Vec2::new(placement.w as f32, placement.h as f32) * 32.0 - 8.0;
            assert_eq!((lo.truncate(), hi.truncate()), (-half, half), "{kind:?}");
            assert_eq!(
                (tags(&app, entity), unit_tags(&app, entity)),
                (vec![(id, label)], vec![])
            );
            continue;
        }
        assert!(
            units.contains(&id) && facing.abs() > 0.1,
            "{kind:?} faces down-right: {facing}"
        );
        let half = kind.def().half_extents().expect("a Silhouette");
        let body = app.world().get::<Transform>(entity).unwrap();
        if kind == ObjectKind::Drone {
            // Its diamond's corners, its tick 5 su past the leading one.
            let tip = Vec2::new(half.x + 5.0, half.y);
            assert!((lo.truncate() + half).abs().max_element() < 1e-3, "{kind:?}: {lo}");
            assert!((hi.truncate() - tip).abs().max_element() < 1e-3, "{kind:?}: {hi}");
            assert!(
                body.rotation.angle_between(facing_to_rotation(facing)) < 1e-3,
                "{kind:?}"
            );
        } else {
            assert_eq!((lo.truncate(), hi.truncate()), (-half, half), "{kind:?}");
            assert_eq!(body.rotation, Quat::IDENTITY, "{kind:?}");
        }
        assert_eq!(
            (tags(&app, entity), unit_tags(&app, entity)),
            (vec![], vec![(id, label)])
        );
    }
    let mut ticks = app.world_mut().query::<(&FacingTick, &ChildOf)>();
    let ticks: BTreeSet<_> = ticks.iter(app.world()).map(|(t, parent)| (t.0, parent.0)).collect();
    let tick_of = |id: &ObjectId| (*id, visuals[id]);
    let own: BTreeSet<_> = units[1..].iter().map(tick_of).collect();
    assert_eq!(ticks, own, "the Legionnaires' own ticks");
}

/// The Robo Portal's machines, the Drone, the Observer and the Transporter, fly corner first
/// (`factions/colonists/units/drone.md > Silhouette`): each placeholder body is its Silhouette's diamond (the own
/// Observer's, always invisible, its outline), a square turned 45° whose corners lie on its own axes, half the
/// square's diagonal out (25.46 su for the Drone's and the Observer's 36 su square, 33.94 for the Transporter's 48),
/// nothing of it beyond but its facing tick, and it turns with its unit's facing: sent north-east, each lies at −45°.
#[test]
fn the_robo_portal_machines_are_drawn_as_their_diamonds() {
    let mut app = headless_app(scenarios::empty(40, 12));
    app.update();
    let kinds = [ObjectKind::Drone, ObjectKind::Observer, ObjectKind::Transporter];
    for (i, kind) in kinds.into_iter().enumerate() {
        let spawn = debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(1)),
            at: SpawnAt::Point(TilePos::new(3 + 5 * i as i32, 8).center()),
            orientation: Default::default(),
        });
        app.world_mut().resource_mut::<PendingCommands>().0.push(spawn);
    }
    app.update();
    let units = vec![ObjectId(1), ObjectId(2), ObjectId(3)];
    for &id in &units {
        let from = app.world().resource::<SimRes>().object(id).unwrap().pos;
        let go = PlayerCommand {
            player: PlayerId(1),
            command: Command::Order {
                units: vec![id],
                kind: OrderKind::Move(Target::Point(from + Vec2::new(480.0, -480.0))),
                queue: false,
            },
        };
        app.world_mut().resource_mut::<PendingCommands>().0.push(go);
    }
    updates(&mut app, 12);
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    for id in units {
        let o = app.world().resource::<SimRes>().object(id).unwrap();
        let (kind, facing) = (o.kind, o.facing);
        assert!(kind.def().corner_first(), "{kind:?}");
        assert!(
            (facing + std::f32::consts::FRAC_PI_4).abs() < 0.02,
            "{kind:?} faces north-east: {facing}"
        );
        let entity = visuals[&id];
        let handle = &app.world().get::<Mesh2d>(entity).expect("a mesh").0;
        let mesh = app.world().resource::<Assets<Mesh>>().get(handle).unwrap();
        let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("a 2D mesh has positions");
        };
        // All but its facing tick, which lies at z 0.002 (`object_render::units`).
        let body: Vec<Vec2> = (positions.iter())
            .filter(|p| p[2] != 0.002)
            .map(|p| Vec2::new(p[0], p[1]))
            .collect();
        let r = kind.def().half_extents().unwrap().x;
        let corners = [
            Vec2::new(r, 0.0),
            Vec2::new(0.0, r),
            Vec2::new(-r, 0.0),
            Vec2::new(0.0, -r),
        ];
        for corner in corners {
            assert!(body.iter().any(|v| v.distance(corner) < 1e-3), "{kind:?}: {body:?}");
        }
        assert!(
            body.iter().all(|v| v.x.abs() + v.y.abs() <= r + 1e-3),
            "{kind:?}: inside it: {body:?}"
        );
        let body = app.world().get::<Transform>(entity).unwrap();
        assert!(
            body.rotation.angle_between(facing_to_rotation(facing)) < 1e-3,
            "{kind:?} turns with its facing"
        );
    }
}

/// The Peacekeeper's two types carry tags of their own, `PK` and `PS` (a unit is drawn
/// by its form, and the two share their round body), which stay upright while the body
/// turns with its facing. And a unit's tag draws above the command indicators, so that no marker on the unit hides
/// it (such as the Bio Portal's rally marker on a Rifle Legionnaire), and in its unit's y order.
#[test]
fn the_peacekeepers_tags_stay_upright_above_the_indicators() {
    let mut app = headless_app(small_scenario());
    app.update();
    let kinds = [ObjectKind::Peacekeeper, ObjectKind::PeacekeeperShielded];
    for (kind, y) in kinds.into_iter().zip([560.0, 650.0]) {
        let spawn = debug(DebugCommand::Spawn {
            kind,
            owner: Some(PlayerId(1)),
            at: SpawnAt::Point(Vec2::new(100.0, y)),
            orientation: Default::default(),
        });
        app.world_mut().resource_mut::<PendingCommands>().0.push(spawn);
    }
    app.update();
    let ids = [5, 6].map(ObjectId);
    let go = PlayerCommand {
        player: PlayerId(1),
        command: Command::Order {
            units: ids.to_vec(),
            kind: OrderKind::Move(Target::Point(Vec2::new(500.0, 740.0))),
            queue: false,
        },
    };
    app.world_mut().resource_mut::<PendingCommands>().0.push(go);
    updates(&mut app, 12);

    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let mut tags = app.world_mut().query::<(&UnitTag, &GlobalTransform)>();
    let tags: Vec<(ObjectId, GlobalTransform)> = tags.iter(app.world()).map(|(tag, at)| (tag.0, *at)).collect();
    let mut zs = Vec::new();
    for (id, label) in ids.into_iter().zip(["PK", "PS"]) {
        let entity = visuals[&id];
        assert_eq!(unit_tags(&app, entity), [(id, label.to_string())]);
        let body = app.world().get::<GlobalTransform>(entity).unwrap();
        let (_, tag) = tags.iter().find(|(of, _)| *of == id).unwrap();
        assert!(
            body.rotation().angle_between(Quat::IDENTITY) > 0.1,
            "{label}'s body turns"
        );
        assert!(
            tag.rotation().angle_between(Quat::IDENTITY) < 1e-4,
            "{label}'s tag doesn't"
        );
        assert!(
            tag.translation().z > DrawLayer::Overlays.base_z() + INDICATORS_Z,
            "{label}"
        );
        zs.push(tag.translation().z);
    }
    assert!(
        zs[1] > zs[0],
        "y-sorted: the southern unit's tag over the northern one's"
    );
}
