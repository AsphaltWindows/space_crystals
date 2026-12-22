use super::*;
use crate::defs::{AreaAbility, Effect, Job, MovementAttrs, ObjectKind, ProductionDef, Ratio, StockDef, Tech};

/// The built-in rules with `change` made: what [`Ruleset::check`] says of them, by entry, field and why.
fn checked(change: &dyn Fn(&mut Ruleset)) -> Option<(&'static str, &'static str, &'static str)> {
    let mut rules = Ruleset::builtin();
    change(&mut rules);
    (rules.check()).map(|invalid| (invalid.field.entry, invalid.field.field, invalid.why))
}

fn max_speed(rules: &mut Ruleset, kind: ObjectKind) -> &mut f32 {
    match &mut rules.defs.get_mut(kind).unit.as_mut().expect("a unit").movement {
        MovementAttrs::TurnRate { max_speed, .. }
        | MovementAttrs::Stride { max_speed, .. }
        | MovementAttrs::SpeedTurnRadius { max_speed, .. } => max_speed,
        other => panic!("{kind:?} moves by {other:?}"),
    }
}

/// The built-in rules pass, and so does a number changed within its sign: a Peacekeeper's Damage of 100, its speed
/// halved, a Recruit's armour of 0 raised to 2, and the one negative tunable more negative.
#[test]
fn numbers_may_change_within_their_signs() {
    assert_eq!(Ruleset::builtin().check(), None);
    assert_eq!(
        checked(&|r| {
            let unit = r.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().unwrap();
            unit.attack.as_mut().unwrap().damage = 100.0;
            *max_speed(r, ObjectKind::Peacekeeper) /= 2.0;
            r.defs.get_mut(ObjectKind::Recruit).armor.point = 2.0;
            r.tuning.movement.lane_oncoming_cos = -0.9;
        }),
        None
    );
}

/// A number the built-in rules have positive stays positive: a zero speed, a negative cost (an Inspire's energy), a
/// zero production time, a zero tunable step. One they have at 0 can't go negative (a Recruit's armour), and one they
/// have negative stays negative. Each is named where it is.
#[test]
fn numbers_keep_their_signs() {
    assert_eq!(Ruleset::builtin().defs[ObjectKind::Recruit].armor.point, 0.0);
    assert_eq!(
        checked(&|r| *max_speed(r, ObjectKind::Peacekeeper) = 0.0),
        Some(("Peacekeeper", "max_speed", "must be positive"))
    );
    assert_eq!(
        checked(&|r| r.factions.cults.abilities.get_mut(AreaAbility::Inspire).cost = -5.0),
        Some(("Inspire", "cost", "must be positive"))
    );
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::ImprovedMetabolismL2).frames = 0),
        Some(("ImprovedMetabolismL2", "frames", "must be positive"))
    );
    assert_eq!(
        checked(&|r| r.tuning.spells.lattice_step = 0.0),
        Some(("tuning", "lattice_step", "must be positive"))
    );
    assert_eq!(
        checked(&|r| r.defs.get_mut(ObjectKind::Recruit).armor.point = -1.0),
        Some(("Recruit", "point", "must not be negative"))
    );
    assert_eq!(
        checked(&|r| r.tuning.movement.lane_oncoming_cos = 0.5),
        Some(("tuning", "lane_oncoming_cos", "must be negative"))
    );
}

/// The bounds of `defs/tests.rs` beyond the signs: a recipe's time and a technology's, a Recruitment Area that
/// covers its Hall, an air unit's SeparationRadius beyond its Silhouette, a default rally point out of its building
/// (a field the signs don't take: it isn't structure), a stock's purchase time and its start, an
/// aircraft's time at an air door, a vehicle deploy's time.
#[test]
fn numbers_stay_within_the_defs_bounds() {
    let longest = |r: &mut Ruleset| {
        let barracks = production(r, ObjectKind::Barracks);
        let mut recipes = barracks.recipes.to_vec();
        recipes[0].frames = LONGEST_RECIPE + 1;
        barracks.recipes = recipes.leak();
    };
    assert_eq!(
        checked(&longest),
        Some(("Barracks", "frames", "must be at most 65535 ticks"))
    );
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::ImprovedMetabolismL2).frames = LONGEST_RECIPE + 1),
        Some(("ImprovedMetabolismL2", "frames", "must be at most 65535 ticks"))
    );
    let area = |side| {
        move |r: &mut Ruleset| {
            let hall = production(r, ObjectKind::RecruitmentHall);
            hall.recruitment.as_mut().unwrap().area = side;
        }
    };
    assert_eq!(
        checked(&area(3)),
        Some(("RecruitmentHall", "area", "must cover the building"))
    );
    assert_eq!(
        checked(&area(WIDEST_RECRUITMENT_AREA + 1)),
        Some(("RecruitmentHall", "area", "must be at most 255 tiles"))
    );
    assert_eq!(checked(&area(4)), None, "the Hall's own 4 × 4");
    let sparrow = |r: &mut Ruleset| {
        let unit = r.defs.get_mut(ObjectKind::Sparrow).unit.as_mut().unwrap();
        unit.separation_radius = Some(10.0);
    };
    assert_eq!(
        checked(&sparrow),
        Some(("Sparrow", "separation_radius", "must be longer than the Silhouette"))
    );
    assert_eq!(
        checked(&|r| production(r, ObjectKind::Junkyard).default_rally = Some(0)),
        Some(("Junkyard", "default_rally", "must be positive"))
    );
    // The Drone Operator's stock: a purchase as long as a recipe at most, and no more drones at the start
    // than it holds; as many is its own.
    assert_eq!(
        checked(&|r| stock(r).frames = LONGEST_RECIPE + 1),
        Some(("DroneOperator", "frames", "must be at most 65535 ticks"))
    );
    assert_eq!(
        checked(&|r| stock(r).start = 2),
        Some(("DroneOperator", "start", "must be at most the stock's max"))
    );
    assert_eq!(
        checked(&|r| {
            stock(r).max = 3;
            stock(r).start = 3;
        }),
        None
    );
    // The Phantom's rise and descent at an air door: as long as a recipe at most.
    let door = |ticks| {
        move |r: &mut Ruleset| {
            r.defs
                .get_mut(ObjectKind::Phantom)
                .unit
                .as_mut()
                .unwrap()
                .air_door_ticks = ticks;
        }
    };
    assert_eq!(
        checked(&door(LONGEST_RECIPE + 1)),
        Some(("Phantom", "air_door_ticks", "must be at most 65535 ticks"))
    );
    // The Artillery Rig's deploy: as long as a recipe at most, and never instant.
    let deploy = |frames| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::ArtilleryRig).unit.as_mut().unwrap();
            unit.vehicle_deploy.as_mut().unwrap().frames = frames;
        }
    };
    assert_eq!(
        checked(&deploy(LONGEST_RECIPE + 1)),
        Some(("ArtilleryRig", "frames", "must be at most 65535 ticks"))
    );
    assert_eq!(checked(&deploy(LONGEST_RECIPE)), None);
    assert_eq!(
        checked(&deploy(0)),
        Some(("ArtilleryRig", "frames", "must be positive")),
        "the sign's rule"
    );
    assert_eq!(checked(&door(LONGEST_RECIPE)), None);
    assert_eq!(
        checked(&door(0)),
        Some(("Phantom", "air_door_ticks", "must be positive")),
        "the sign's rule"
    );
}

