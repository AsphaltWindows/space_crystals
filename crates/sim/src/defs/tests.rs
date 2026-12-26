use super::*;
use ::serde::Deserialize;
use ::serde::de::IntoDeserializer;
use ::serde::de::value::{Error as ValueError, U32Deserializer};

/// The types that hold units: every exit opposite its entrance, and what `defs_are_consistent` checks of their holds
/// and their occupants' fire.
mod holds;
/// The types that research: what `defs_are_consistent` checks of them.
mod research;
/// The defs as plain data: every def through JSON and back.
mod serde;

/// Every variant, found through serde's derived `Deserialize`, which accepts a unit
/// variant by its declaration index and rejects the first index past the last variant.
fn declared_kinds() -> Vec<ObjectKind> {
    (0u32..)
        .map_while(|i| {
            let index: U32Deserializer<ValueError> = i.into_deserializer();
            ObjectKind::deserialize(index).ok()
        })
        .collect()
}

#[test]
fn all_lists_every_kind_in_declaration_order() {
    assert!(!ObjectKind::ALL.is_empty());
    assert_eq!(ObjectKind::ALL, declared_kinds().as_slice());
}

/// The registry's order and names are stored: the order in the state hash (`hash.rs`), the names in saves, replays and
/// maps. New kinds go last.
#[test]
fn every_kind_keeps_its_place_and_name() {
    let names: Vec<String> = ObjectKind::ALL
        .iter()
        .map(|kind| serde_json::to_string(kind).unwrap())
        .collect();
    let expected = [
        "CrystalPatch",
        "SupplyDeliveryStation",
        "Peacekeeper",
        "Guard",
        "DeploymentCenter",
        "Generator",
        "Barracks",
        "ExtractionFacility",
        "ExtractionPlate",
        "Drone",
        "Beacon",
        "EgressNode",
        "RoboPortal",
        "BioPortal",
        "SabreLegionnaire",
        "RifleLegionnaire",
        "PeacekeeperShielded",
        "Agent",
        "Tunnel",
        "Hideout",
        "OpticsLab",
        "ChemicalPlant",
        "Grenadier",
        "LaserTurret",
        "Recruit",
        "Militant",
        "Gunner",
        "RecruitmentHall",
        "Storage",
        "Armory",
        "Gunworks",
        "Garrison",
        "Junkyard",
        "GreasePit",
        "Airstrip",
        "ScrapHangar",
        "Altar",
        "Temple",
        "Cathedral",
        "Shrine",
        "Disciple",
        "Seeker",
        "Sparrow",
        "HandOfHeaven",
        "PrayerMobile",
        "CareerCampus",
        "FieldEngineer",
        "Arsenal",
        "Rocketman",
        "Factory",
        "Airfield",
        "AdvancedMechanics",
        "PropulsionLabs",
        "IndustrialPowerplant",
        "RadarStation",
        "DefenseSystem",
        "MissileTurret",
        "Outpost",
        "Bunker",
        "FirstAidTent",
        "SupplyTower",
        "Raptor",
        "Twister",
        "Prospector",
        "ArtilleryRig",
        "ArtilleryRigDeployed",
        "Hornet",
        "Dragonfly",
        "DroneOperator",
        "OperatorDrone",
        "SupplyChopper",
        "Mine",
        "Vault",
        "VehicleAssembly",
        "Forge",
        "NullChamber",
        "AerospaceAssembly",
        "OrbitalCommand",
        "AssaultBike",
        "Shadebringer",
        "LaserBattery",
        "LaserBatteryDeployed",
        "SubterraneanTransport",
        "SubterraneanTransportBurrowed",
        "Phantom",
        "Specter",
        "Prism",
    ];
    assert_eq!(names[..expected.len()], expected.map(|name| format!("\"{name}\"")));
    for (index, &kind) in ObjectKind::ALL.iter().enumerate() {
        assert_eq!(kind as usize, index, "{kind:?}");
    }
}

