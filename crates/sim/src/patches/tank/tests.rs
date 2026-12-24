use std::collections::BTreeMap;

use super::*;

use crate::defs::test_defs::TestDef;
use crate::defs::{PoolDef, PoolStart, Refill};
use crate::ids::{ObjectId, PlayerId};
use crate::patches::{Patches, lay};
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

/// A test type's two toggles: the Shadebringer's Sludge and, beside it, one laying smoke at the same rate.
const TWO: &[ToggleDef] = &[
    ToggleDef {
        lays: PatchKind::Sludge,
        drain: 12.5,
    },
    ToggleDef {
        lays: PatchKind::Smoke,
        drain: 12.5,
    },
];

/// The Shadebringer's tank with both toggles ([`TWO`]), while the guard lives.
fn with_both() -> TestDef {
    TestDef::unit(ObjectKind::Shadebringer, |unit| {
        unit.tank = Some(TankDef {
            toggles: TWO,
            ..tank_of_design()
        });
    })
}

/// A Shadebringer of player 1 (1), standing at (300, 300), as it comes into a game, in a map of its own.
fn shadebringer() -> BTreeMap<ObjectId, Object> {
    let builder = ScenarioBuilder::new(&"..........\n".repeat(10)).spawn(
        ObjectKind::Shadebringer,
        Some(PlayerId(1)),
        SpawnAt::Point(Vec2::new(300.0, 300.0)),
    );
    let sim = Sim::new(&builder.build());
    let o = sim.object(ObjectId(1)).expect("spawned").clone();
    BTreeMap::from([(o.id, o)])
}

/// Runs the patches' step `ticks` times on `objects`, from tick 1.
fn lay_for(objects: &mut BTreeMap<ObjectId, Object>, ticks: u32) {
    let mut patches = Patches::default();
    for tick in 1..=ticks {
        lay(objects, &mut patches, ObjectId(2), tick);
    }
}

fn tank_of(objects: &BTreeMap<ObjectId, Object>) -> Tank {
    objects[&ObjectId(1)].tanks.expect("its tank")
}

/// The Shadebringer's tank in fixed point (module docs): 200 is 13 107 200; a toggle drains 25 600 a tick parked
/// (12.5 a second), so that one lasts 512 ticks from full and two 256, and 400 more for each su its unit moves in the
/// tick, 28 600 at 7.5 su (240 su/s); a Vault fills 20 480 a tick (10 a second), an empty tank in 640. A tank never
/// takes a step of nothing, however small its numbers.
#[test]
fn the_tank_s_numbers_in_fixed_point_follow_the_design() {
    let def = tank_def(ObjectKind::Shadebringer).expect("its tank");
    let sludge = toggle_def(ObjectKind::Shadebringer, PatchKind::Sludge).expect("its Sludge");
    assert_eq!(
        (capacity(def), drain(sludge, 0.0), refill(def)),
        (13_107_200, 25_600, 20_480)
    );
    assert_eq!(
        (drain(sludge, 1.0), drain(sludge, 7.5), drain(sludge, 64.0)),
        (26_000, 28_600, 51_200)
    );
    assert_eq!(
        (capacity(def) / drain(sludge, 0.0), capacity(def) / refill(def)),
        (512, 640)
    );
    assert_eq!(
        capacity(def) % drain(sludge, 0.0) + capacity(def) % refill(def),
        0,
        "exactly"
    );
    let tiny = TankDef {
        pool: PoolDef {
            refill: Refill::Service(1e-9),
            ..def.pool
        },
        ..*def
    };
    let trickle = ToggleDef { drain: 1e-9, ..*sludge };
    assert_eq!((drain(&trickle, 0.0), refill(&tiny)), (1, 1));
}

