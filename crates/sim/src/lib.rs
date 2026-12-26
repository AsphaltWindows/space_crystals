//! # sc_sim — Space Crystals game simulation
//!
//! Deterministic, engine-free game logic (no Bevy). The client (`crates/game`) reads
//! this state to draw it and feeds player commands in through [`TickInputs`].
//! Read `ARCHITECTURE.md` at the repository root before changing anything here.
//!
//! Hard rules for this crate:
//! - Same scenario + same inputs ⇒ bit-identical state. No wall-clock time, no
//!   thread-dependent behavior, no `HashMap`/`HashSet` iteration, no platform
//!   transcendental float functions (`f32::sin` etc. — use [`math`]).
//! - Fixed [`units::TICKS_PER_SECOND`] ticks per second; all durations are counted in ticks.
//! - Every gameplay number cites its design section (`path/file.md > Section`).

pub mod ability_cooldown;
pub mod acts;
pub mod aircraft;
pub mod anchor;
pub mod augmentation;
pub mod blight;
pub mod buffs;
pub mod carry;
pub mod cast_source;
pub mod combat;
pub mod command;
pub mod construction;
pub mod conversion;
pub mod cooldown;
pub mod defs;
pub mod deploy;
pub mod disable;
pub mod disabled;
pub mod economy;
pub mod elevation;
pub mod energy;
pub mod events;
pub mod field;
pub mod grenades;
pub(crate) mod hash;
pub mod holding;
pub mod hp_restoration;
pub mod ids;
pub mod jitter;
pub mod kept_reloads;
pub mod landing;
pub mod map;
pub mod math;
pub mod mirage;
mod movement;
pub mod mover;
pub mod nav;
pub mod network;
pub mod object;
pub mod orders;
pub mod overcharge;
pub mod paradrop;
pub mod patches;
mod paths;
pub mod placement;
pub mod player;
pub mod pool;
pub mod popup;
pub mod production;
pub mod progress;
pub mod recruitment;
pub mod refract;
pub mod regeneration_aura;
pub mod relay;
pub mod replay;
pub mod riot_shield;
pub mod rng;
pub mod ruleset;
pub mod scenario;
pub mod scenarios;
pub mod service_aboard;
pub mod shape;
pub mod shields;
pub mod shroud;
pub mod sides;
pub mod sim;
pub mod spot_work;
pub mod stage_upgrade;
pub mod stasis;
pub mod stock;
pub mod suicide_charge;
pub mod supply_run;
pub mod suppress;
pub mod surge;
pub mod symmetry;
pub mod targets;
pub mod tech;
pub mod tech_effects;
pub mod testing;
pub mod tether;
pub mod thrust;
pub mod toggle;
pub mod transform;
pub mod transport;
pub mod tuning;
pub mod tunnel;
pub mod underground;
pub mod units;
pub mod vehicle_deploy;
pub mod vision;

pub use augmentation::{AugmentOrder, Augmentation, Increments, Level, Levels, LineLevels, RecruitKind, Research};
pub use combat::{AttackPhase, AttackState};
pub use command::{
    Ability, Command, DebugCommand, HoldCommand, PlayerCommand, TickInputs, TunnelCommand, UpgradeCommand,
};
pub use construction::{ConstructionCommand, Constructor};
pub use defs::{
    AbilityArea, AreaAbility, Armor, Category, ExitRule, FactionRules, Footprint, MiningDef, ObjectDef, ObjectKind,
    ProductionDef, Recipe, RecruitmentDef, ResearchDef, ResearchLine, StructureDef, SymmetryType, Tech, TechDef,
    TierDef, Transit, TunnelDef, UpgradeDef,
};
pub use economy::{ArmyCap, ArmyResource, Extractor, Outcome, PowerSummary};
pub use events::SimEvent;
pub use glam::Vec2;
pub use ids::{ObjectId, PlayerId, SlotId};
pub use map::{MAX_ELEVATION, MAX_TRAVERSIBLE_SLOPE, Map, Tile, TileLook, TilePreset, TilePresetId};
pub use movement::{Deviations, MANOEUVRE_NODE_BUDGET, MOVEMENT_MODELS, MoveCounters, TightSpots, TurnWaypoints};
pub use mover::{MoveGoal, MoveStatus, Mover};
pub use object::{Object, Placement, ResourceState, Rotation};
pub use orders::build::PendingBuild;
pub use orders::{OrderKind, Orders, Target};
pub use placement::{BuildArea, PlacementCheck, PlacementProblem, TileProblem, WholeProblem};
pub use player::{Banks, Faction, Player};
pub use production::{
    Door, Doorway, EnergyDoorway, ExitDoor, Production, ProductionCommand, ProductionStatus, QueueEntry, Rally, Refusal,
};
pub use progress::Progress;
pub use recruitment::{Capacity, Claims, HallState};
pub use replay::{
    Checkpoint, Desync, GameResult, RATE_OF_A_REPLAY_WITHOUT_ONE, Replay, ReplayError, ReplayInfo, ReplayPlayer,
    WrongRate,
};
pub use riot_shield::{RiotShield, ShieldMode};
pub use rng::Rng;
pub use ruleset::{Ruleset, rules};
pub use scenario::{
    ArenaObject, ArenaOccupant, ArenaProblem, ArenaSide, ArenaStart, BuildingOrientation, FactionChoice, GameSetup,
    LayoutObject, MapDef, MapSettings, MapType, PlayerSetup, Scenario, ScenarioProblem, SettingsProblem, SetupProblem,
    Slot, Spawn, SpawnAt, SpawnProblem, SpawnSettings, StartingConditions, StartingLayouts,
};
pub use shape::Shape;
pub use sides::{SideLetter, sides};
pub use sim::{Phase, Reject, Sim, SimConfig};
pub use symmetry::{EditableRegion, MapTransform, Orientation, Symmetry};
pub use targets::TargetView;
pub use toggle::ModeToggle;
pub use transform::Transform;
pub use units::{CornerPos, SU_PER_GU, TICKS_PER_SECOND, Tick, TilePos, gu, per_sec, per_sec2, seconds, secs};
pub use vision::{VisibilityState, Vision};