/// A Null Chamber turn's seconds, of a ruleset whose Null Chamber's turn is `turn`: as long as a recipe at most,
/// in ticks (2047.9 s round to 65532, 2048 to 65536, at 32 ticks a second), and positive by the sign's rule.
#[test]
fn a_null_chamber_turn_stays_within_a_recipe_s_bound() {
    let turn = |turn: f32| {
        move |r: &mut Ruleset| {
            let structure = r.defs.get_mut(ObjectKind::NullChamber).structure.as_mut().unwrap();
            structure.chamber.as_mut().expect("a chamber").turn = turn;
        }
    };
    assert_eq!(
        checked(&turn(2048.0)),
        Some(("NullChamber", "turn", "must be at most 65535 ticks (2047 s)"))
    );
    assert_eq!(checked(&turn(2047.9)), None);
    assert_eq!(checked(&turn(0.0)), Some(("NullChamber", "turn", "must be positive")));
}

/// An Airfield's landing and its slots, and an aircraft's rearm of a round: the landing and the rearm as long
/// as a recipe at most, in fixed point, and positive by the sign's rule; the capacity at most the 4 slots of the
/// placeholder layout, one per assignment; the slots inside the 3 × 3 footprint, 96 su from its centre or nearer.
#[test]
fn an_airfield_s_landing_and_slots_stay_within_their_bounds() {
    fn airfield(rules: &mut Ruleset) -> &mut crate::defs::AirfieldDef {
        let structure = rules.defs.get_mut(ObjectKind::Airfield).structure.as_mut().unwrap();
        structure.airfield.as_mut().expect("an Airfield")
    }
    let landing = |ticks| move |r: &mut Ruleset| airfield(r).landing_ticks = ticks;
    assert_eq!(
        checked(&landing(LONGEST_RECIPE + 1)),
        Some(("Airfield", "landing_ticks", "must be at most 65535 ticks"))
    );
    assert_eq!(checked(&landing(LONGEST_RECIPE)), None);
    assert_eq!(
        checked(&landing(0)),
        Some(("Airfield", "landing_ticks", "must be positive"))
    );
    assert_eq!(
        checked(&|r| airfield(r).capacity = 5),
        Some((
            "Airfield",
            "capacity",
            "must be at most 4, the Airfield's landing slots"
        ))
    );
    assert_eq!(checked(&|r| airfield(r).capacity = 3), None);
    assert_eq!(
        checked(&|r| airfield(r).slot_offset_su = 96.0),
        Some((
            "Airfield",
            "slot_offset_su",
            "must keep the landing slots inside the footprint"
        ))
    );
    assert_eq!(checked(&|r| airfield(r).slot_offset_su = 95.0), None);
    let rearm = |ticks| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().unwrap();
            unit.ammo.as_mut().expect("ammo").rearm_ticks_per_ammo = ticks;
        }
    };
    assert_eq!(
        checked(&rearm(LONGEST_RECIPE + 1)),
        Some(("Hornet", "rearm_ticks_per_ammo", "must be at most 65535 ticks"))
    );
    assert_eq!(checked(&rearm(LONGEST_RECIPE)), None);
}