/// The Shadebringer is the one type with a tank, with Sludge's toggle alone: a new one has it full, its toggles off,
/// and no other object has one. A type whose tank starts empty has it empty.
#[test]
fn the_shadebringer_is_the_one_type_with_a_tank() {
    let with: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
        .filter(|&kind| tank_def(kind).is_some())
        .collect();
    assert_eq!(with, [ObjectKind::Shadebringer]);
    assert_eq!(fresh(ObjectKind::Shadebringer), Some(Tank::default()));
    assert_eq!(
        (fresh(ObjectKind::AssaultBike), fresh(ObjectKind::Tunnel)),
        (None, None)
    );
    assert!(toggle_def(ObjectKind::Shadebringer, PatchKind::Sludge).is_some());
    assert!(toggle_def(ObjectKind::Shadebringer, PatchKind::Smoke).is_some());
    let full = Tank::default();
    let def = tank_def(ObjectKind::Shadebringer).expect("its tank");
    assert!(!full.any_on() && !full.any_used());
    assert_eq!((full.fraction(def), full.is_empty(def)), (1.0, false));
    let _empty = TestDef::unit(ObjectKind::Shadebringer, |unit| {
        let design = tank_of_design();
        unit.tank = Some(TankDef {
            pool: PoolDef {
                start: PoolStart::Empty,
                ..design.pool
            },
            ..design
        });
    });
    let empty = fresh(ObjectKind::Shadebringer).expect("a tank");
    assert_eq!(empty.used, 13_107_200);
}

