use super::*;
use crate::defs::{Footprint, ProductionDef, PurchaseRule, Recipe, StockDef, Tech, TechDef, UnitDef};

fn unit(rules: &mut Ruleset) -> &mut UnitDef {
    rules.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().unwrap()
}

fn barracks(rules: &mut Ruleset) -> &mut ProductionDef {
    let structure = rules.defs.get_mut(ObjectKind::Barracks).structure.as_mut().unwrap();
    structure.production.as_mut().unwrap()
}

fn tech(rules: &mut Ruleset) -> &mut TechDef {
    rules.techs.get_mut(Tech::ImprovedMetabolismL2)
}

/// The built-in rules are the def modules' statics and the tuning modules' `BUILTIN`s, and the sim reads them.
#[test]
fn the_builtin_rules_are_the_statics() {
    let builtin = Ruleset::builtin();
    for &kind in ObjectKind::ALL {
        assert_eq!(builtin.def(kind), kind.builtin_def(), "{kind:?}");
        assert_eq!(builtin.defs[kind].kind, kind);
        assert_eq!(rules().def(kind), kind.builtin_def(), "{kind:?}");
    }
    for base in UnitBase::ALL {
        assert_eq!(builtin.bases[base], *base.builtin_def(), "{base:?}");
        assert_eq!(base.def().base, base);
    }
    assert_eq!(builtin.tuning, tuning::BUILTIN);
    assert_eq!(builtin.factions, FactionRules::BUILTIN);
    assert_eq!(Tech::EnhancedConstitutionL2.def().cost, 150);
    assert_eq!(*rules(), builtin);
    assert!(Generation::BUILTIN.is_builtin() && *Generation::BUILTIN.rules() == builtin);
}

/// A ruleset reads back as it was written: the defs and the bases as maps by kind and by base, the rest by field name.
#[test]
fn a_ruleset_reads_back_as_it_was_written() {
    let builtin = Ruleset::builtin();
    let json = serde_json::to_value(&builtin).unwrap();
    assert_eq!(json["defs"]["Peacekeeper"]["max_hp"], 75.0);
    assert_eq!(json["bases"]["Glider"]["base"], "Glider");
    assert_eq!(json["factions"]["gdo"]["unit_control_cap"], 200);
    assert_eq!(json["techs"]["EnhancedConstitutionL1"]["cost"], 100);
    assert_eq!(json["tuning"]["movement"]["stuck_ticks"], 48);
    let back: Ruleset = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(back, builtin);

    // Every kind once.
    let mut missing = json.clone();
    missing["defs"].as_object_mut().unwrap().remove("Guard");
    let error = serde_json::from_value::<Ruleset>(missing).unwrap_err().to_string();
    assert!(error.contains("Guard is missing"), "{error}");
    // No field it doesn't have.
    let mut unknown = json;
    unknown["tuning"]["combat"]["maximum_damage"] = 3.into();
    assert!(serde_json::from_value::<Ruleset>(unknown).is_err());
}

/// `structure`'s rule: numbers apply live, the rest is structure, but for the footprints' sizes (structure) and the
/// fields read only as something starts (not).
#[test]
fn only_numbers_change_without_a_new_game() {
    let builtin = Ruleset::builtin();
    assert_eq!(builtin.structural_diff(&builtin), None);
    assert_eq!(builtin.non_finite(), None);
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });

    // Numbers.
    assert_eq!(changed(&|r| unit(r).attack.as_mut().unwrap().damage = 99.0), None);
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Peacekeeper).max_hp = Some(1.0)),
        None
    );
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Peacekeeper).name = "Keeper"),
        None
    );
    assert_eq!(changed(&|r| r.tuning.movement.stuck_ticks = 2), None);
    assert_eq!(changed(&|r| r.factions.gdo.unit_control_cap = 20), None);
    assert_eq!(
        changed(&|r| r.techs.get_mut(Tech::ImprovedMetabolismL1).frames = 1),
        None
    );
    // What only starts read: a TechPrerequisite, a default rally point, a blast's domain.
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Arsenal).structure.as_mut().unwrap().requires = &[]),
        None
    );
    assert_eq!(changed(&|r| barracks(r).default_rally = None), None);
    let recipes: &'static [Recipe] = Box::leak(
        (barracks(&mut Ruleset::builtin()).recipes.iter())
            .map(|recipe| Recipe {
                requires: &[ObjectKind::Arsenal],
                ..*recipe
            })
            .collect(),
    );
    assert_eq!(changed(&|r| barracks(r).recipes = recipes), None);

    // Structure: a footprint's size, a flag, an optional part, a variant, a list's length or kinds.
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Peacekeeper).footprint = Footprint::Round { diameter: 30.0 }),
        change("Peacekeeper", "diameter")
    );
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Hornet).footprint = Footprint::Silhouette { w: 52.0, h: 48.0 }),
        change("Hornet", "w")
    );
    assert_eq!(
        changed(&|r| r.bases.get_mut(UnitBase::Mech).crushes = false),
        change("Mech", "crushes")
    );
    assert_eq!(
        changed(&|r| unit(r).mode_toggle = None),
        change("Peacekeeper", "mode_toggle")
    );
    assert_eq!(
        changed(&|r| r.defs.get_mut(ObjectKind::Disciple).energy = None),
        change("Disciple", "energy")
    );
    assert_eq!(
        changed(&|r| r.tuning.paths.resources_block = false),
        change("tuning", "resources_block")
    );
    assert_eq!(
        changed(&|r| barracks(r).recipes = &barracks(&mut Ruleset::builtin()).recipes[1..]),
        change("Barracks", "kind"),
    );
    assert_eq!(
        changed(&|r| tech(r).requires = None),
        change("ImprovedMetabolismL2", "requires")
    );
}

