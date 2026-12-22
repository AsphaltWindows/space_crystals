//! The sim's tests of movement and navigation: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "crushing/main.rs"]
mod crushing;
mod follow_itself;
mod group_destinations;
mod infantry_speeds;
#[path = "movement_collision/main.rs"]
mod movement_collision;
mod movement_crowds;
mod movement_deviation;
#[path = "movement_drag/main.rs"]
mod movement_drag;
mod movement_separate;
mod movement_soak;
mod movement_stuck;
#[path = "movement_yield/main.rs"]
mod movement_yield;
mod nav;
mod nav_grid;
mod nav_serve;
#[path = "oriented/main.rs"]
mod oriented;
#[path = "path_knowledge/main.rs"]
mod path_knowledge;
mod queued_group_destinations;
mod start_jitter;
mod stride;
#[path = "tracked/main.rs"]
mod tracked;
mod unit_moves;
#[path = "vehicles/main.rs"]
mod vehicles;