/// A Supply Chopper's landing and a Supply Tower's spot: the landing as long as a recipe at most, in fixed
/// point, and positive by the sign's rule; the spot inside the 3 × 3 footprint, less than 96 su from its centre each
/// way, and not to the negative side of it by the sign's rule (the built-in offset is 0).
#[test]
fn a_chopper_s_landing_and_a_tower_s_spot_stay_within_their_bounds() {
    fn chopper(rules: &mut Ruleset) -> &mut crate::defs::LandingDef {
        let unit = rules.defs.get_mut(ObjectKind::SupplyChopper).unit.as_mut().unwrap();
        unit.landing.as_mut().expect("a Supply Chopper's landing")
    }
    fn tower(rules: &mut Ruleset) -> &mut crate::defs::SupplyTowerDef {
        let structure = rules.defs.get_mut(ObjectKind::SupplyTower).structure.as_mut().unwrap();
        structure.supply_tower.as_mut().expect("a Supply Tower")
    }
    let landing = |ticks| move |r: &mut Ruleset| chopper(r).landing_ticks = ticks;
    assert_eq!(
        checked(&landing(LONGEST_RECIPE + 1)),
        Some(("SupplyChopper", "landing_ticks", "must be at most 65535 ticks"))
    );
    assert_eq!(checked(&landing(LONGEST_RECIPE)), None);
    assert_eq!(
        checked(&landing(0)),
        Some(("SupplyChopper", "landing_ticks", "must be positive"))
    );
    let spot = |offset| move |r: &mut Ruleset| tower(r).spot_offset_su = offset;
    let outside = Some((
        "SupplyTower",
        "spot_offset_su",
        "must keep the landing spot inside the footprint",
    ));
    assert_eq!(checked(&spot([96.0, 0.0])), outside);
    assert_eq!(checked(&spot([0.0, 96.0])), outside);
    assert_eq!(checked(&spot([95.0, 95.0])), None);
    assert_eq!(
        checked(&spot([-1.0, 0.0])),
        Some(("SupplyTower", "spot_offset_su", "must not be negative"))
    );
}

/// The Shadebringer's tank: at most 65535 units of charge, its charge counted in fixed point, its least charge to switch
/// on no more than it holds; and sludge's slow less than the whole speed, both positive by the sign's rule.
#[test]
fn a_tank_stays_within_its_fixed_point_and_a_slow_below_a_standstill() {
    use crate::defs::PoolDef;
    let tank = |change: fn(&mut PoolDef)| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Shadebringer).unit.as_mut().expect("a unit");
            change(&mut unit.tank.as_mut().expect("a tank").pool);
        }
    };
    assert_eq!(checked(&tank(|t| t.max = 65535.0)), None);
    assert_eq!(
        checked(&tank(|t| t.max = 65536.0)),
        Some(("Shadebringer", "max", "must be at most 65535"))
    );
    assert_eq!(
        checked(&tank(|t| t.max = 0.0)),
        Some(("Shadebringer", "max", "must be positive"))
    );
    assert_eq!(checked(&tank(|t| t.min = 200.0)), None);
    assert_eq!(
        checked(&tank(|t| t.min = 201.0)),
        Some(("Shadebringer", "min", "must be at most the capacity"))
    );
    assert_eq!(
        checked(&tank(|t| t.refill = crate::defs::Refill::PerSecond(1.0))),
        Some(("Shadebringer", "refill", "must be a service's (Refill::Service)"))
    );
    assert_eq!(checked(&tank(|t| t.refill = crate::defs::Refill::Service(1.0))), None);
    let slow = |by: f32| {
        move |r: &mut Ruleset| {
            r.fields
                .get_mut(crate::defs::FieldKind::Sludge)
                .slow
                .as_mut()
                .expect("a slow")
                .by = by
        }
    };
    assert_eq!(checked(&slow(0.99)), None);
    assert_eq!(checked(&slow(1.0)), Some(("Sludge", "by", "must be less than 1")));
    assert_eq!(checked(&slow(0.0)), Some(("Sludge", "by", "must be positive")));
}

/// The Drone Operator's stock in `rules`.
fn stock(rules: &mut Ruleset) -> &mut StockDef {
    let unit = rules
        .defs
        .get_mut(ObjectKind::DroneOperator)
        .unit
        .as_mut()
        .expect("a unit");
    unit.stock.as_mut().expect("a stock")
}

fn production(rules: &mut Ruleset, kind: ObjectKind) -> &mut ProductionDef {
    let structure = rules.defs.get_mut(kind).structure.as_mut().expect("a structure");
    structure.production.as_mut().expect("a producer")
}

/// The Prism's thrusts (`crate::thrust`): its charges, and each thrust's distance and frames, positive by the sign's
/// rule, so that a burst lasts a tick at least.
#[test]
fn a_thrust_keeps_its_numbers_positive() {
    use crate::defs::ThrustDef;
    let thrust = |change: fn(&mut ThrustDef)| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Prism).unit.as_mut().expect("a unit");
            change(unit.thrust.as_mut().expect("its thrusts"));
        }
    };
    assert_eq!(
        checked(&thrust(|t| (t.charges, t.distance, t.frames) = (1, 0.5, 1))),
        None
    );
    assert_eq!(
        checked(&thrust(|t| t.charges = 0)),
        Some(("Prism", "charges", "must be positive"))
    );
    assert_eq!(
        checked(&thrust(|t| t.distance = 0.0)),
        Some(("Prism", "distance", "must be positive"))
    );
    assert_eq!(
        checked(&thrust(|t| t.frames = 0)),
        Some(("Prism", "frames", "must be positive"))
    );
}