/// The Drone Operator's stock and its drone's tether (`crate::stock`, `crate::tether`): their numbers apply
/// live (the stock's size, start, price and frames, the leash and the battery); having one, what a stock holds and
/// its purchase rule are structure.
#[test]
fn a_stock_and_a_tether_are_structure_and_their_numbers_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn operator(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::DroneOperator).unit.as_mut().unwrap()
    }
    fn drone(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::OperatorDrone).unit.as_mut().unwrap()
    }

    assert_eq!(
        changed(&|r| {
            let stock = operator(r).stock.as_mut().unwrap();
            (stock.max, stock.start, stock.price, stock.frames) = (3, 2, 75, 200);
        }),
        None
    );
    assert_eq!(
        changed(&|r| {
            let tether = drone(r).tether.as_mut().unwrap();
            (tether.leash, tether.battery) = (10.0, 400);
        }),
        None
    );
    assert_eq!(changed(&|r| operator(r).stock = None), change("DroneOperator", "stock"));
    assert_eq!(
        changed(&|r| operator(r).stock.as_mut().unwrap().item = ObjectKind::Peacekeeper),
        change("DroneOperator", "item")
    );
    assert_eq!(
        changed(&|r| operator(r).stock.as_mut().unwrap().purchase = PurchaseRule::Queued),
        change("DroneOperator", "purchase")
    );
    assert_eq!(changed(&|r| drone(r).tether = None), change("OperatorDrone", "tether"));
    let stock = StockDef {
        item: ObjectKind::OperatorDrone,
        max: 1,
        start: 1,
        price: 50,
        frames: 160,
        purchase: PurchaseRule::OnceEnded,
    };
    assert_eq!(
        changed(&|r| unit(r).stock = Some(stock)),
        change("Peacekeeper", "stock")
    );
}

/// A vehicle deploy is structure, the type it leads into included (`crate::vehicle_deploy`: a type's order and
/// its panel's R follow it), and its frames are a number that applies live.
#[test]
fn a_vehicle_deploy_is_structure_and_its_frames_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    fn rig(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::ArtilleryRig).unit.as_mut().unwrap()
    }
    let change = |field| {
        Some(RuleField {
            entry: "ArtilleryRig",
            field,
        })
    };
    assert_eq!(changed(&|r| rig(r).vehicle_deploy.as_mut().unwrap().frames = 96), None);
    assert_eq!(changed(&|r| rig(r).vehicle_deploy = None), change("vehicle_deploy"));
    assert_eq!(
        changed(&|r| rig(r).vehicle_deploy.as_mut().unwrap().into = ObjectKind::Peacekeeper),
        change("into")
    );
    assert_eq!(
        changed(&|r| rig(r).vehicle_deploy.as_mut().unwrap().targeted = true),
        change("targeted")
    );
}

/// The Subterranean Transport's Burrow and Surface, a vehicle deploy row on each of its types, are structure, and
/// their frames apply live (`crate::underground`).
#[test]
fn the_transports_burrow_and_surface_are_structure_and_their_frames_live() {
    let builtin = Ruleset::builtin();
    for (kind, entry) in [
        (ObjectKind::SubterraneanTransport, "SubterraneanTransport"),
        (
            ObjectKind::SubterraneanTransportBurrowed,
            "SubterraneanTransportBurrowed",
        ),
    ] {
        let changed = |change: &dyn Fn(&mut UnitDef)| {
            let mut rules = Ruleset::builtin();
            change(rules.defs.get_mut(kind).unit.as_mut().unwrap());
            builtin.structural_diff(&rules)
        };
        let field = |field| Some(RuleField { entry, field });
        assert_eq!(changed(&|unit| unit.vehicle_deploy.as_mut().unwrap().frames = 96), None);
        assert_eq!(changed(&|unit| unit.vehicle_deploy = None), field("vehicle_deploy"));
        assert_eq!(
            changed(&|unit| unit.vehicle_deploy.as_mut().unwrap().into = ObjectKind::Peacekeeper),
            field("into")
        );
    }
}

