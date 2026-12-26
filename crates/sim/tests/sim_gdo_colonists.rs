//! The sim's tests of the GDO's and the Colonists' units and structures: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

mod aiming;
#[path = "arsenal_research/main.rs"]
mod arsenal_research;
#[path = "artillery_rig/main.rs"]
mod artillery_rig;
#[path = "bunker/main.rs"]
mod bunker;
#[path = "campus_research/main.rs"]
mod campus_research;
mod carrier;
mod colonist_costs;
mod colonists;
#[path = "colonists_research/main.rs"]
mod colonists_research;
#[path = "conversion/main.rs"]
mod conversion;
#[path = "defense_system/main.rs"]
mod defense_system;
mod demolisher;
#[path = "deploy/main.rs"]
mod deploy;
#[path = "deploy_gate/main.rs"]
mod deploy_gate;
#[path = "dragonfly/main.rs"]
mod dragonfly;
#[path = "drone_operator/main.rs"]
mod drone_operator;
#[path = "factory/main.rs"]
mod factory;
#[path = "field_engineer/main.rs"]
mod field_engineer;
mod gdo_kinds;
mod heavy_portal;
#[path = "labs_research/main.rs"]
mod labs_research;
mod lancer;
mod look_ahead;
#[path = "mechanics_research/main.rs"]
mod mechanics_research;
#[path = "mines/main.rs"]
mod mines;
mod observer;
#[path = "outpost/main.rs"]
mod outpost;
mod plasma_turret;
mod psion;
#[path = "riot_shield/main.rs"]
mod riot_shield;
#[path = "rocketman/main.rs"]
mod rocketman;
mod shield_battery;
mod skysling;
mod slinger;
mod talon;
mod talon_leash;
mod tech_buildings;
mod transporter;
#[path = "vehicle_deploy/main.rs"]
mod vehicle_deploy;
mod warden;
#[path = "warp_in/main.rs"]
mod warp_in;