/// A multi-hit attack's Firing holds its deliveries after a tick of lead-in (`AttackAttrs::hit_count`): 3 hits 2
/// ticks apart take 5 ticks of Firing at the least, and more than one hit needs a HitInterval. A HitCount stays
/// positive by the sign's rule.
#[test]
fn a_multi_hit_attack_s_firing_holds_its_hits() {
    let attack = |hit_count: u8, hit_interval: u8, firing_ticks: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().expect("a unit");
            let attack = unit.attack.as_mut().expect("an attack");
            (attack.hit_count, attack.hit_interval, attack.firing_ticks) = (hit_count, hit_interval, firing_ticks);
        }
    };
    assert_eq!(checked(&attack(3, 2, 5)), None);
    assert_eq!(checked(&attack(1, 0, 1)), None);
    assert_eq!(
        checked(&attack(3, 2, 4)),
        Some((
            "Peacekeeper",
            "firing_ticks",
            "must hold the hits: (hit_count - 1) × hit_interval + 1 ticks"
        ))
    );
    assert_eq!(
        checked(&attack(2, 0, 5)),
        Some(("Peacekeeper", "hit_interval", "must be positive for more than one hit"))
    );
    assert_eq!(
        checked(&attack(0, 0, 5)),
        Some(("Peacekeeper", "hit_count", "must be positive"))
    );
}

/// A falloff (damage by distance) on the Peacekeeper's attack: one of MinDamage at most its Damage passes; one above
/// it is refused, and so is one on a projectile attack (its own, made HeadDisjointed), each named where it is.
#[test]
fn a_falloff_is_an_instant_single_target_attack_s_within_its_damage() {
    use crate::defs::Falloff;
    let attack = |attack_type: Option<AttackType>, min_damage: f32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().expect("a unit");
            let attack = unit.attack.as_mut().expect("an attack");
            attack.falloff = Some(Falloff { min_damage });
            if let Some(attack_type) = attack_type {
                (attack.attack_type, attack.projectile_speed) = (attack_type, Some(10.0));
            }
        }
    };
    let damage = Ruleset::builtin().defs[ObjectKind::Peacekeeper]
        .unit
        .as_ref()
        .unwrap()
        .attack
        .unwrap()
        .damage;
    assert_eq!(checked(&attack(None, damage)), None);
    assert_eq!(checked(&attack(None, 1.0)), None);
    assert_eq!(
        checked(&attack(None, damage + 1.0)),
        Some((
            "Peacekeeper",
            "min_damage",
            "must be at most the attack's Damage (its MaxDamage)"
        ))
    );
    assert_eq!(
        checked(&attack(Some(AttackType::HeadDisjointed), 1.0)),
        Some((
            "Peacekeeper",
            "falloff",
            "must be a single-target attack's delivered at once (FullyConnected or TailDisjointed), without surges"
        ))
    );
}

/// A damage ramp on the Peacekeeper's attack (its Damage, the start, set to 6): a step of 1.2 up to a cap of 18
/// passes, and so do a step of 0, a cap of 6 and none; a negative step, a cap below 6, one on a projectile attack and
/// one beside a falloff are refused, each named where it is.
#[test]
fn a_ramp_is_an_instant_single_target_attack_s_without_a_falloff() {
    use crate::defs::{Falloff, RampDef};
    let attack = |step: f32, cap: Option<f32>, change: fn(&mut AttackAttrs)| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().expect("a unit");
            let attack = unit.attack.as_mut().expect("an attack");
            attack.damage = 6.0;
            attack.ramp = Some(RampDef { step, cap });
            change(attack);
        }
    };
    let keep: fn(&mut AttackAttrs) = |_| {};
    assert_eq!(checked(&attack(1.2, Some(18.0), keep)), None);
    assert_eq!(checked(&attack(0.0, Some(6.0), keep)), None);
    assert_eq!(checked(&attack(1.0, None, keep)), None);
    assert_eq!(
        checked(&attack(-1.0, Some(18.0), keep)),
        Some(("Peacekeeper", "step", "must not be negative"))
    );
    assert_eq!(
        checked(&attack(1.2, Some(5.0), keep)),
        Some((
            "Peacekeeper",
            "cap",
            "must be at least the attack's Damage (its starting damage)"
        ))
    );
    let projectile: fn(&mut AttackAttrs) = |attack| {
        (attack.attack_type, attack.projectile_speed) = (AttackType::HeadDisjointed, Some(10.0));
    };
    assert_eq!(
        checked(&attack(1.2, Some(18.0), projectile)),
        Some((
            "Peacekeeper",
            "ramp",
            "must be a single-target attack's delivered at once (FullyConnected or TailDisjointed), without surges"
        ))
    );
    let falloff: fn(&mut AttackAttrs) = |attack| attack.falloff = Some(Falloff { min_damage: 1.0 });
    assert_eq!(
        checked(&attack(1.2, Some(18.0), falloff)),
        Some(("Peacekeeper", "ramp", "must not share its attack with a falloff"))
    );
}

/// A research upgrade of an attack's Damage (`AttackAttrs::upgrade`): +2 and +0 a level pass, on an attack with surges
/// too (its base damage, `crate::surge`); a negative amount is refused, named where it is.
#[test]
fn an_upgrade_adds_no_less_than_nothing_to_an_attack() {
    use crate::defs::{ResearchLine, WeaponUpgrade};
    let upgrade = |kind: ObjectKind, per_level: f32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(kind).unit.as_mut().expect("a unit");
            let line = ResearchLine::ImprovedMetabolism;
            unit.attack.as_mut().expect("an attack").upgrade = Some(WeaponUpgrade { line, per_level });
        }
    };
    assert_eq!(checked(&upgrade(ObjectKind::Peacekeeper, 2.0)), None);
    assert_eq!(checked(&upgrade(ObjectKind::Peacekeeper, 0.0)), None);
    assert_eq!(
        checked(&upgrade(ObjectKind::Peacekeeper, -1.0)),
        Some(("Peacekeeper", "per_level", "must not be negative"))
    );
    assert_eq!(checked(&upgrade(ObjectKind::LaserBattery, 2.0)), None);
}