/// An attack's surges are structure (`crate::surge`: whether a unit has Amplify follows them), and their numbers apply
/// live.
#[test]
fn a_surge_is_structure_and_its_numbers_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    fn surge(rules: &mut Ruleset) -> &mut Option<crate::defs::SurgeDef> {
        let unit = rules.defs.get_mut(ObjectKind::LaserBattery).unit.as_mut().unwrap();
        &mut unit.attack.as_mut().unwrap().surge
    }
    assert_eq!(changed(&|r| surge(r).as_mut().unwrap().draw = 20.0), None);
    assert_eq!(changed(&|r| surge(r).as_mut().unwrap().constant = 5.0), None);
    assert_eq!(
        changed(&|r| *surge(r) = None),
        Some(RuleField {
            entry: "LaserBattery",
            field: "surge",
        })
    );
}

/// `Ruleset::non_finite` names the first number that isn't finite: an attack's NaN Damage, an infinite
/// MaxHP, a tunable; none of the built-in rules'.
#[test]
fn a_number_that_isnt_finite_is_named() {
    assert_eq!(Ruleset::builtin().non_finite(), None);
    let named = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        rules.non_finite().map(|at| (at.entry, at.field))
    };
    assert_eq!(
        named(&|r| unit(r).attack.as_mut().unwrap().damage = f32::NAN),
        Some(("Peacekeeper", "damage"))
    );
    assert_eq!(
        named(&|r| r.defs.get_mut(ObjectKind::Guard).max_hp = Some(f32::INFINITY)),
        Some(("Guard", "max_hp"))
    );
    assert_eq!(
        named(&|r| r.tuning.vision.elevation_modifier = f32::NEG_INFINITY),
        Some(("tuning", "elevation_modifier"))
    );
}

/// The Hornet's ammo and the Airfield's assignments (`crate::aircraft`): their numbers apply live (the
/// rounds, the rearm frames and the capacity, and the landing's frames and the slots' layout,
/// `crate::landing`); having them, the Airfield's pads (`ExitRule::Pad`) and the HoverCraft's braking by drag alone
/// (`UnitBaseDef::brakes_by_drag`) are structure.
#[test]
fn ammo_and_an_airfield_are_structure_and_their_numbers_live() {
    use crate::defs::{AirfieldDef, AmmoDef, ExitRule, Rearm, StructureDef};
    use crate::sides::SideLetter;
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn hornet(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::Hornet).unit.as_mut().unwrap()
    }
    fn airfield(rules: &mut Ruleset) -> &mut StructureDef {
        rules.defs.get_mut(ObjectKind::Airfield).structure.as_mut().unwrap()
    }
    assert_eq!(
        changed(&|r| {
            let ammo = hornet(r).ammo.as_mut().unwrap();
            (ammo.max, ammo.rearm_ticks_per_ammo) = (3, 20);
        }),
        None
    );
    assert_eq!(changed(&|r| airfield(r).airfield.as_mut().unwrap().capacity = 6), None);
    assert_eq!(
        changed(&|r| {
            let support = airfield(r).airfield.as_mut().unwrap();
            (support.landing_ticks, support.slot_offset_su) = (8, 40.0);
        }),
        None
    );
    assert_eq!(changed(&|r| hornet(r).ammo = None), change("Hornet", "ammo"));
    let ammo = AmmoDef {
        max: 5,
        rearm_ticks_per_ammo: 32,
        rearm: Rearm::Assigned,
    };
    assert_eq!(changed(&|r| unit(r).ammo = Some(ammo)), change("Peacekeeper", "ammo"));
    // The rearming archetype is structure, and so is the service it names.
    let network = |service| Rearm::Network { service };
    assert_eq!(
        changed(&|r| hornet(r).ammo.as_mut().unwrap().rearm = network(ObjectKind::Vault)),
        change("Hornet", "rearm")
    );
    let mut vault = Ruleset::builtin();
    hornet(&mut vault).ammo.as_mut().unwrap().rearm = network(ObjectKind::Vault);
    let mut chamber = vault.clone();
    hornet(&mut chamber).ammo.as_mut().unwrap().rearm = network(ObjectKind::NullChamber);
    assert_eq!(vault.structural_diff(&chamber), change("Hornet", "service"));
    assert_eq!(
        changed(&|r| airfield(r).airfield = None),
        change("Airfield", "airfield")
    );
    let room = AirfieldDef {
        capacity: 4,
        landing_ticks: 16,
        slot_offset_su: 48.0,
    };
    assert_eq!(
        changed(&|r| r
            .defs
            .get_mut(ObjectKind::Barracks)
            .structure
            .as_mut()
            .unwrap()
            .airfield = Some(room)),
        change("Barracks", "airfield")
    );
    assert_eq!(
        changed(&|r| airfield(r).production.as_mut().unwrap().exits = ExitRule::Side(SideLetter::B)),
        change("Airfield", "exits")
    );
    assert_eq!(
        changed(&|r| r.bases.get_mut(UnitBase::HoverCraft).brakes_by_drag = false),
        change("HoverCraft", "brakes_by_drag")
    );
}

