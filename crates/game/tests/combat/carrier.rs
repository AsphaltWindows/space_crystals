//! The Carrier's passenger pips (`factions/colonists/units/carrier.md > Charging`): to its owner, each pip shows its
//! Talon's health and its Charged mark, longest aboard first (`HpBar::aboard`); and its aura's ring.

use super::*;

/// Sets object `id`'s HP to `hp`, as damage would: the sim is replaced by an edited state dump of itself, since no
/// command sets HP. A replaced sim starts the selection over: select after this.
fn set_hp(app: &mut App, id: ObjectId, hp: f32) {
    let mut state = serde_json::to_value(app.world().resource::<SimRes>().sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let object = objects.iter_mut().find(|o| o["id"] == id.0).expect("in the game");
    object["hp"] = hp.into();
    let sim = serde_json::from_value(state).unwrap();
    app.world_mut().resource_mut::<SimRes>().replace(sim);
    app.update();
}

/// `player`'s `talon` enters `carrier`; frames run until `carrier` holds `aboard` passengers.
fn board(app: &mut App, player: PlayerId, talon: ObjectId, carrier: ObjectId, aboard: usize) {
    let enter = Command::Order {
        units: vec![talon],
        kind: OrderKind::Enter(carrier),
        queue: false,
    };
    submit(app, player, enter);
    let until = tick(app) + 400;
    while app.world().resource::<SimRes>().passengers(carrier).len() < aboard {
        assert!(tick(app) < until, "{talon:?} boards {carrier:?}");
        let next = tick(app) + 1;
        run_until(app, next);
    }
}

/// Player 1's Carrier (1) takes in its Talon 3, unhurt, and then Talon 2, at half its HP: its pips show their health
/// in that order, 1 and then about 0.5 (its repair aboard starts as it boards), beside its places taken. Player 2's
/// Carrier (4), with its Talon (5) aboard, which player 1 sees and selects, shows player 1 no pips
/// (`systems/mechanics/carrying.md > Passengers`).
#[test]
fn a_carriers_pips_show_each_talons_health_to_its_owner() {
    let (carrier, hurt, unhurt) = (ObjectId(1), ObjectId(2), ObjectId(3));
    let (enemy_carrier, enemy_talon) = (ObjectId(4), ObjectId(5));
    let mut app = headless_app();
    submit(
        &mut app,
        P1,
        Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    );
    app.update();
    spawn(&mut app, ObjectKind::Carrier, P1, Vec2::new(300.0, 300.0));
    spawn(&mut app, ObjectKind::Talon, P1, Vec2::new(300.0, 420.0));
    spawn(&mut app, ObjectKind::Talon, P1, Vec2::new(380.0, 420.0));
    spawn(&mut app, ObjectKind::Carrier, P2, Vec2::new(520.0, 300.0));
    spawn(&mut app, ObjectKind::Talon, P2, Vec2::new(520.0, 420.0));
    app.update();
    let full = app
        .world()
        .resource::<SimRes>()
        .object(hurt)
        .and_then(|o| o.hp)
        .expect("a Talon's HP");
    set_hp(&mut app, hurt, full / 2.0);
    board(&mut app, P2, enemy_talon, enemy_carrier, 1);
    board(&mut app, P1, unhurt, carrier, 1);
    board(&mut app, P1, hurt, carrier, 2);
    let selected = Selection::new([(carrier, ObjectKind::Carrier), (enemy_carrier, ObjectKind::Carrier)]);
    app.world_mut().resource_mut::<ControlStates>().of_mut(P1).selection = selected;
    let shown: Vec<_> = (bars(&app).iter())
        .map(|bar| {
            let health = bar.aboard.map(|aboard| aboard.health().to_vec());
            (bar.passengers.map(|(taken, _)| taken), health)
        })
        .collect();
    let [(Some(2), Some(health)), (None, None)] = &shown[..] else {
        panic!("{shown:?}")
    };
    assert!(health[0] == 1.0 && (0.5..0.52).contains(&health[1]), "{health:?}");
}

/// The pips' Charged marks (`factions/colonists/units/carrier.md > Charging`): player 1's Carrier (1) takes in its
/// Talons 2 and then 3, unhurt, and charges one at a time: once the first is Charged, its pip is marked and the
/// second's not yet; both are, once the second is.
#[test]
fn a_carriers_pips_mark_each_charged_talon() {
    let carrier = ObjectId(1);
    let mut app = headless_app();
    submit(
        &mut app,
        P1,
        Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    );
    app.update();
    spawn(&mut app, ObjectKind::Carrier, P1, Vec2::new(300.0, 300.0));
    spawn(&mut app, ObjectKind::Talon, P1, Vec2::new(300.0, 420.0));
    spawn(&mut app, ObjectKind::Talon, P1, Vec2::new(380.0, 420.0));
    app.update();
    board(&mut app, P1, ObjectId(2), carrier, 1);
    board(&mut app, P1, ObjectId(3), carrier, 2);
    let selected = Selection::new([(carrier, ObjectKind::Carrier)]);
    app.world_mut().resource_mut::<ControlStates>().of_mut(P1).selection = selected;
    let charged = |app: &App| -> Vec<bool> { bars(app)[0].aboard.expect("its pips").charged().to_vec() };
    let wait_for = |app: &mut App, marks: [bool; 2]| {
        let until = tick(app) + 600;
        while charged(app) != marks {
            assert!(tick(app) < until, "the marks {marks:?}, at {:?}", charged(app));
            let next = tick(app) + 1;
            run_until(app, next);
        }
    };
    wait_for(&mut app, [true, false]);
    wait_for(&mut app, [true, true]);
}

/// The Carrier's Shield Regeneration Aura (`factions/colonists/units/carrier.md > Shield Regeneration Aura`) shows
/// as the Shield Battery's field does (`combat_effects::stasis_looks`): a ring round player 1's Carrier as wide as its
/// aura reaches, in its owner's colour.
#[test]
fn a_carriers_aura_shows_its_ring() {
    use space_crystals::combat_effects::stasis_looks::field_rings;
    let mut app = headless_app();
    spawn(&mut app, ObjectKind::Carrier, P1, Vec2::new(300.0, 300.0));
    app.update();
    app.update();
    let sim = app.world().resource::<SimRes>();
    let rings = field_rings(sim, &Sight::new(sim, P1, true), 1.0);
    let aura = sc_sim::regeneration_aura::def_of(ObjectKind::Carrier).expect("its aura");
    let shown: Vec<_> = rings.iter().map(|ring| (ring.radius, ring.color)).collect();
    assert_eq!(shown, [(aura.radius * SU_PER_GU, player_color(Some(P1)))]);
}

/// A Star Portal's rally point on an own Carrier (`factions/colonists/units/carrier.md > Rally into the Carrier`):
/// player 1's portal (2), selected, shows its marker on the Carrier (1), as on any own object. A Talon it delivers
/// aboard was never on the map: its `Boarded`, shown before whoever sees the Carrier, plays with no entity of its own
/// to animate, and the frames run on.
#[test]
fn a_star_portals_rally_on_a_carrier_marks_it_and_a_delivered_talons_boarding_plays() {
    use sc_sim::{ProductionCommand, Target};
    use space_crystals::command_ui::indicators::{Indicator, MOVE_COLOR, RallyIndicator, rally_indicators};
    let (carrier, portal) = (ObjectId(1), ObjectId(2));
    let mut app = headless_app();
    spawn(&mut app, ObjectKind::Carrier, P1, Vec2::new(300.0, 300.0));
    let portal_spawn = DebugCommand::Spawn {
        kind: ObjectKind::StarPortal,
        owner: Some(P1),
        at: SpawnAt::Tile(TilePos::new(10, 6)),
        orientation: Default::default(),
    };
    submit(&mut app, P1, Command::Debug(portal_spawn));
    app.update();
    let rally = Command::Production {
        objects: vec![portal],
        command: ProductionCommand::SetRally(Target::Object(carrier)),
    };
    submit(&mut app, P1, rally);
    app.update();
    app.update();
    let selected = Selection::new([(portal, ObjectKind::StarPortal)]);
    app.world_mut().resource_mut::<ControlStates>().of_mut(P1).selection = selected;
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let rallies = rally_indicators(sim, &Sight::new(sim, P1, true), world.resource::<ControlStates>());
    let marker = Indicator::Object {
        id: carrier,
        color: MOVE_COLOR,
    };
    assert_eq!(
        rallies,
        [RallyIndicator {
            producer: portal,
            marker
        }]
    );

    let delivered = ObjectId(99);
    sim_event(
        &mut app,
        SimEvent::Boarded {
            unit: delivered,
            carrier,
        },
    );
    let until = tick(&app) + 3;
    run_until(&mut app, until);
    assert!(
        app.world().resource::<SimRes>().object(delivered).is_none(),
        "never on the map"
    );
}