#[test]
fn defs_are_consistent() {
    for &kind in ObjectKind::ALL {
        let def = kind.def();
        let name = def.name;
        assert_eq!(def.kind, kind, "{name}: def of the wrong kind");
        assert!(!name.is_empty(), "{kind:?}: empty name");
        match def.footprint {
            Footprint::Tiles { w, h } => {
                assert!((1..=16).contains(&w) && (1..=16).contains(&h), "{name}: {w}×{h} tiles");
                assert_ne!(def.category, Category::Unit, "{name}: units have silhouettes");
            }
            Footprint::Silhouette { w, h } => {
                assert!(
                    w.is_finite() && w > 0.0 && h.is_finite() && h > 0.0,
                    "{name}: {w}×{h} su"
                );
                // And the mine is closer to a permanently deployed unit.
                assert!(
                    matches!(def.category, Category::Unit | Category::Mine),
                    "{name}: only units and mines have silhouettes"
                );
            }
            Footprint::Round { diameter } => {
                assert!(diameter.is_finite() && diameter > 0.0, "{name}: {diameter} su across");
                assert_eq!(
                    def.category,
                    Category::Unit,
                    "{name}: only units have round Silhouettes"
                );
                assert!(!def.silhouette_turns(), "{name}: the same at every facing");
            }
            footprint @ (Footprint::Trapezoid { .. }
            | Footprint::Oval { .. }
            | Footprint::RoundedRect { .. }
            | Footprint::RoundedTrapezoid { .. }
            | Footprint::Diamond { .. }) => {
                let built = match footprint {
                    Footprint::Trapezoid {
                        length, front, rear, ..
                    } => Footprint::trapezoid(length, front, rear),
                    Footprint::Oval { length, width, .. } => Footprint::oval(length, width),
                    Footprint::RoundedRect {
                        length, width, radius, ..
                    } => Footprint::rounded_rect(length, width, radius),
                    Footprint::RoundedTrapezoid {
                        length,
                        front,
                        rear,
                        radius,
                        ..
                    } => Footprint::rounded_trapezoid(length, front, rear, radius),
                    Footprint::Diamond { side, .. } => Footprint::diamond(side),
                    _ => unreachable!(),
                };
                assert_eq!(footprint, built, "{name}: its vertices aren't its builder's");
                let size = def.silhouette().unwrap_or_default();
                assert!(size.is_finite() && size.min_element() > 0.0, "{name}: {size} su");
                assert_eq!(
                    def.category,
                    Category::Unit,
                    "{name}: only units have polygon Silhouettes"
                );
            }
        }
        assert!(
            def.sight_range.is_finite() && def.sight_range >= 0.0,
            "{name}: sight range"
        );
        match def.max_hp {
            Some(hp) => assert!(def.destructible && hp.is_finite() && hp > 0.0, "{name}: max HP {hp}"),
            None => assert!(!def.destructible, "{name}: destructible without max HP"),
        }
        // `systems/combat.md > Shields > MaxShields`: Colonists units and buildings only, defined per entity alongside
        // MaxHP.
        let colonists = def.faction == Some(Faction::Colonists);
        assert_eq!(def.max_shields.is_some(), colonists, "{name}: MaxShields");
        if let Some(shields) = def.max_shields {
            assert!(
                def.max_hp.is_some() && shields.is_finite() && shields > 0.0,
                "{name}: MaxShields {shields}"
            );
        }
        let Armor { point } = def.armor;
        assert!(point.is_finite() && point >= 0.0, "{name}: armour {point}");
        if def.category == Category::Resource {
            // `core/map.md > Resource`: indestructible, unowned (no faction), no vision.
            assert!(
                !def.destructible && def.max_hp.is_none(),
                "{name}: resources are indestructible"
            );
            assert_eq!(def.faction, None, "{name}: resources belong to no faction");
            assert_eq!(def.sight_range, 0.0, "{name}: resources provide no vision");
            assert_eq!(def.armor, Armor::NONE, "{name}: resources have no armour");
        }
        if def.category == Category::Mine {
            // `factions/gdo/units/twister.md > Mines`: a Twister's mine, which enemies can attack and kill, and its
            // owner can select, like a unit.
            assert_eq!(def.faction, Some(Faction::Gdo), "{name}: the GDO's mine");
            assert!(def.destructible && def.selectable, "{name}: a mine");
        }
        // `core/map_editor.md > Per-object Resource Values`: the map resources have them, each its own kind's, and
        // valid; no other type has any.
        assert_eq!(
            def.default_settings.is_some(),
            def.category == Category::Resource,
            "{name}: per-object values"
        );
        if let Some(settings) = def.default_settings {
            assert_eq!(
                (settings.kind(), settings.check()),
                (kind, Ok(())),
                "{name}: {settings:?}"
            );
        }
        // Exactly the structures have structure attributes. Every structure so far is a destructible building
        // of a faction, on whole tiles of flat ground but for the underground ones (`core/map.md > Elevation >
        // Structures only on flat terrain`), whose footprint its symmetry type allows (`core/entities.md >
        // Structure Type`: only ABAB, ABAC and ABCD may be oblong).
        assert_eq!(
            def.structure.is_some(),
            def.category == Category::Structure,
            "{name}: structure attributes"
        );
        if let Some(structure) = &def.structure {
            structure_is_consistent(def, structure);
        }
        // Exactly the units have unit attributes, and their movement attributes are their base's model.
        assert_eq!(
            def.unit.is_some(),
            def.category == Category::Unit,
            "{name}: unit attributes"
        );
        if let Some(unit) = &def.unit {
            unit_is_consistent(def, unit);
        }
    }
}

