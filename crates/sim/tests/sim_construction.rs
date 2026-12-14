//! The sim's tests of construction, placement and production: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "construction/main.rs"]
mod construction;
#[path = "cults_construction/main.rs"]
mod cults_construction;
#[path = "cults_research/main.rs"]
mod cults_research;
mod placement;
#[path = "prerequisites/main.rs"]
mod prerequisites;
#[path = "production/main.rs"]
mod production;
#[path = "repair/main.rs"]
mod repair;
#[path = "research/main.rs"]
mod research;
mod structures;
#[path = "vehicle_assembly/main.rs"]
mod vehicle_assembly;
