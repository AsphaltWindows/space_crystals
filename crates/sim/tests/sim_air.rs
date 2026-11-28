//! The sim's tests of aircraft, and the units that carry or hold others: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "air/main.rs"]
mod air;
#[path = "air_doors/main.rs"]
mod air_doors;
#[path = "airfield/main.rs"]
mod airfield;
#[path = "airstrip/main.rs"]
mod airstrip;
#[path = "chopper_transport/main.rs"]
mod chopper_transport;
#[path = "garrison/main.rs"]
mod garrison;
#[path = "holding/main.rs"]
mod holding;
#[path = "landing/main.rs"]
mod landing;
#[path = "pilgrim_docked/main.rs"]
mod pilgrim_docked;
#[path = "pilgrim_drop/main.rs"]
mod pilgrim_drop;
#[path = "pilgrim_entity/main.rs"]
mod pilgrim_entity;
#[path = "transport/main.rs"]
mod transport;