/// A research upgrade of a type's armour (`ObjectDef::armor_upgrade`): +1 and +0 a level pass; a negative or NaN
/// amount on either armour is refused, named where it is.
#[test]
fn an_armor_upgrade_adds_no_less_than_nothing() {
    use crate::defs::{Armor, ArmorUpgrade, ResearchLine};
    let upgrade = |point: f32, full: f32| {
        move |r: &mut Ruleset| {
            let line = ResearchLine::EnhancedConstitution;
            let per_level = Armor { point, full };
            r.defs.get_mut(ObjectKind::Peacekeeper).armor_upgrade = Some(ArmorUpgrade { line, per_level });
        }
    };
    assert_eq!(checked(&upgrade(1.0, 1.0)), None);
    assert_eq!(checked(&upgrade(0.0, 0.0)), None);
    let refused = Some(("Peacekeeper", "per_level", "must not be negative"));
    assert_eq!(checked(&upgrade(-1.0, 1.0)), refused);
    assert_eq!(checked(&upgrade(1.0, -1.0)), refused);
    assert_eq!(checked(&upgrade(f32::NAN, 1.0)), refused);
}

/// A second weapon (`UnitDef::second_attack`) is refused without a first, beside one whose TargetDomain overlaps it
/// (Universal overlaps any), when both can target the ground, with a damage ramp, and on a structure; a Ground one
/// beside an Air one passes.
#[test]
fn a_second_weapon_is_one_the_first_doesn_t_overlap() {
    use crate::defs::{AttackAttrs, AttackType, RampDef, TargetDomain, UnitDef};
    let weapon = |domain, attack_type| AttackAttrs {
        attack_type,
        target_domain: domain,
        ..AttackAttrs::BASE
    };
    let air = weapon(TargetDomain::Air, AttackType::HeadDisjointed);
    let ground = weapon(TargetDomain::Ground, AttackType::DoublyDisjointed);
    let arm = |first: Option<AttackAttrs>, second: AttackAttrs| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Guard).unit.as_mut().unwrap();
            unit.attack = first;
            unit.second_attack = Some(second);
        }
    };
    let refused = |why| Some(("Guard", "second_attack", why));
    assert_eq!(checked(&arm(Some(air), ground)), None);
    assert_eq!(checked(&arm(None, ground)), refused("needs a first weapon (attack)"));
    let overlap = refused("must not share a TargetDomain with the first weapon");
    assert_eq!(checked(&arm(Some(ground), ground)), overlap);
    let universal = weapon(TargetDomain::Universal, AttackType::HeadDisjointed);
    assert_eq!(checked(&arm(Some(universal), ground)), overlap);
    let air_bombs = weapon(TargetDomain::Air, AttackType::DoublyDisjointed);
    assert_eq!(
        checked(&arm(Some(air_bombs), ground)),
        refused("must not target the ground as the first weapon does")
    );
    let ramped = AttackAttrs {
        ramp: Some(RampDef { step: 1.0, cap: None }),
        ..air
    };
    assert_eq!(
        checked(&arm(Some(ramped), ground)),
        refused("must not go with a damage ramp")
    );
    // A structure's def that has a unit part with two weapons.
    let structure = |r: &mut Ruleset| {
        let airfield = r.defs.get_mut(ObjectKind::Airfield).structure.clone();
        let def = r.defs.get_mut(ObjectKind::Guard);
        def.structure = airfield;
        let unit = def.unit.get_or_insert(UnitDef::NONE);
        unit.attack = Some(air);
        unit.second_attack = Some(ground);
    };
    assert_eq!(checked(&structure), refused("must not be a structure's"));
}

/// A Transport's target arrives in a tick after its cast's (`crate::transport`): its delay is positive.
#[test]
fn a_transport_s_delay_is_positive() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef};
    let transport = |time: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Transport,
                cost: CastCost::PerCapacity(25.0),
                range: None,
                targets: CastTargets::Own,
                time,
                amount: 0.0,
                cooldown: 0,
                bases: &[],
                gate: None,
                leash: None,
                queueable: true,
            })]);
        }
    };
    assert_eq!(checked(&transport(16)), None);
    assert_eq!(
        checked(&transport(0)),
        Some(("Hornet", "time", "must be positive for a Transport"))
    );
}

/// A stasis cast on itself (`sim/cast_self.rs`) lasts some ticks, and, free, has a positive Cooldown.
#[test]
fn a_self_stasis_lasts_and_free_has_a_cooldown() {
    use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef};
    let cast = |cost: CastCost, time: u32, cooldown: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnSelf(OnSelfDef {
                effect: OnSelfEffect::Stasis,
                gate: None,
                flying_only: false,
                cost,
                time,
                cooldown,
            })]);
        }
    };
    assert_eq!(checked(&cast(CastCost::Free, 48, 480)), None);
    assert_eq!(
        checked(&cast(CastCost::Free, 0, 480)),
        Some(("Hornet", "time", "must be positive for a Stasis"))
    );
    assert_eq!(
        checked(&cast(CastCost::Free, 48, 0)),
        Some(("Hornet", "cooldown", "must be positive for a cast that costs no energy"))
    );
    assert_eq!(
        checked(&cast(CastCost::Fixed(50.0), 48, 0)),
        None,
        "limited by its energy"
    );
}