/// The supply loop (`crate::supply_run`): a Supply Chopper's landing frames and a Supply Tower's spot apply
/// live; being a Supply Chopper (`UnitDef::supply_chopper`) and a Supply Tower (`StructureDef::supply_tower`) is
/// structure, for their own types as for others, and so is the type of chopper a tower comes with
/// (`SupplyTowerDef::chopper`).
#[test]
fn a_supply_loop_is_structure_and_its_numbers_live() {
    use crate::defs::{StructureDef, SupplyChopperDef, SupplyTowerDef};
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn chopper(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::SupplyChopper).unit.as_mut().unwrap()
    }
    fn tower(rules: &mut Ruleset, kind: ObjectKind) -> &mut StructureDef {
        rules.defs.get_mut(kind).structure.as_mut().unwrap()
    }
    assert_eq!(
        changed(&|r| {
            chopper(r).landing.as_mut().unwrap().landing_ticks = 8;
            tower(r, ObjectKind::SupplyTower)
                .supply_tower
                .as_mut()
                .unwrap()
                .spot_offset_su = [16.0, 8.0];
        }),
        None
    );
    assert_eq!(
        changed(&|r| chopper(r).supply_chopper = None),
        change("SupplyChopper", "supply_chopper")
    );
    let numbers = SupplyChopperDef {};
    assert_eq!(
        changed(&|r| unit(r).supply_chopper = Some(numbers)),
        change("Peacekeeper", "supply_chopper")
    );
    assert_eq!(
        changed(&|r| tower(r, ObjectKind::SupplyTower).supply_tower = None),
        change("SupplyTower", "supply_tower")
    );
    let spot = SupplyTowerDef {
        chopper: ObjectKind::SupplyChopper,
        spot_offset_su: [0.0, 0.0],
    };
    assert_eq!(
        changed(&|r| tower(r, ObjectKind::Barracks).supply_tower = Some(spot)),
        change("Barracks", "supply_tower")
    );
    assert_eq!(
        changed(&|r| tower(r, ObjectKind::SupplyTower).supply_tower.as_mut().unwrap().chopper = ObjectKind::Hornet),
        change("SupplyTower", "chopper")
    );
}

/// The Null Chamber's service (`StructureDef::chamber`, `network::services`): its numbers apply live (the
/// slots, the turn, and the buff's duration, sight, detection and reduction); having one is structure, the Null
/// Chamber's as another type's.
#[test]
fn a_chamber_is_structure_and_its_numbers_live() {
    use crate::defs::{ChamberDef, StructureDef};
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn structure(rules: &mut Ruleset, kind: ObjectKind) -> &mut StructureDef {
        rules.defs.get_mut(kind).structure.as_mut().unwrap()
    }
    let numbers = ChamberDef {
        slots: 2,
        turn: 3.0,
        duration: 10.0,
        sight: 1.0,
        detection: 2.0,
        reduction: 0.5,
        speed: 1.5,
    };
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::NullChamber).chamber = Some(numbers)),
        None
    );
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::NullChamber).chamber = None),
        change("NullChamber", "chamber")
    );
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::Hideout).chamber = Some(numbers)),
        change("Hideout", "chamber")
    );
}

/// The Disciple's Mirage (`crate::mirage`): its numbers apply live (its cost, its count of illusions, their
/// offset and the damage they take; the search for a blocked spot's and the cloud's linger, tunables); having it, a
/// spell of a unit's (`SpellDef::Mirage`), is structure.
#[test]
fn a_mirage_is_structure_and_its_numbers_live() {
    use crate::defs::{MirageDef, SpellDef};
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn disciple(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::Disciple).unit.as_mut().unwrap()
    }
    let mirage = *ObjectKind::Disciple
        .def()
        .unit
        .as_ref()
        .unwrap()
        .mirage()
        .expect("the Disciple casts it");
    let other = MirageDef {
        cost: 60.0,
        illusions: 3,
        offset: 1.5,
        damage_taken: 3.0,
    };
    let with = |spells: &[SpellDef], mirage: Option<MirageDef>| -> &'static [SpellDef] {
        let kept = spells.iter().filter(|spell| spell.mirage().is_none()).copied();
        Vec::leak(kept.chain(mirage.map(SpellDef::Mirage)).collect())
    };
    assert_eq!(
        changed(&|r| disciple(r).spells = with(disciple(r).spells, Some(other))),
        None,
        "its numbers"
    );
    assert_eq!(
        changed(&|r| {
            let spells = &mut r.tuning.spells;
            (spells.mirage_search_step_su, spells.mirage_search_radius_gu) = (4.0, 5.0);
        }),
        None,
        "the tunables"
    );
    assert_eq!(
        changed(&|r| r.fields.get_mut(crate::defs::FieldKind::Cloud).linger = Some(0.0)),
        None,
        "the cloud's linger"
    );
    assert_eq!(
        changed(&|r| disciple(r).spells = with(disciple(r).spells, None)),
        change("Disciple", "spells")
    );
    assert_eq!(
        changed(&|r| unit(r).spells = with(&[], Some(mirage))),
        change("Peacekeeper", "spells")
    );
}

