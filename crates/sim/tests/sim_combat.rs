//! The sim's tests of the behaviours, combat and vision: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim
//! scenarios and tests`.

mod approach;
mod assault_bike_min_range;
#[path = "attack_behind_friends/main.rs"]
mod attack_behind_friends;
mod attack_move_leash;
mod attack_move_own_movement;
mod attack_move_reach;
mod attack_reveal;
mod behaviours_attack;
mod behaviours_gate;
mod behaviours_idle;
mod behaviours_patrol;
mod behaviours_soak;
mod behaviours_travel;
mod building_armor;
mod combat_damage;
mod combat_duel;
mod combat_phases;
mod combat_range;
mod command_gate;
mod default_order;
mod detectors;
mod fog_delay;
mod infantry_damage;
mod infantry_toughness;
mod known_from_the_start;
mod light_vehicle_numbers;
mod line_of_fire;
#[path = "radar/main.rs"]
mod radar;
mod remembered_targets;
mod seen_by_edge;
mod shields;
#[path = "shroud/main.rs"]
mod shroud;
mod starting_exploration;
mod structures_vision;
mod target_lost;
mod target_priority;
mod unit_orders;
mod vision;
mod vision_memory;