/// An anchor (`crate::anchor`) flies at a positive speed to a positive MaxDistance, and, free, has a positive Cooldown.
#[test]
fn an_anchor_flies_some_way_and_free_has_a_cooldown() {
    use crate::defs::{AnchorDef, CastCost, SpellDef};
    let anchor = |speed: f32, max_distance: f32, cooldown: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::Anchor(AnchorDef {
                speed,
                max_distance,
                cost: CastCost::Free,
                cooldown,
            })]);
        }
    };
    assert_eq!(checked(&anchor(16.0, 8.0, 240)), None);
    assert_eq!(
        checked(&anchor(0.0, 8.0, 240)),
        Some(("Hornet", "speed", "must be positive for an anchor"))
    );
    assert_eq!(
        checked(&anchor(16.0, 0.0, 240)),
        Some(("Hornet", "max_distance", "must be positive for an anchor"))
    );
    assert_eq!(
        checked(&anchor(16.0, 8.0, 0)),
        Some(("Hornet", "cooldown", "must be positive for a cast that costs no energy"))
    );
}

/// A cast that costs no energy is limited by its Cooldown (`crate::ability_cooldown`): its Cooldown is positive.
#[test]
fn a_free_cast_s_cooldown_is_positive() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef};
    let cast = |cost: CastCost, cooldown: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Mark,
                cost,
                range: None,
                targets: CastTargets::Own,
                time: 0,
                amount: 0.0,
                cooldown,
                bases: &[],
                gate: None,
                leash: None,
                queueable: true,
            })]);
        }
    };
    assert_eq!(checked(&cast(CastCost::Free, 80)), None);
    assert_eq!(checked(&cast(CastCost::Fixed(50.0), 0)), None, "limited by its energy");
    assert_eq!(
        checked(&cast(CastCost::Free, 0)),
        Some(("Hornet", "cooldown", "must be positive for a cast that costs no energy"))
    );
}

/// An Overcharge raises its target's MaxShields for a time (`crate::overcharge`): its amount and its duration are
/// positive.
#[test]
fn an_overcharge_s_amount_and_duration_are_positive() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef};
    let overcharge = |time: u32, amount: f32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Overcharge,
                cost: CastCost::Fixed(50.0),
                range: Some(6.0),
                targets: CastTargets::Own,
                time,
                amount,
                cooldown: 0,
                bases: &[],
                gate: None,
                leash: None,
                queueable: true,
            })]);
        }
    };
    assert_eq!(checked(&overcharge(320, 50.0)), None);
    assert_eq!(
        checked(&overcharge(0, 50.0)),
        Some(("Hornet", "time", "must be positive for an Overcharge"))
    );
    assert_eq!(
        checked(&overcharge(320, 0.0)),
        Some(("Hornet", "amount", "must be positive for an Overcharge"))
    );
}

/// A Stasis holds its target for some ticks (`crate::stasis`): its duration is positive.
#[test]
fn a_stasis_s_duration_is_positive() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef};
    let stasis = |time: u32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Stasis,
                cost: CastCost::Fixed(100.0),
                range: Some(7.0),
                targets: CastTargets::Any,
                time,
                amount: 0.0,
                cooldown: 0,
                bases: &[],
                gate: None,
                leash: None,
                queueable: true,
            })]);
        }
    };
    assert_eq!(checked(&stasis(128)), None);
    assert_eq!(
        checked(&stasis(0)),
        Some(("Hornet", "time", "must be positive for a Stasis"))
    );
}

/// A Disable holds its target for some ticks and keeps it on a leash longer than its cast range (`crate::disable`).
#[test]
fn a_disable_s_duration_is_positive_and_its_leash_outreaches_its_range() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef};
    let disable = |time: u32, range: Option<f32>, leash: Option<f32>| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Disable,
                cost: CastCost::Free,
                range,
                targets: CastTargets::Enemy,
                time,
                amount: 0.0,
                cooldown: 320,
                bases: &[],
                gate: None,
                leash,
                queueable: false,
            })]);
        }
    };
    let refused = |name, why| Some(("Hornet", name, why));
    assert_eq!(checked(&disable(80, Some(5.0), Some(8.0))), None);
    assert_eq!(
        checked(&disable(0, Some(5.0), Some(8.0))),
        refused("time", "must be positive for a Disable")
    );
    assert_eq!(
        checked(&disable(80, Some(5.0), None)),
        refused("leash", "a Disable must have one")
    );
    let shorter = "must be longer than the cast range for a Disable";
    assert_eq!(
        checked(&disable(80, Some(5.0), Some(5.0))),
        refused("leash", shorter),
        "as long"
    );
    assert_eq!(checked(&disable(80, Some(5.0), Some(4.0))), refused("leash", shorter));
    assert_eq!(
        checked(&disable(80, None, Some(8.0))),
        refused("leash", shorter),
        "no range"
    );
}

/// A type's casts are named by their effects (`defs::SpellKey`): two of one effect are refused, targeted casts or casts
/// on itself, but a targeted cast and a cast on itself of the same effect are two casts.
#[test]
fn a_type_has_at_most_one_cast_of_each_effect() {
    use crate::defs::{CastCost, CastTargets, OnSelfDef, OnSelfEffect, OnUnitDef, OnUnitEffect, SpellDef};
    let on_unit = |effect| {
        SpellDef::OnUnit(OnUnitDef {
            effect,
            cost: CastCost::Fixed(50.0),
            range: Some(6.0),
            targets: CastTargets::Any,
            time: 80,
            amount: 0.0,
            cooldown: 0,
            bases: &[],
            gate: None,
            leash: None,
            queueable: true,
        })
    };
    let on_self = || {
        SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Stasis,
            gate: None,
            flying_only: false,
            cost: CastCost::Fixed(50.0),
            time: 80,
            cooldown: 0,
        })
    };
    let spells = |spells: Vec<SpellDef>| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.spells = Vec::leak(spells.clone());
        }
    };
    let twice = Some(("Hornet", "spells", "must have at most one cast of each effect"));
    let (stasis, mark) = (OnUnitEffect::Stasis, OnUnitEffect::Mark);
    assert_eq!(checked(&spells(vec![on_unit(stasis), on_unit(mark), on_self()])), None);
    assert_eq!(
        checked(&spells(vec![on_unit(stasis), on_unit(mark), on_unit(stasis)])),
        twice
    );
    assert_eq!(
        checked(&spells(vec![on_self(), on_unit(mark), on_self()])),
        twice,
        "on itself"
    );
}