/// A cast on itself (`sim/cast_self.rs`) is structure, its effect's time and its Cooldown live numbers.
#[test]
fn a_cast_on_itself_is_structure_and_its_numbers_live() {
    use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef};
    let with = |time: u32, cooldown: u32| {
        let mut rules = Ruleset::builtin();
        let unit = rules.defs.get_mut(ObjectKind::SabreLegionnaire).unit.as_mut().unwrap();
        let mut spells = unit.spells.to_vec();
        spells.push(SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Stasis,
            gate: None,
            flying_only: false,
            cost: CastCost::Free,
            time,
            cooldown,
        }));
        unit.spells = Vec::leak(spells);
        rules
    };
    let rules = with(48, 480);
    assert!(Ruleset::builtin().structural_diff(&rules).is_some(), "a new cast");
    assert_eq!(rules.structural_diff(&with(60, 320)), None, "its numbers");
}

/// An anchor's launch (`crate::anchor`) is structure, its speed, MaxDistance and Cooldown live numbers.
#[test]
fn an_anchor_is_structure_and_its_numbers_live() {
    use crate::defs::{AnchorDef, CastCost, SpellDef};
    let with = |speed: f32, max_distance: f32, cooldown: u32| {
        let mut rules = Ruleset::builtin();
        let unit = rules.defs.get_mut(ObjectKind::SabreLegionnaire).unit.as_mut().unwrap();
        let mut spells = unit.spells.to_vec();
        spells.push(SpellDef::Anchor(AnchorDef {
            speed,
            max_distance,
            cost: CastCost::Free,
            cooldown,
        }));
        unit.spells = Vec::leak(spells);
        rules
    };
    let rules = with(16.0, 8.0, 240);
    assert!(Ruleset::builtin().structural_diff(&rules).is_some(), "a new spell");
    assert_eq!(rules.structural_diff(&with(12.0, 6.0, 320)), None, "its numbers");
}

/// A targeted unit cast's Cooldown (`crate::ability_cooldown`) applies live; whether it costs energy is structure.
#[test]
fn a_cast_s_cooldown_lives_and_a_free_cost_is_structure() {
    use crate::defs::{CastCost, SpellDef};
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut SpellDef)| {
        let mut rules = Ruleset::builtin();
        let battery = rules.defs.get_mut(ObjectKind::ShieldBattery).unit.as_mut().unwrap();
        let mut spells = battery.spells.to_vec();
        spells.iter_mut().for_each(change);
        battery.spells = Vec::leak(spells);
        builtin.structural_diff(&rules)
    };
    let cast = |change: fn(&mut crate::defs::OnUnitDef)| {
        move |spell: &mut SpellDef| {
            if let SpellDef::OnUnit(cast) = spell {
                change(cast);
            }
        }
    };
    assert_eq!(changed(&cast(|c| c.cooldown = 160)), None, "its Cooldown");
    assert!(changed(&cast(|c| c.cost = CastCost::Free)).is_some(), "no energy");
}

/// A targeted unit cast's bases, whether it has a leash and whether it may be Shift-queued are structure, as a Disable
/// and a cast on enemies only are; a leash's length applies live (`crate::disable`).
#[test]
fn a_cast_s_bases_leash_and_queueing_are_structure_and_a_leash_s_length_lives() {
    use crate::defs::{CastTargets, OnUnitDef, OnUnitEffect, SpellDef, UnitBase};
    let changed = |from: fn(&mut OnUnitDef), to: fn(&mut OnUnitDef)| {
        let with = |change: fn(&mut OnUnitDef)| {
            let mut rules = Ruleset::builtin();
            let battery = rules.defs.get_mut(ObjectKind::ShieldBattery).unit.as_mut().unwrap();
            let mut spells = battery.spells.to_vec();
            for spell in &mut spells {
                if let SpellDef::OnUnit(cast) = spell {
                    change(cast);
                }
            }
            battery.spells = Vec::leak(spells);
            rules
        };
        with(from).structural_diff(&with(to))
    };
    let none = |_: &mut OnUnitDef| {};
    let leashed = |c: &mut OnUnitDef| c.leash = Some(9.0);
    assert!(changed(none, |c| c.bases = &[UnitBase::Mech]).is_some(), "its bases");
    assert!(
        changed(|c| c.bases = &[UnitBase::Mech], |c| c.bases = &[UnitBase::HoverVehicle]).is_some(),
        "a base"
    );
    assert!(changed(none, leashed).is_some(), "a leash");
    assert_eq!(changed(leashed, |c| c.leash = Some(12.0)), None, "its length");
    assert!(changed(none, |c| c.queueable = false).is_some(), "not queueable");
    assert!(
        changed(none, |c| c.effect = OnUnitEffect::Disable).is_some(),
        "a Disable"
    );
    assert!(
        changed(none, |c| c.targets = CastTargets::Enemy).is_some(),
        "enemies only"
    );
}

