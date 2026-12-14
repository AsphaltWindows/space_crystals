//! The GDO's own panels: the Deployment Center's, with its build menus, the Extraction Facility's, and the Field
//! Engineer's, with its Construct menu; the Bunker's, with its Eject All ([`bunker`]), and the First Aid Tent's
//! ([`first_aid_tent`]); the Drone Operator's, with its R and F
//! ([`drone_operator`]), and its drone's ([`operator_drone`]); the Radar Station's, which scans, and the
//! Defense System's, which builds Missile Turrets as the Extraction Facility its plate; the Airfield's, which
//! trains the Hornet ([`airfield`]); the Arsenal's and the Career Campus's, which research ([`arsenal`],
//! [`career_campus`]); the Artillery Rig's two, with
//! their R, Deploy and Undeploy ([`artillery_rig`]). The Peacekeeper's is the BasicCombatUnit template, and the
//! Barracks' the Production template (`super`), its Field Engineer in E and its Drone Operator in R ([`barracks`]);
//! the Factory's too, its Prospector in E and its Artillery Rig in R ([`factory`]); the Supply Tower's too, its
//! Supply Chopper in Q and its S, Schedule Deliveries ([`supply_tower`]), and the Supply Chopper's own, with its supply
//! run ([`supply_chopper`]).

pub mod advanced_mechanics;
pub mod airfield;
pub mod arsenal;
pub mod artillery_rig;
pub mod barracks;
pub mod bunker;
pub mod career_campus;
pub mod defense_system;
pub mod deployment_center;
pub mod drone_operator;
pub mod extraction_facility;
pub mod factory;
pub mod field_engineer;
pub mod first_aid_tent;
pub mod propulsion_labs;
pub mod radar_station;
pub mod supply_tower;