/// A Regeneration Field (`crate::regeneration_aura`) reaches and adds something; a field given to a type is
/// structure, its numbers apply live.
#[test]
fn a_regeneration_aura_s_numbers_are_positive_and_live() {
    use crate::defs::RegenAuraDef;
    let field = |radius: f32, bonus: f32| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Hornet).unit.as_mut().expect("a unit");
            unit.regeneration_aura = Some(RegenAuraDef {
                radius,
                bonus,
                affects: crate::defs::TargetDomain::Ground,
            });
        }
    };
    let refused = |name, why| Some(("Hornet", name, why));
    assert_eq!(checked(&field(5.0, 2.0)), None);
    assert_eq!(
        checked(&field(0.0, 2.0)),
        refused("radius", "must be positive for a Regeneration Field")
    );
    assert_eq!(
        checked(&field(5.0, -2.0)),
        refused("bonus", "must be positive for a Regeneration Field")
    );
    let with = |radius, bonus| {
        let mut rules = Ruleset::builtin();
        field(radius, bonus)(&mut rules);
        rules
    };
    let on = with(5.0, 2.0);
    assert!(Ruleset::builtin().structural_diff(&on).is_some(), "a new field");
    assert_eq!(on.structural_diff(&with(6.0, 3.0)), None, "its numbers");
}

/// A technology's place (`core/tech_and_research.md > Research Prerequisites`): its `line` the line that lists it, its
/// `level` its place there, its `requires` the previous level, and a structure type that offers it. Each refused.
#[test]
fn a_technology_keeps_its_place_in_its_line_and_a_structure_offers_it() {
    use crate::defs::ResearchLine;
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::EnhancedConstitutionL1).line = Some(ResearchLine::ImprovedMetabolism)),
        Some(("EnhancedConstitutionL1", "line", "must be the line that lists it"))
    );
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::EnhancedConstitutionL2).level = 1),
        Some((
            "EnhancedConstitutionL2",
            "level",
            "must be its place in its line, 0 for a one-off"
        ))
    );
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::ImprovedMetabolismL2).requires = Some(Tech::EnhancedConstitutionL1)),
        Some((
            "ImprovedMetabolismL2",
            "requires",
            "must be the previous level of its line"
        ))
    );
    assert_eq!(
        checked(&|r| r.techs.get_mut(Tech::ImprovedMetabolismL2).requires = None),
        Some((
            "ImprovedMetabolismL2",
            "requires",
            "must be the previous level of its line"
        ))
    );
    let unoffered = |r: &mut Ruleset| {
        let temple = r
            .defs
            .get_mut(ObjectKind::Temple)
            .structure
            .as_mut()
            .expect("a structure");
        let research = temple.research.as_mut().expect("research");
        research.techs = research.techs[..3].to_vec().leak();
    };
    assert_eq!(
        checked(&unoffered),
        Some((
            "ImprovedMetabolismL2",
            "research",
            "must be offered by a structure type"
        ))
    );
}

/// The built-in rules with technology `tech`'s effects `effects` (`crate::tech_effects`).
fn with_effects(tech: Tech, effects: Vec<Effect>) -> impl Fn(&mut Ruleset) {
    move |r: &mut Ruleset| r.techs.get_mut(tech).effects = effects.clone().leak()
}

/// A technology's effect has a ratio of nonzero terms (`factions/gdo/structures/career_campus.md > Mechanical
/// Expertise`): a work time of 0/1 and a repair price of 2/0 are each refused; 2/3 of each passes.
#[test]
fn an_effects_ratio_has_nonzero_terms() {
    let work = |time| Effect::Work {
        kinds: &[ObjectKind::FieldEngineer],
        job: Job::Repair,
        time,
    };
    let price = |price| Effect::RepairPrice {
        kinds: &[ObjectKind::FieldEngineer],
        price,
    };
    let refused = Some(("ImprovedMetabolismL1", "effects", "must have ratios of nonzero terms"));
    let tech = Tech::ImprovedMetabolismL1;
    assert_eq!(checked(&with_effects(tech, vec![work(Ratio::new(0, 1))])), refused);
    assert_eq!(checked(&with_effects(tech, vec![price(Ratio::new(2, 0))])), refused);
    let both = vec![work(Ratio::new(2, 3)), price(Ratio::new(2, 3))];
    assert_eq!(checked(&with_effects(tech, both)), None);
}