/// A Disable's def, its bases, leash and queueing, reads back as it was written (`a_ruleset_reads_back_as_it_was_written`).
#[test]
fn a_disable_reads_back_as_it_was_written() {
    use crate::defs::{CastCost, CastTargets, OnUnitDef, OnUnitEffect, SpellDef, UnitBase};
    let mut rules = Ruleset::builtin();
    let unit = rules.defs.get_mut(ObjectKind::SabreLegionnaire).unit.as_mut().unwrap();
    unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Disable,
        cost: CastCost::Free,
        range: Some(5.0),
        targets: CastTargets::Enemy,
        time: 80,
        amount: 0.0,
        cooldown: 320,
        bases: &[UnitBase::WheeledVehicle, UnitBase::Mech],
        gate: None,
        leash: Some(8.0),
        queueable: false,
    })]);
    let json = serde_json::to_value(&rules).unwrap();
    let cast = &json["defs"]["SabreLegionnaire"]["unit"]["spells"][0]["OnUnit"];
    assert_eq!(
        (&cast["leash"], &cast["queueable"]),
        (&serde_json::json!(8.0), &serde_json::json!(false))
    );
    let back: Ruleset = serde_json::from_value(json).unwrap();
    assert_eq!(back, rules);
    assert!(back.check().is_none(), "a valid Disable");
}

/// The Shadebringer's tank, the fields and the Vault's service (`crate::patches`, `network::services`): their numbers
/// apply live (a tank's capacity, refill and least charge, a toggle's drain, a field's radius, life and slow, the
/// Vault's slots, and the trail's spacing, a tunable); having a tank, whether it starts full, its toggles and what they
/// lay, whether a field lingers or slows and which bases, and having a Vault's service are structure.
#[test]
fn a_tank_its_fields_and_a_vault_are_structure_and_their_numbers_live() {
    use crate::defs::{
        PatchKind, PoolDef, PoolStart, Refill, SlowDef, StructureDef, TankDef, ToggleDef, UnitBase, VaultDef,
    };
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn shadebringer(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::Shadebringer).unit.as_mut().unwrap()
    }
    fn structure(rules: &mut Ruleset, kind: ObjectKind) -> &mut StructureDef {
        rules.defs.get_mut(kind).structure.as_mut().unwrap()
    }
    let tank = ObjectKind::Shadebringer
        .def()
        .unit
        .as_ref()
        .unwrap()
        .tank
        .expect("its tank");
    let sludge = tank.toggles[0];
    let toggles = |toggles: Vec<ToggleDef>| -> &'static [ToggleDef] { Vec::leak(toggles) };
    let numbers = TankDef {
        pool: PoolDef {
            max: 50.0,
            refill: Refill::Service(20.0),
            min: 3.0,
            ..tank.pool
        },
        toggles: toggles(vec![
            ToggleDef { drain: 4.0, ..sludge },
            ToggleDef {
                drain: 6.0,
                ..tank.toggles[1]
            },
        ]),
    };
    assert_eq!(changed(&|r| shadebringer(r).tank = Some(numbers)), None, "its numbers");
    let field = *PatchKind::Sludge.def();
    let slow = field.slow.expect("sludge slows");
    let fields_numbers = |r: &mut Ruleset| {
        *r.fields.get_mut(crate::defs::FieldKind::Sludge) = crate::defs::FieldDef {
            radius: 48.0,
            life: 3.0,
            slow: Some(SlowDef {
                by: 0.9,
                after: 0.5,
                ..slow
            }),
            ..field
        };
        r.fields.get_mut(crate::defs::FieldKind::Smoke).life = 1.0;
    };
    assert_eq!(changed(&fields_numbers), None, "the fields' numbers");
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::Vault).vault = Some(VaultDef { slots: 5 })),
        None,
        "the Vault's slots"
    );
    assert_eq!(changed(&|r| r.tuning.patches.spacing = 8.0), None, "the tunable");
    assert_eq!(
        changed(&|r| shadebringer(r).tank = None),
        change("Shadebringer", "tank"),
        "its tank, and its toggles"
    );
    assert_eq!(
        changed(&|r| shadebringer(r).tank = Some(TankDef {
            pool: PoolDef {
                start: PoolStart::Empty,
                ..tank.pool
            },
            ..tank
        })),
        change("Shadebringer", "start")
    );
    let smoke = ToggleDef {
        lays: PatchKind::Smoke,
        ..sludge
    };
    assert_eq!(
        changed(&|r| shadebringer(r).tank = Some(TankDef {
            toggles: toggles(vec![sludge]),
            ..tank
        })),
        change("Shadebringer", "toggles"),
        "Cover's toggle"
    );
    assert_eq!(
        changed(&|r| shadebringer(r).tank = Some(TankDef {
            toggles: toggles(vec![smoke, smoke]),
            ..tank
        })),
        change("Shadebringer", "lays")
    );
    assert_eq!(
        changed(&|r| r.fields.get_mut(crate::defs::FieldKind::Smoke).blocks_sight = false),
        change("Smoke", "blocks_sight")
    );
    assert_eq!(
        changed(&|r| r.fields.get_mut(crate::defs::FieldKind::Sludge).blocks_sight = true),
        change("Sludge", "blocks_sight")
    );
    assert_eq!(
        changed(&|r| r.fields.get_mut(crate::defs::FieldKind::Sludge).slow = None),
        change("Sludge", "slow")
    );
    assert_eq!(
        changed(&|r| r.fields.get_mut(crate::defs::FieldKind::Smoke).linger = Some(2.0)),
        change("Smoke", "linger")
    );
    assert_eq!(
        changed(
            &|r| r.fields.get_mut(crate::defs::FieldKind::Sludge).slow = Some(SlowDef {
                bases: &[UnitBase::LightInfantry],
                ..slow
            })
        ),
        change("Sludge", "bases")
    );
    assert_eq!(changed(&|r| unit(r).tank = Some(tank)), change("Peacekeeper", "tank"));
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::Vault).vault = None),
        change("Vault", "vault")
    );
    assert_eq!(
        changed(&|r| structure(r, ObjectKind::Hideout).vault = Some(VaultDef { slots: 2 })),
        change("Hideout", "vault")
    );
}

