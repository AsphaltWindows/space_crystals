//! The sim's tests of the economy and gathering: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "agent_gathering/main.rs"]
mod agent_gathering;
#[path = "agent_supplies/main.rs"]
mod agent_supplies;
mod economy_mining;
#[path = "economy_oracle/main.rs"]
mod economy_oracle;
mod economy_resources;
#[path = "gathering/main.rs"]
mod gathering;
mod gathering_pass_through;
#[path = "gathering_rules/main.rs"]
mod gathering_rules;
mod gathering_soak;
#[path = "recruit_gathering/main.rs"]
mod recruit_gathering;
mod resources;
mod resources_block;
#[path = "supply_tower/main.rs"]
mod supply_tower;