/// `defs_are_consistent` for a structure type. Every structure so far is a destructible building of a faction, on
/// whole tiles of flat ground (`core/map.md > Elevation > Structures only on flat terrain`) but for the underground
/// ones, whose footprint its symmetry type allows (`core/entities.md > Structure Type`): only ABAB, ABAC and ABCD may
/// be oblong.
fn structure_is_consistent(def: &ObjectDef, structure: &StructureDef) {
    let name = def.name;
    let (w, h) = def.tile_size().expect("structures are tile-based");
    assert!(
        w == h || structure.symmetry.allows_oblong(),
        "{name}: {w}×{h} with {:?}",
        structure.symmetry
    );
    if structure.symmetry == SymmetryType::AAAA {
        assert_eq!(w, h, "{name}: AAAA is square");
    }
    assert!(def.destructible && def.max_hp.is_some(), "{name}: destructible");
    assert!(def.faction.is_some(), "{name}: structures belong to a faction");
    // The underground structures are the Syndicate's expansions, which may be placed on sloped tiles; every other
    // structure stands on flat ground.
    assert_eq!(def.needs_flat_ground, !structure.underground, "{name}: flat ground");
    assert!(
        !structure.underground || def.faction == Some(Faction::Syndicate),
        "{name}: underground"
    );
    tunnel_is_consistent(def, structure);
    requires_are_consistent(def, def.kind, structure.requires);
    if let Some(attack) = &structure.attack {
        attack_is_consistent(name, attack);
    }
    assert!(def.selectable, "{name}: selectable");
    // What a structure goes onto is a map resource (the plate's patch), and seeding the build area is the GDO's
    // (`factions/gdo/structures/README.md > GDOBuildArea`).
    if let Some(onto) = structure.onto {
        assert_eq!(onto.def().category, Category::Resource, "{name} goes onto {onto:?}");
    }
    assert!(
        !structure.seeds_build_area || def.faction == Some(Faction::Gdo),
        "{name}: seeds a build area"
    );
    // The Colonists have neither Power nor a build area (`defs/colonists.rs`).
    if def.faction == Some(Faction::Colonists) {
        assert_eq!(
            (structure.power, structure.build_radius_extension),
            (0, 0),
            "{name}: Power, BuildRadiusExtension"
        );
    }
    // `Constructs`, and the Beacon's Warp In list (`factions/colonists/economy.md > Warp In > Constructs List`):
    // buildings of the type's own faction, each listed once, each taking time, and short enough for their progress in
    // fixed point (`crate::construction`). A type has one list or the other: the Beacon warps in, it is no GDO-style
    // constructor. Nothing warps in a Beacon.
    assert!(
        structure.constructs.is_empty() || structure.warp_in.is_empty(),
        "{name}: constructs and warps in"
    );
    let longest = u32::MAX / crate::economy::RATIO_ONE;
    for recipes in [structure.constructs, structure.warp_in] {
        for (i, recipe) in recipes.iter().enumerate() {
            let built = recipe.kind.def();
            assert!(
                built.structure.is_some() && built.faction == def.faction && recipe.kind != ObjectKind::Beacon,
                "{name} builds {:?}",
                recipe.kind
            );
            assert!((1..=longest).contains(&recipe.frames), "{name}: {recipe:?}");
            assert!(
                recipes[..i].iter().all(|r| r.kind != recipe.kind),
                "{name} lists {:?} twice",
                recipe.kind
            );
            requires_are_consistent(def, recipe.kind, recipe.requires);
        }
    }
    // `Produces`: units of the producer's own faction, each listed once, each taking time, out of sides its
    // SymmetryType has: a `Side` rule's letter names exactly one side (the Barracks' B), a `Sides` rule's several (the
    // Recruitment Hall's four A sides), each open letter of a `Centre` rule at least one (the portals' energy doorway),
    // a `Runway`'s two ends one each. A producer that recruits by itself has one recipe, what it recruits, and an area
    // at least as large as its footprint.
    if let Some(production) = &structure.production {
        let letters = structure.symmetry.letters();
        let count = |letter| letters.iter().filter(|&&l| l == letter).count();
        match production.exits {
            ExitRule::Side(letter) => assert_eq!(count(letter), 1, "{name}: exit side {letter:?}"),
            ExitRule::Sides(letter) => assert!(count(letter) >= 2, "{name}: exit sides {letter:?}"),
            ExitRule::Centre(exits) => {
                assert!(!exits.is_empty(), "{name}: no open side");
                for &letter in exits {
                    assert!(count(letter) >= 1, "{name}: exit side {letter:?}");
                }
            }
            // Into the Tunnel Network: through no side, from an underground expansion.
            ExitRule::Network => assert!(structure.underground, "{name}: produces into the network"),
            // Everyone out at once: the Garrison's door, which produces nothing.
            ExitRule::AtOnce(_) => panic!("{name}: a producer releases its units one at a time"),
            // Off a runway, from one end to the other: two sides its SymmetryType letters once each, opposite
            // each other (`production::Runway`), at a building that trains its aircraft of the units it holds
            // (`holds_are_consistent`).
            ExitRule::Runway { from, toward, .. } => {
                assert_eq!(
                    (count(from), count(toward)),
                    (1, 1),
                    "{name}: a runway {from:?} to {toward:?}"
                );
                let side = |letter| letters.iter().position(|&l| l == letter);
                assert_eq!(
                    side(from).map(|i| (i + 2) % 4),
                    side(toward),
                    "{name}: a runway from end to end"
                );
                assert!(def.doors().is_some(), "{name}: a runway's aircraft of no one inside");
            }
            // Over its pads: an Airfield's (`StructureDef::airfield`), whose every unit is an aircraft that
            // rearms at it (`UnitDef::ammo`); or over its centre, a Supply Tower's
            // (`StructureDef::supply_tower`), whose every unit is an air unit that lands on it
            // (`UnitDef::supply_chopper`).
            ExitRule::Pad => {
                let tower = structure.supply_tower.is_some();
                assert!(
                    structure.airfield.is_some() != tower,
                    "{name}: pads, and no Airfield or Supply Tower"
                );
                for recipe in production.recipes {
                    let unit = recipe.kind.def().unit.as_ref();
                    let lands = |unit: &UnitDef| match tower {
                        true => unit.supply_chopper.is_some(),
                        false => unit.ammo.is_some(),
                    };
                    assert!(
                        unit.is_some_and(|unit| lands(unit) && unit.base_def().domain == Domain::Air),
                        "{name}: {:?} is no aircraft that lands on it",
                        recipe.kind
                    );
                }
            }
        }
        // A default rally point lies out of the middle of the exit side (`production::default_rally`,
        // `core/entities.md > Entrance and exit > Exit Doorway`): a type with one has one exit side, and makes the
        // units it is for, wheeled or tracked vehicles.
        if let Some(out) = production.default_rally {
            assert!(
                matches!(production.exits, ExitRule::Side(_)) && out > 0,
                "{name}: a default rally point {out} GU out of {:?}",
                production.exits
            );
            let vehicle = |kind: ObjectKind| {
                let base = kind.def().unit.as_ref().map(|unit| unit.base);
                matches!(base, Some(UnitBase::WheeledVehicle | UnitBase::TrackedVehicle))
            };
            assert!(
                production.recipes.iter().any(|recipe| vehicle(recipe.kind)),
                "{name}: a default rally point for vehicles"
            );
        }
        if let Some(recruitment) = production.recruitment {
            let (w, h) = def.tile_size().expect("a structure has tiles");
            assert_eq!(production.recipes.len(), 1, "{name} recruits one kind");
            assert!(
                recruitment.area >= w.max(h) && recruitment.capacity > 0,
                "{name}: {recruitment:?}"
            );
        }
        for (i, recipe) in production.recipes.iter().enumerate() {
            let unit = recipe.kind.def();
            assert!(
                unit.unit.is_some() && unit.faction == def.faction,
                "{name} produces {:?}",
                recipe.kind
            );
            assert!((1..=longest).contains(&recipe.frames), "{name}: {recipe:?}");
            assert!(
                production.recipes[..i].iter().all(|r| r.kind != recipe.kind),
                "{name} lists {:?} twice",
                recipe.kind
            );
            requires_are_consistent(def, recipe.kind, recipe.requires);
        }
    }
    holds::holds_are_consistent(def, structure);
    research::research_is_consistent(def, structure);
}