/// A carrier's hold is structure, what it takes and its rear hatch included (`crate::carry`: who boards, and where,
/// and the panel's F, follow it), and its numbers apply live (its capacity, a base's places); a type's own Domain,
/// crushing and yielding over its base's are structure too (`UnitDef::domain`: its collision layer and its grids
/// follow it).
#[test]
fn a_hold_and_a_domain_are_structure_and_the_hold_s_numbers_live() {
    use crate::defs::{CarrierArchetype, CarrierDef, Domain, Places, UnitBase};
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn transport(rules: &mut Ruleset) -> &mut UnitDef {
        rules
            .defs
            .get_mut(ObjectKind::SubterraneanTransport)
            .unit
            .as_mut()
            .unwrap()
    }
    let hold = |capacity, base, places| CarrierDef {
        capacity,
        places: Vec::leak(vec![Places { base, places }]),
        archetype: CarrierArchetype::Ground {
            loading_state: Some(Domain::Ground),
        },
        rear: true,
        ..CarrierDef::NONE
    };
    assert_eq!(changed(&|r| transport(r).carries.as_mut().unwrap().capacity = 6), None);
    assert_eq!(
        changed(&|r| transport(r).carries.as_mut().unwrap().rear = false),
        change("SubterraneanTransport", "rear"),
        "where they board and come out"
    );
    let heavy = |places| hold(4, UnitBase::HeavyInfantry, places);
    let light = Places {
        base: UnitBase::LightInfantry,
        places: 2,
    };
    let both = |places| CarrierDef {
        places: Vec::leak(vec![light, heavy(places).places[0]]),
        ..heavy(places)
    };
    assert_eq!(
        changed(&|r| transport(r).carries = Some(both(2))),
        None,
        "a base's places"
    );
    assert_eq!(
        changed(&|r| transport(r).carries = None),
        change("SubterraneanTransport", "carries")
    );
    assert_eq!(
        changed(&|r| transport(r).carries = Some(heavy(1))),
        change("SubterraneanTransport", "base"),
        "a base it takes no more"
    );
    assert_eq!(
        changed(&|r| unit(r).carries = Some(hold(4, UnitBase::HeavyInfantry, 1))),
        change("Peacekeeper", "carries")
    );
    assert_eq!(
        changed(&|r| transport(r).domain = None),
        change("SubterraneanTransport", "domain")
    );
    assert_eq!(
        changed(&|r| transport(r).domain = Some(Domain::Air)),
        change("SubterraneanTransport", "domain")
    );
    assert_eq!(
        changed(&|r| transport(r).crushes = Some(false)),
        change("SubterraneanTransport", "crushes")
    );
    assert_eq!(
        changed(&|r| transport(r).yields = None),
        change("SubterraneanTransport", "yields")
    );
    assert_eq!(
        changed(&|r| unit(r).domain = Some(Domain::Ground)),
        change("Peacekeeper", "domain")
    );
}

/// The Prism's thrusts (`crate::thrust`): their numbers apply live (its charges, each thrust's distance and frames);
/// having thrusts is structure, the Prism's as another type's.
#[test]
fn thrusts_are_structure_and_their_numbers_live() {
    use crate::defs::ThrustDef;
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn unit(rules: &mut Ruleset, kind: ObjectKind) -> &mut UnitDef {
        rules.defs.get_mut(kind).unit.as_mut().unwrap()
    }
    let numbers = ThrustDef {
        charges: 5,
        distance: 6.0,
        frames: 8,
    };
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Prism).thrust = Some(numbers)),
        None,
        "its numbers"
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Prism).thrust = None),
        change("Prism", "thrust")
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Phantom).thrust = Some(numbers)),
        change("Phantom", "thrust")
    );
}

/// One way only (`network::lets_in`): `UnitDef::one_way` is in a ruleset's data, the Prism's `true`, and reads back
/// from it; it is structure, the Prism's as another type's.
#[test]
fn one_way_is_data_and_structure() {
    let builtin = Ruleset::builtin();
    let change = |entry, field| Some(RuleField { entry, field });
    let mut json = serde_json::to_value(&builtin).unwrap();
    assert_eq!(json["defs"]["Prism"]["unit"]["one_way"], true);
    json["defs"]["Specter"]["unit"]["one_way"] = true.into();
    let back: Ruleset = serde_json::from_value(json).unwrap();
    assert_eq!(builtin.structural_diff(&back), change("Specter", "one_way"));
    let mut rules = Ruleset::builtin();
    rules.defs.get_mut(ObjectKind::Prism).unit.as_mut().unwrap().one_way = false;
    assert_eq!(builtin.structural_diff(&rules), change("Prism", "one_way"));
}

