//! The sim's tests of the game (its start and end, scenarios, determinism, invariants) and the meta tests: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "arena/main.rs"]
mod arena;
mod colonists_start;
mod cults_start;
mod debug_commands;
#[path = "design_citations/main.rs"]
mod design_citations;
mod determinism;
#[path = "game_end/main.rs"]
mod game_end;
#[path = "game_start/main.rs"]
mod game_start;
mod invariants_overlap;
mod invariants_state;
#[path = "losing_tunnels/main.rs"]
mod losing_tunnels;
#[path = "pairings/main.rs"]
mod pairings;
mod playtest_map;
mod robustness;
mod scenario_files;
mod scenario_problems;
mod scenarios;
mod skirmish_soak;
mod symmetry;
mod syndicate_soak;
mod syndicate_start;
mod test_programs;