/// `defs_are_consistent` for the attack of a unit type or of a structure type named `name` (`StructureDef::attack`,
/// The Laser Turret's). `systems/combat.md > AttackType`: HeadDisjointed and DoublyDisjointed attacks require a
/// ProjectileSpeed (`systems/combat.md > HeadDisjointed`, `systems/combat.md > DoublyDisjointed`); the Grenadier's
/// grenade is the first; a fixed fall may stand in for it. An area attack's circle has a radius.
fn attack_is_consistent(name: &str, attack: &AttackAttrs) {
    let flies = matches!(
        attack.attack_type,
        AttackType::HeadDisjointed | AttackType::DoublyDisjointed
    );
    let (speed, fall) = (attack.projectile_speed, attack.fall_ticks);
    // A fixed fall stands in for the speed, on a DoublyDisjointed attack only (`AttackAttrs::fall_ticks`).
    let falls = fall.is_some_and(|fall| fall > 0);
    assert!(falls || fall.is_none(), "{name}: a fall of {fall:?}");
    assert!(
        !falls || attack.attack_type == AttackType::DoublyDisjointed,
        "{name}: a fall on a {:?}",
        attack.attack_type
    );
    assert_eq!(
        speed.is_some_and(|speed| speed.is_finite() && speed > 0.0) != falls,
        flies,
        "{name}: ProjectileSpeed {speed:?}, fall {fall:?}"
    );
    assert!(!(falls && speed.is_some()), "{name}: both a ProjectileSpeed and a fall");
    if let TargetType::AoE { radius, .. } = attack.target_type {
        assert!(radius.is_finite() && radius > 0.0, "{name}: AoE radius {radius}");
    }
}

/// `defs_are_consistent` for a TechPrerequisite, a structure type's, or the "Requires" of a recipe of `def`'s, gating
/// `gated` (`core/tech_and_research.md > Tech Prerequisites`): structure types of `def`'s own faction (one rule for
/// every faction), each listed once, none the type it gates.
fn requires_are_consistent(def: &ObjectDef, gated: ObjectKind, requires: &[ObjectKind]) {
    let name = def.name;
    for (i, &required) in requires.iter().enumerate() {
        let its = required.def();
        assert!(
            its.structure.is_some() && its.faction == def.faction && required != gated,
            "{name}: {gated:?} requires {required:?}"
        );
        assert!(
            !requires[..i].contains(&required),
            "{name}: {gated:?} requires {required:?} twice"
        );
    }
}