/// A technology's effect names kinds that do its job (`Job::done_by`; `core/tech_and_research.md > Research > Shared
/// Rules`): a Peacekeeper's building and a Recruit's purchases are refused, and so is a Peacekeeper's repair price, a
/// job it doesn't do; a Field Engineer's building, repair and repair price pass.
#[test]
fn an_effect_names_kinds_that_do_its_job() {
    let work = |kinds, job| Effect::Work {
        kinds,
        job,
        time: Ratio::new(2, 3),
    };
    let price = |kinds| Effect::RepairPrice {
        kinds,
        price: Ratio::new(2, 3),
    };
    let refused = Some(("ImprovedMetabolismL1", "effects", "must name kinds that do their job"));
    let tech = Tech::ImprovedMetabolismL1;
    let peacekeeper: &'static [ObjectKind] = &[ObjectKind::FieldEngineer, ObjectKind::Peacekeeper];
    assert_eq!(
        checked(&with_effects(tech, vec![work(peacekeeper, Job::Build)])),
        refused
    );
    assert_eq!(
        checked(&with_effects(tech, vec![work(&[ObjectKind::Recruit], Job::Purchase)])),
        refused
    );
    assert_eq!(checked(&with_effects(tech, vec![price(peacekeeper)])), refused);
    let engineer: &'static [ObjectKind] = &[ObjectKind::FieldEngineer];
    let all = vec![work(engineer, Job::Build), work(engineer, Job::Repair), price(engineer)];
    assert_eq!(checked(&with_effects(tech, all)), None);
}

/// An effect adding grid units adds a finite count, 0 or more (module docs): −1, NaN and infinity are each refused
/// for a Sight effect and for a Leash one; 0 passes.
#[test]
fn an_effect_adds_a_finite_count_of_grid_units() {
    let sight = |gu| Effect::Sight {
        kinds: &[ObjectKind::Peacekeeper],
        gu,
    };
    let leash = |gu| Effect::Leash {
        kinds: &[ObjectKind::OperatorDrone],
        gu,
    };
    let refused = Some((
        "ImprovedMetabolismL1",
        "effects",
        "must add a finite count of grid units, 0 or more",
    ));
    let tech = Tech::ImprovedMetabolismL1;
    for gu in [-1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(checked(&with_effects(tech, vec![sight(gu)])), refused);
        assert_eq!(checked(&with_effects(tech, vec![leash(gu)])), refused);
    }
    assert_eq!(checked(&with_effects(tech, vec![sight(0.0), leash(0.0)])), None);
}

/// A Sight effect names kinds that see (`factions/gdo/structures/career_campus.md > Improved Communications`): a
/// Vault, of SightRange 0, is refused; a Peacekeeper passes.
#[test]
fn a_sight_effect_names_kinds_that_see() {
    let sight = |kinds| Effect::Sight { kinds, gu: 2.0 };
    let refused = Some(("ImprovedMetabolismL1", "effects", "must name kinds that see"));
    let tech = Tech::ImprovedMetabolismL1;
    let vault: &'static [ObjectKind] = &[ObjectKind::Peacekeeper, ObjectKind::Vault];
    assert_eq!(checked(&with_effects(tech, vec![sight(vault)])), refused);
    assert_eq!(
        checked(&with_effects(tech, vec![sight(&[ObjectKind::Peacekeeper])])),
        None
    );
}

/// A Leash effect names kinds on a leash (`factions/gdo/units/drone_operator.md`): a Peacekeeper, untethered, is
/// refused; the operator's drone passes.
#[test]
fn a_leash_effect_names_kinds_on_a_leash() {
    let leash = |kinds| Effect::Leash { kinds, gu: 2.0 };
    let refused = Some(("ImprovedMetabolismL1", "effects", "must name kinds on a leash"));
    let tech = Tech::ImprovedMetabolismL1;
    let peacekeeper: &'static [ObjectKind] = &[ObjectKind::OperatorDrone, ObjectKind::Peacekeeper];
    assert_eq!(checked(&with_effects(tech, vec![leash(peacekeeper)])), refused);
    assert_eq!(
        checked(&with_effects(tech, vec![leash(&[ObjectKind::OperatorDrone])])),
        None
    );
}

/// A StridePattern (`systems/units.md > StrideMovement > StridePattern`) has some parts, each share above 0, the
/// shares adding up to 1: six parts pass, and so does a sum a rounding off 1; no parts, a share of 0 and shares
/// adding up to 1.1 are refused.
#[test]
fn a_stride_pattern_has_parts_with_positive_shares_adding_up_to_1() {
    use crate::defs::StridePattern;
    let pattern = |shares: &'static [f32]| {
        move |r: &mut Ruleset| {
            let unit = r.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().expect("a unit");
            let MovementAttrs::Stride { stride_pattern, .. } = &mut unit.movement else {
                panic!("a Peacekeeper strides");
            };
            *stride_pattern = StridePattern::new(shares);
        }
    };
    assert_eq!(checked(&pattern(&[0.3, 0.1, 0.2, 0.1, 0.2, 0.1])), None);
    assert_eq!(checked(&pattern(&[0.4, 0.1, 0.4, 0.10005])), None);
    // A share of 0 is refused by its sign, as every number is, or by the pattern's own check.
    let refused = |shares: &'static [f32]| checked(&pattern(shares)).map(|(entry, field, _)| (entry, field));
    let bad: [&'static [f32]; 3] = [&[], &[0.5, 0.0, 0.4, 0.1], &[0.4, 0.1, 0.4, 0.2]];
    for shares in bad {
        assert_eq!(refused(shares), Some(("Peacekeeper", "stride_pattern")), "{shares:?}");
    }
    assert_eq!(
        checked(&pattern(&[0.4, 0.1, 0.4, 0.2])),
        Some(("Peacekeeper", "stride_pattern", "must have shares adding up to 1"))
    );
    assert_eq!(
        checked(&pattern(&[])),
        Some(("Peacekeeper", "stride_pattern", "must have a part"))
    );
}
