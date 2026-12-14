//! The sim's tests of the Syndicate's units, structures and Tunnels: `docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests`.

#[path = "builds/main.rs"]
mod builds;
#[path = "emp_grenade/main.rs"]
mod emp_grenade;
#[path = "expansions/main.rs"]
mod expansions;
mod grenadier;
#[path = "laser_battery/main.rs"]
mod laser_battery;
#[path = "null_chamber/main.rs"]
mod null_chamber;
#[path = "popup/main.rs"]
mod popup;
#[path = "prism/main.rs"]
mod prism;
#[path = "refract/main.rs"]
mod refract;
#[path = "relay/main.rs"]
mod relay;
#[path = "sludge/main.rs"]
mod sludge;
#[path = "smoke/main.rs"]
mod smoke;
#[path = "sonic_grenade/main.rs"]
mod sonic_grenade;
mod syndicate;
mod syndicate_kinds;
mod syndicate_line;
#[path = "syndicate_research/main.rs"]
mod syndicate_research;
#[path = "tunnel_network/main.rs"]
mod tunnel_network;
#[path = "upgrades/main.rs"]
mod upgrades;