/// `defs_are_consistent` for a structure's tier table: only the Tunnel has one, a surface structure
/// (`factions/syndicate/tunnels.md > Tunnel > Tiers`). Its tiers are 1 to 3, each with more MaxHP, a wider Tunnel Area
/// and at least the transit of the tier below, infantry from Tier 1; its type's MaxHP is that of Tier 1, the tier a
/// Tunnel starts at.
fn tunnel_is_consistent(def: &ObjectDef, structure: &StructureDef) {
    let name = def.name;
    assert_eq!(
        structure.tunnel.is_some(),
        def.kind == ObjectKind::Tunnel,
        "{name}: tier table"
    );
    let Some(tunnel) = structure.tunnel else {
        return;
    };
    assert!(!structure.underground, "{name}: on the surface");
    assert_eq!(tunnel.tiers.len(), 3, "{name}: Tiers 1 to 3");
    assert_eq!((tunnel.tier(0), tunnel.tier(4)), (None, None), "{name}: Tiers 1 to 3");
    let base = tunnel.tier(crate::tunnel::BASE_TIER).map(|tier| tier.max_hp);
    assert_eq!(def.max_hp, base, "{name}: the MaxHP of Tier 1");
    let regen = tunnel.regen_per_second;
    assert!(regen.is_finite() && regen >= 0.0, "{name}: regeneration {regen}");
    for tier in tunnel.tiers {
        assert!(
            tier.max_hp.is_finite() && tier.max_hp > 0.0 && tier.transit.contains(&Transit::Infantry),
            "{name}: {tier:?}"
        );
    }
    for pair in tunnel.tiers.windows(2) {
        let (lower, higher) = (pair[0], pair[1]);
        assert!(
            lower.max_hp < higher.max_hp
                && lower.area_radius < higher.area_radius
                && lower.transit.iter().all(|t| higher.transit.contains(t)),
            "{name}: {pair:?}"
        );
    }
}

/// The unit types that can't move, immobile by their defs: a MaxSpeed of 0, and a ReverseMaxSpeed of 0 for a model
/// that has one, so that `Mover::can_move` answers false. The deployed Artillery Rig
/// (`factions/gdo/units/artillery_rig.md > Modes`) and the deployed Laser Battery
/// (`factions/syndicate/units/laser_battery.md > Deploy (ability)`), in the registry's order. A named list until the
/// pairs' deploying exists: it may be replaced by a rule read from `UnitDef::vehicle_deploy` (the kind a deploy leads
/// into).
const IMMOBILE: &[ObjectKind] = &[ObjectKind::ArtilleryRigDeployed, ObjectKind::LaserBatteryDeployed];