/// A projectile's fixed fall (`AttackAttrs::fall_ticks`): having one is structure, its frames apply live; and so do
/// the Specter's rearming and its time at the air doors.
#[test]
fn a_fixed_fall_is_structure_and_its_frames_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    fn specter(rules: &mut Ruleset) -> &mut UnitDef {
        rules.defs.get_mut(ObjectKind::Specter).unit.as_mut().unwrap()
    }
    let bomb = |r: &mut Ruleset| specter(r).attack.as_mut().unwrap().fall_ticks = Some(40);
    assert_eq!(changed(&bomb), None);
    assert_eq!(
        changed(&|r| {
            let unit = specter(r);
            unit.air_door_ticks = 30;
            unit.ammo.as_mut().unwrap().rearm_ticks_per_ammo = 200;
        }),
        None
    );
    assert_eq!(
        changed(&|r| specter(r).attack.as_mut().unwrap().fall_ticks = None),
        change("Specter", "fall_ticks")
    );
    assert_eq!(
        changed(&|r| unit(r).attack.as_mut().unwrap().fall_ticks = Some(24)),
        change("Peacekeeper", "fall_ticks")
    );
}

/// A ruleset is moved, cloned and deserialized by value on the client's threads and the sim's, whose stacks are a few
/// MiB, and a debug build keeps several copies of a value on the stack where it is built or moved: its tables'
/// values are behind pointers (`Table`), so that a ruleset's size doesn't grow with the kinds and bases added.
#[test]
fn a_ruleset_holds_its_tables_behind_pointers() {
    let size = std::mem::size_of::<Ruleset>();
    assert!(size <= 1024, "a ruleset of {size} bytes");
}

/// An attack's falloff (damage by distance, `AttackAttrs::falloff`) is structure, and its MinDamage applies live.
#[test]
fn a_falloff_is_structure_and_its_min_damage_lives() {
    let with = |min_damage: Option<f32>| {
        let mut rules = Ruleset::builtin();
        let unit = rules.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().unwrap();
        unit.attack.as_mut().unwrap().falloff = min_damage.map(|min_damage| crate::defs::Falloff { min_damage });
        rules
    };
    assert_eq!(with(Some(3.0)).structural_diff(&with(Some(5.0))), None);
    assert_eq!(
        with(None).structural_diff(&with(Some(3.0))),
        Some(RuleField {
            entry: "Peacekeeper",
            field: "falloff",
        })
    );
}

/// An attack's damage ramp (`AttackAttrs::ramp`) is structure, and so is whether it has a cap; its step and cap apply
/// live.
#[test]
fn a_ramp_is_structure_and_its_step_and_cap_live() {
    let with = |ramp: Option<(f32, Option<f32>)>| {
        let mut rules = Ruleset::builtin();
        let unit = rules.defs.get_mut(ObjectKind::Peacekeeper).unit.as_mut().unwrap();
        unit.attack.as_mut().unwrap().ramp = ramp.map(|(step, cap)| crate::defs::RampDef { step, cap });
        rules
    };
    assert_eq!(
        with(Some((1.2, Some(18.0)))).structural_diff(&with(Some((1.0, Some(9.0))))),
        None
    );
    assert_eq!(
        with(None).structural_diff(&with(Some((1.2, Some(18.0))))),
        Some(RuleField {
            entry: "Peacekeeper",
            field: "ramp",
        })
    );
    assert_eq!(
        with(Some((1.0, None))).structural_diff(&with(Some((1.0, Some(9.0))))),
        Some(RuleField {
            entry: "Peacekeeper",
            field: "cap",
        })
    );
}

/// Who a Shield Regeneration Aura affects (`crate::regeneration_aura`) is structure, its radius and bonus live numbers.
#[test]
fn who_an_aura_affects_is_structure_and_its_numbers_live() {
    use crate::defs::TargetDomain;
    let with = |affects: TargetDomain, radius: f32, bonus: f32| {
        let mut rules = Ruleset::builtin();
        let unit = rules.defs.get_mut(ObjectKind::ShieldBattery).unit.as_mut().unwrap();
        let aura = unit.regeneration_aura.as_mut().unwrap();
        (aura.affects, aura.radius, aura.bonus) = (affects, radius, bonus);
        rules
    };
    let builtin = Ruleset::builtin();
    assert_eq!(
        builtin.structural_diff(&with(TargetDomain::Ground, 7.0, 3.0)),
        None,
        "its numbers"
    );
    assert!(
        builtin
            .structural_diff(&with(TargetDomain::Universal, 5.0, 2.0))
            .is_some(),
        "who it affects"
    );
}