/// A tank full with its toggles off leaves its unit's hash and file alike (module docs).
#[test]
fn a_tank_full_and_off_is_left_out() {
    let hash = |tank: &Tank| {
        let mut h = StateHasher::new();
        tank.hash(&mut h);
        h.finish()
    };
    let full = Tank::default();
    assert_eq!(hash(&full), StateHasher::new().finish());
    assert_eq!(serde_json::to_string(&full).unwrap(), "{}");
    let mut used = full;
    used.used = 40_960;
    assert_ne!(hash(&used), hash(&full));
    let mut on = full;
    on.smoke.on = true;
    assert_ne!(hash(&on), hash(&full));
    let mut other = full;
    other.sludge.on = true;
    assert_ne!(hash(&on), hash(&other), "each toggle its own");
    assert_eq!(serde_json::to_string(&used).unwrap(), r#"{"used":40960}"#);
    let back: Tank = serde_json::from_str(r#"{"used":40960,"sludge":{"on":true}}"#).unwrap();
    assert_eq!(back.used, 40_960);
    assert!(back.sludge.on && !back.smoke.on);
}

/// With only Sludge on, parked, a full tank lasts 16 s: on for 511 ticks of laying, and off, empty, in the 512th.
#[test]
fn one_toggle_on_parked_empties_a_full_tank_in_16_s() {
    let mut objects = shadebringer();
    switch(objects.get_mut(&ObjectId(1)).unwrap(), PatchKind::Sludge, true);
    lay_for(&mut objects, 511);
    let tank = tank_of(&objects);
    assert!(tank.sludge.on);
    assert_eq!(tank.used, 511 * 25_600);
    lay_for(&mut objects, 1);
    let tank = tank_of(&objects);
    assert!(!tank.sludge.on && tank.sludge.laid.is_none(), "{tank:?}");
    assert_eq!(tank.used, 13_107_200);
}

/// With two toggles on, parked, a full tank lasts 8 s, each draining its own rate, and then both switch off.
#[test]
fn two_toggles_on_parked_empty_it_in_8_s_and_both_go_off() {
    let _two = with_both();
    let mut objects = shadebringer();
    let o = objects.get_mut(&ObjectId(1)).unwrap();
    switch(o, PatchKind::Sludge, true);
    switch(o, PatchKind::Smoke, true);
    lay_for(&mut objects, 255);
    let tank = tank_of(&objects);
    assert!(tank.sludge.on && tank.smoke.on);
    assert_eq!(tank.used, 255 * 2 * 25_600);
    lay_for(&mut objects, 1);
    let tank = tank_of(&objects);
    assert!(!tank.any_on(), "{tank:?}");
    assert_eq!(tank.used, 13_107_200);
    // One switched off again halfway, the other lasts the rest at its own rate alone.
    let mut objects = shadebringer();
    let o = objects.get_mut(&ObjectId(1)).unwrap();
    switch(o, PatchKind::Sludge, true);
    switch(o, PatchKind::Smoke, true);
    lay_for(&mut objects, 128);
    switch(objects.get_mut(&ObjectId(1)).unwrap(), PatchKind::Smoke, false);
    lay_for(&mut objects, 255);
    assert!(tank_of(&objects).sludge.on);
    lay_for(&mut objects, 1);
    assert!(!tank_of(&objects).any_on());
}

/// Driving at 240 su/s, its tick's move 7.5 su (`Mover::velocity`), a toggle drains 28 600 a tick: with one on, a full
/// tank empties in its 459th tick (14.3 s, 13 107 200 / 28 600 = 458.3), and with both in its 230th (7.2 s).
#[test]
fn driving_at_top_speed_one_toggle_empties_it_in_14_3_s_and_two_in_7_2_s() {
    let _two = with_both();
    for (kinds, ticks) in [(&[PatchKind::Sludge][..], 459), (&PatchKind::ALL[..], 230)] {
        let mut objects = shadebringer();
        let o = objects.get_mut(&ObjectId(1)).unwrap();
        o.mover.as_mut().expect("it moves").velocity = Vec2::new(7.5, 0.0);
        for &kind in kinds {
            switch(o, kind, true);
        }
        lay_for(&mut objects, ticks - 1);
        let tank = tank_of(&objects);
        assert!(tank.sludge.on, "{kinds:?}");
        assert_eq!(tank.used, (ticks - 1) * kinds.len() as u32 * 28_600, "{kinds:?}");
        lay_for(&mut objects, 1);
        assert!(!tank_of(&objects).any_on(), "{kinds:?}");
    }
}

/// Inside the network with a Vault, an empty tank refills in 20 s: 640 of the Vault's ticks.
#[test]
fn a_vault_refills_an_empty_tank_in_20_s() {
    let mut objects = shadebringer();
    let o = objects.get_mut(&ObjectId(1)).unwrap();
    o.tanks.as_mut().unwrap().used = 13_107_200;
    for _ in 0..639 {
        refill_tanks(o);
    }
    assert_eq!(o.tanks.unwrap().used, 20_480);
    refill_tanks(o);
    assert_eq!(o.tanks, Some(Tank::default()), "full");
}

/// Either toggle switches on with any charge left, the least of fixed point's, and neither with none.
#[test]
fn either_toggle_switches_on_with_any_charge_left() {
    let _two = with_both();
    let mut objects = shadebringer();
    let o = objects.get_mut(&ObjectId(1)).unwrap();
    o.tanks.as_mut().unwrap().used = 13_107_200;
    for kind in PatchKind::ALL {
        switch(o, kind, true);
    }
    assert!(!o.tanks.unwrap().any_on(), "empty");
    o.tanks.as_mut().unwrap().used = 13_107_199;
    for kind in PatchKind::ALL {
        let mut one = o.clone();
        switch(&mut one, kind, true);
        assert!(one.tanks.unwrap().get(kind).on, "{kind:?}");
    }
    // A tank whose least charge to switch on is 1 refuses less.
    let design = tank_of_design();
    let def = TankDef {
        pool: PoolDef {
            min: 1.0,
            ..design.pool
        },
        ..design
    };
    let mut tank = Tank {
        used: 13_107_200 - 65_535,
        ..Tank::default()
    };
    assert!(!tank.switches_on(&def));
    tank.used -= 1;
    assert!(tank.switches_on(&def));
}

/// Entering the network switches every toggle off, the tank keeping its charge.
#[test]
fn entering_the_network_switches_every_toggle_off() {
    let on = Toggle {
        on: true,
        laid: Some(Vec2::new(10.0, 20.0)),
        behind: Some(Vec2::new(-10.0, 20.0)),
    };
    let mut tank = Tank {
        used: 81_920,
        raised: 0,
        sludge: on,
        smoke: on,
    };
    assert!(tank.any_on());
    tank.switch_off();
    assert_eq!(
        tank,
        Tank {
            used: 81_920,
            ..Tank::default()
        }
    );
}

/// The Shadebringer's tank def in the built-in rules.
fn tank_of_design() -> TankDef {
    *(ObjectKind::Shadebringer.builtin_def().unit.as_ref())
        .and_then(|unit| unit.tank.as_ref())
        .expect("its tank")
}