/// `defs_are_consistent` for a unit type: its movement attributes are its base's model, and it has a collision box. It
/// moves, at a top speed above 0, unless it is one of the [`IMMOBILE`] types, whose top speeds are 0.
fn unit_is_consistent(def: &ObjectDef, unit: &UnitDef) {
    let name = def.name;
    let base = unit.base_def();
    assert_eq!(unit.movement.model(), base.movement_model, "{name}: movement model");
    let speed = unit.movement.max_speed();
    if IMMOBILE.contains(&def.kind) {
        let reverse = match unit.movement {
            MovementAttrs::FixedTurnRadius { reverse_max_speed, .. }
            | MovementAttrs::SpeedTurnRadius { reverse_max_speed, .. } => reverse_max_speed,
            _ => 0.0,
        };
        assert_eq!((speed, reverse), (0.0, 0.0), "{name}: immobile, its max speeds 0");
    } else {
        assert!(speed.is_finite() && speed > 0.0, "{name}: max speed {speed}");
    }
    // `systems/units.md > SpeedTurnRadiusMovement`: the treads turn by the Silhouette's own length, between its sides,
    // and short of the Limit.
    if let MovementAttrs::SpeedTurnRadius {
        track_width,
        length,
        spin_factor,
        ..
    } = unit.movement
    {
        let size = def.silhouette().expect("a vehicle's Silhouette");
        assert_eq!(length, size.x, "{name}: its treads' length is its Silhouette's");
        assert!(
            track_width > 0.0 && track_width < size.y,
            "{name}: TrackWidth {track_width}"
        );
        assert!(spin_factor > 0.0, "{name}: SpinFactor {spin_factor}");
        let spin = unit.movement.spin_rate().unwrap_or(0.0);
        assert!(
            spin > 0.0 || speed == 0.0,
            "{name}: too long for its TrackWidth to pivot"
        );
    }
    // `systems/units.md > TurretAttributes`.
    assert!(
        unit.turret.is_none() || base.can_have_turret,
        "{name}: a turret on a base that can't carry one"
    );
    assert_eq!(unit.has_turret(), unit.turret.is_some(), "{name}");
    assert_eq!(
        unit.rugged_terrain_defense_bonus.is_some(),
        unit.base == UnitBase::LightInfantry,
        "{name}: RuggedTerrainDefenseBonus belongs to LightInfantry"
    );
    // `systems/units.md > Infantry by faction`: an infantry unit's Silhouette is its type's circle.
    let circle = match unit.base {
        UnitBase::LightInfantry => Some(LIGHT_INFANTRY_SILHOUETTE),
        UnitBase::HeavyInfantry => Some(HEAVY_INFANTRY_SILHOUETTE),
        _ => None,
    };
    if let Some(circle) = circle {
        assert_eq!(def.footprint, circle, "{name}: its type's circle");
    }
    // Each faction's army cost belongs to its own units: the GDO's UnitControlCost (`factions/gdo/overview.md > Unit
    // Control`), the Syndicate's TunnelSpaceCost (`factions/syndicate/tunnels.md`), the Colonists' BeaconCapacityCost
    // (`factions/colonists/overview.md > Beacon Capacity`). The Cults' Unit Control cost, the Recruits a unit takes, is
    // kept in the GDO's field (`factions/cults/overview.md > CultsResources > Unit Control`).
    let of = |faction| def.faction == Some(faction);
    assert_eq!(
        unit.unit_control_cost.is_some(),
        of(Faction::Gdo) || of(Faction::Cults),
        "{name}: UnitControlCost"
    );
    assert_eq!(
        unit.tunnel_space_cost.is_some(),
        of(Faction::Syndicate),
        "{name}: TunnelSpaceCost"
    );
    assert_eq!(
        unit.beacon_capacity_cost.is_some(),
        of(Faction::Colonists),
        "{name}: BeaconCapacityCost"
    );
    // `systems/combat.md > FullyConnected > Melee`: the one placeholder Range of every melee attack, and nothing nearer
    // to keep out.
    if let Some(attack) = &unit.attack
        && attack.attack_type == AttackType::FullyConnected(FullyConnectedSubtype::Melee)
    {
        assert_eq!(
            (attack.range, attack.min_range),
            (MELEE_CONTACT_GU, 0.0),
            "{name}: melee range"
        );
    }
    if let Some(attack) = &unit.attack {
        attack_is_consistent(name, attack);
    }
    assert!(def.faction.is_some(), "{name}: units belong to a faction");
    assert!(def.half_extents().is_some(), "{name}: units have a collision box");
    // A unit with two forms is one of them, and its other form's def has the same toggle
    // (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`); a switch takes time.
    if let Some(toggle) = unit.mode_toggle {
        let other =
            crate::toggle::other(toggle.forms, def.kind).unwrap_or_else(|| panic!("{name}: not one of its forms"));
        let back = other.def().unit.as_ref().and_then(|u| u.mode_toggle);
        assert_eq!(back, Some(toggle), "{name}: its other form's toggle");
        assert!(toggle.ticks >= 1, "{name}: {toggle:?}");
    }
    // A unit deploys into a building of its own faction, which takes time (`factions/colonists/economy.md > Beacon
    // Deployment`).
    if let Some(deploy) = unit.deploy {
        let into = deploy.kind.def();
        assert!(
            into.structure.is_some() && into.faction == def.faction && deploy.frames >= 1,
            "{name} deploys into {deploy:?}"
        );
    }
    // A stock holds objects of its own faction, tethered units (`crate::stock`, `crate::tether`: the Drone
    // Operator's drones) or mines (`ObjectDef::mine`: the Twister's), starting with at most its max; a purchase takes time, short enough for its progress in fixed
    // point (`crate::progress`), and costs crystals. A tethered unit has a leash and a battery, and an attack, its end.
    if let Some(stock) = unit.stock {
        let item = stock.item.def();
        let tethered = item.unit.as_ref().is_some_and(|unit| unit.tether.is_some());
        assert!(
            (tethered || item.mine.is_some())
                && item.faction == def.faction
                && stock.start <= stock.max
                && stock.max >= 1,
            "{name}: its stock {stock:?}"
        );
        assert!(
            (1..=u32::MAX / crate::economy::RATIO_ONE).contains(&stock.frames) && stock.price >= 1,
            "{name}: its stock's purchase {stock:?}"
        );
    }
    if let Some(tether) = unit.tether {
        assert!(
            tether.leash.is_finite() && tether.leash > 0.0 && tether.battery >= 1 && unit.attack.is_some(),
            "{name}: its tether {tether:?}"
        );
    }
    // A vehicle deploy (`crate::vehicle_deploy`) leads into a type of its faction. In place, it is a unit type whose
    // own leads back, a pair of types; at a site (`VehicleDeploy::targeted`), a structure with a footprint, one way.
    // It takes time, short enough for its progress in fixed point (`crate::progress`).
    if let Some(deploy) = unit.vehicle_deploy {
        let into = deploy.into.def();
        let back = into.unit.as_ref().and_then(|unit| unit.vehicle_deploy);
        let leads = if deploy.targeted {
            into.structure.is_some() && into.tile_size().is_some()
        } else {
            back.is_some_and(|back| back.into == def.kind)
        };
        assert!(leads && into.faction == def.faction, "{name} deploys into {deploy:?}");
        assert!(
            (1..=u32::MAX / crate::economy::RATIO_ONE).contains(&deploy.frames),
            "{name}: its deploy's frames {deploy:?}"
        );
    }
    // An attack with surges (`crate::surge`) is a FullyConnected single-target attack whose object has an
    // energy
    // pool, and a draw the pool can hold: `0 < draw <= max` (`factions/syndicate/units/laser_battery.md > Battery`).
    if let Some(surge) = unit.attack.and_then(|attack| attack.surge) {
        let attack = unit.attack.unwrap();
        assert!(
            matches!(attack.attack_type, AttackType::FullyConnected(_))
                && attack.target_type == TargetType::SingleTarget,
            "{name}: a surge's attack is a FullyConnected single-target one"
        );
        let pool = def
            .energy
            .unwrap_or_else(|| panic!("{name}: surges need an energy pool"));
        assert!(
            surge.draw > 0.0 && surge.draw <= pool.max && surge.constant > 0.0,
            "{name}: its surge {surge:?} against its pool {pool:?}"
        );
    }
}

/// A producer's Produces list, a Beacon's Warp In list and a stage upgrade pay a recipe's every resource
/// (`Recipe::price`); a constructor's Constructs list and a deploy pay its Space Crystals alone: one of theirs priced
/// in Flux, Alloys or Essence would go ahead without them, so none is.
#[test]
fn only_paid_recipes_price_refined_resources() {
    for &kind in ObjectKind::ALL {
        let def = kind.def();
        let structure = def.structure.as_ref();
        let unpaid = (structure.into_iter())
            .flat_map(|s| s.constructs.iter())
            .chain(def.unit.as_ref().and_then(|unit| unit.deploy.as_ref()));
        for recipe in unpaid {
            let refined = (recipe.flux, recipe.alloys, recipe.essence);
            assert_eq!(refined, (0, 0, 0), "{}: {recipe:?}", def.name);
        }
    }
}

/// Only a plate and a patch share tiles, in either order.
#[test]
fn only_a_plate_and_a_patch_may_overlap() {
    for &a in ObjectKind::ALL {
        for &b in ObjectKind::ALL {
            let pair = [a, b];
            let plate_on_patch =
                pair.contains(&ObjectKind::ExtractionPlate) && pair.contains(&ObjectKind::CrystalPatch);
            assert_eq!(a.may_overlap(b), plate_on_patch, "{a:?} and {b:?}");
        }
    }
}

/// `systems/units.md > Air Collision > SeparationRadius`: every air unit has one, and no other unit has one. It is
/// larger than the Silhouette's longer side (a turned square's own side, not the box around it).
#[test]
fn air_units_keep_apart_by_a_circle_round_their_silhouette() {
    for &kind in ObjectKind::ALL {
        let def = kind.def();
        let Some(unit) = &def.unit else {
            continue;
        };
        let air = unit.base_def().domain == Domain::Air;
        let side = def.longer_side().expect("a unit has a Silhouette");
        match unit.separation_radius {
            Some(radius) => assert!(
                air && radius.is_finite() && radius > side,
                "{kind:?}: a SeparationRadius of {radius} su"
            ),
            None => assert!(!air, "{kind:?}: an air unit without a SeparationRadius"),
        }
    }
}

/// A recording written before the Cults' two buildings were renamed names them `ChopShop` and `MachineShop`: those
/// names still load as the renamed kinds, and the kinds write their new names.
#[test]
fn the_old_names_of_the_renamed_cults_buildings_still_load() {
    let old: Vec<ObjectKind> = ::serde_json::from_str(r#"["ChopShop", "MachineShop"]"#).expect("old names load");
    assert_eq!(old, [ObjectKind::Junkyard, ObjectKind::GreasePit]);
    let new = ::serde_json::to_string(&old).expect("kinds serialize");
    assert_eq!(new, r#"["Junkyard","GreasePit"]"#);
}

/// A rounded rectangle's outline (`systems/units.md > Unit > Silhouette`): 28 vertices, its extents the length and the
/// width, each corner's vertices on a circle of the radius about the corner's centre.
#[test]
fn a_rounded_rectangle_s_outline_is_the_rounded_rectangle() {
    let Footprint::RoundedRect { outline, .. } = Footprint::rounded_rect(112.0, 80.0, 16.0) else {
        panic!("a rounded rectangle");
    };
    assert_eq!(outline.len(), ROUNDED_RECT_VERTICES);
    let (max, min) = (
        outline.iter().fold(Vec2::MIN, |m, v| m.max(*v)),
        outline.iter().fold(Vec2::MAX, |m, v| m.min(*v)),
    );
    assert!((max - Vec2::new(56.0, 40.0)).abs().max_element() < 1e-4, "{max}");
    assert!((min + Vec2::new(56.0, 40.0)).abs().max_element() < 1e-4, "{min}");
    for (k, v) in outline.iter().enumerate() {
        let centre =
            Vec2::new(40.0, 24.0) * Vec2::new(if v.x >= 0.0 { 1.0 } else { -1.0 }, if v.y >= 0.0 { 1.0 } else { -1.0 });
        assert!(
            ((*v - centre).length() - 16.0).abs() < 1e-3,
            "vertex {k} {v} is off its arc"
        );
    }
    // Counter-clockwise: a positive signed area, smaller than the box's and larger than the inscribed oval's.
    let area: f32 = (0..outline.len())
        .map(|k| outline[k].perp_dot(outline[(k + 1) % outline.len()]) / 2.0)
        .sum();
    assert!(
        area > 0.0 && area < 112.0 * 80.0 && area > 112.0 * 80.0 * 0.95,
        "{area}"
    );
}

/// A rounded trapezoid's outline (`systems/units.md > Unit > Silhouette`): inside the sharp trapezoid, touching each of
/// its edges along a straight part, its front's and its rear's half its length ahead of its middle and behind it, each
/// arc's vertices the radius from the point the radius in from both edges of its corner, convex and counter-clockwise;
/// and the Warden's collision outline that of its def.
#[test]
fn a_rounded_trapezoid_s_outline_is_the_trapezoid_with_rounded_corners() {
    let Footprint::RoundedTrapezoid { outline, .. } = Footprint::rounded_trapezoid(112.0, 68.0, 84.0, 16.0) else {
        panic!("a rounded trapezoid");
    };
    let Footprint::Trapezoid { outline: sharp, .. } = Footprint::trapezoid(112.0, 68.0, 84.0) else {
        panic!("a trapezoid");
    };
    assert_eq!(outline.len(), ROUNDED_TRAPEZOID_VERTICES);
    // The inward normal of the sharp trapezoid's edge `e`, from its corner `e` to the next, counter-clockwise.
    let normal = |e: usize| (sharp[(e + 1) % 4] - sharp[e]).normalize().perp();
    for (e, corner) in sharp.iter().enumerate() {
        let depths: Vec<f32> = outline.iter().map(|v| normal(e).dot(*v - *corner)).collect();
        assert!(
            depths.iter().all(|d| *d > -1e-3),
            "a vertex outside edge {e}: {depths:?}"
        );
        // On the edge: the two ends of its straight part.
        let on = depths.iter().filter(|d| d.abs() < 1e-3).count();
        assert_eq!(on, 2, "edge {e}: {depths:?}");
    }
    for (x, end) in [(56.0, "front"), (-56.0, "rear")] {
        let on: Vec<&Vec2> = outline.iter().filter(|v| (v.x - x).abs() < 1e-4).collect();
        assert!(
            on.len() == 2 && on[0].y * on[1].y < 0.0,
            "its {end}'s straight part: {on:?}"
        );
    }
    // The centre of corner `c`'s arc, 16 su in from both of its edges, `c - 1` and `c`.
    let centre = |c: usize| {
        let (n1, n2) = (normal((c + 3) % 4), normal(c));
        sharp[c] + Vec2::new(n2.y - n1.y, n1.x - n2.x) * 16.0 / n1.perp_dot(n2)
    };
    for (k, v) in outline.iter().enumerate() {
        let c = match (v.x > 0.0, v.y > 0.0) {
            (false, false) => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        };
        assert!(
            ((*v - centre(c)).length() - 16.0).abs() < 1e-3,
            "vertex {k} {v} is off its arc"
        );
    }
    // Convex and counter-clockwise: a turn to the left at every vertex, one whole turn in all.
    let n = outline.len();
    let turns: Vec<f32> = (0..n)
        .map(|k| {
            let (a, b) = (outline[k] - outline[(k + n - 1) % n], outline[(k + 1) % n] - outline[k]);
            crate::math::atan2(a.perp_dot(b), a.dot(b))
        })
        .collect();
    assert!(turns.iter().all(|t| *t > 0.0), "{turns:?}");
    assert!(
        (turns.iter().sum::<f32>() - core::f32::consts::TAU).abs() < 1e-4,
        "{turns:?}"
    );
    let warden = ObjectKind::Warden.def();
    assert_eq!(warden.outline(), Some(&outline[..]));
    assert_eq!(warden.silhouette(), Some(Vec2::new(112.0, 84.0)));
    assert!(warden.silhouette_turns());
}

/// A turned square's corners are half its diagonal from its centre, rounded up to a 256th of a space unit
/// ([`Footprint::diamond_half`]): its box then adds to a tile's edge and back without rounding.
#[test]
fn a_diamond_s_half_is_its_half_diagonal_rounded_up_to_a_256th() {
    for side in [36.0_f32, 48.0] {
        let half = Footprint::diamond_half(side);
        let exact = side * core::f32::consts::FRAC_1_SQRT_2;
        assert!(half >= exact && half - exact < 1.0 / 256.0, "{side}: {half}");
        assert_eq!((half * 256.0).fract(), 0.0, "{side}: {half}");
        for edge in [64.0_f32, 640.0, 1024.0, 4032.0] {
            assert_eq!((edge + half) - half, edge, "{side} at {edge}");
            assert_eq!((edge - half) + half, edge, "{side} at {edge}");
        }
    }
    assert_eq!(Footprint::diamond_half(36.0), 6517.0 / 256.0);
    let Footprint::Diamond { outline, .. } = Footprint::diamond(36.0) else {
        unreachable!()
    };
    assert_eq!(outline[0], Vec2::new(Footprint::diamond_half(36.0), 0.0));
}
