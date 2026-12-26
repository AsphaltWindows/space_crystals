//! Object instances (`core/entities.md > Object Instance`).
//!
//! An `Object` is a plain struct: common fields plus one `Option` per capability.
//! New capabilities (movement, weapon, production, …) are added as new optional
//! fields with their own module, not as separate stores.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::aircraft::AircraftState;
use crate::augmentation::Augmentation;
use crate::buffs::Buff;
use crate::combat::AttackState;
use crate::construction::Constructor;
use crate::construction::site::Construction;
use crate::defs::{Footprint, ObjectDef, ObjectKind};
use crate::economy::{Extractor, Worker};
use crate::ids::{ObjectId, PlayerId};
use crate::landing::Landing;
use crate::map::Map;
use crate::mover::Mover;
use crate::orders::Orders;
use crate::patches::Tank;
use crate::popup::PopUp;
use crate::production::Production;
use crate::progress::Progress;
use crate::scenario::BuildingOrientation;
use crate::stock::Stock;
use crate::supply_run::ChopperState;
use crate::tether::Tether;
use crate::thrust::Thrust;
use crate::toggle::ModeToggle;
use crate::transform::Transform;
use crate::tunnel::TunnelState;
use crate::units::{SU_PER_GU, TilePos};

/// An object of the world. A new field is set in [`Object::new`], the one place that names every field.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Object {
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub owner: Option<PlayerId>,
    /// Center position, space units.
    pub pos: Vec2,
    /// `pos` at the start of the most recent tick (for client-side interpolation).
    pub prev_pos: Vec2,
    /// Radians. 0 = east (+x); positive = clockwise on screen (+y is south).
    pub facing: f32,
    pub prev_facing: f32,
    /// Current HP of destructible objects. Fractional (`systems/combat.md > MinimumDamage`).
    pub hp: Option<f32>,
    /// Current Shields (`systems/combat.md > Shields`; `shields`): `Some` for an object whose
    /// kind has MaxShields, the Colonists' units and buildings, from 0 to its maximum now (`Object::max_shields`);
    /// `None` for everything else. Fractional, as HP. Optional in files (full Shields when absent: `sim/load.rs`).
    #[serde(default)]
    pub shields: Option<f32>,
    /// Footprint of tile-based objects (structures, resources).
    pub placement: Option<Placement>,
    /// Resource node state (`core/map.md > Resource`).
    pub resource: Option<ResourceState>,
    /// Units: the command queue and the current order (`systems/controls/commands.md > Unit Command`).
    pub orders: Option<Orders>,
    /// Units: movement state (`docs/movement.md > 3`).
    pub mover: Option<Mover>,
    /// Units that can attack: the attack sequence (`systems/combat.md`; `combat`).
    pub attack: Option<AttackState>,
    /// Units with two forms: the form it is in, the one it works toward being its type
    /// (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`; `toggle`): how far up a Riot Shield is, a
    /// Legionnaire's form and its conversion under way. Optional in files.
    #[serde(default)]
    pub mode_toggle: Option<ModeToggle>,
    /// A structure that mines, standing on a Space Crystals patch: the patch and its mining cycle
    /// (`factions/gdo/economy.md > ExtractionPlate`; `economy::mining`). `None` for everything else, a plate on bare
    /// ground included.
    pub extractor: Option<Extractor>,
    /// A structure that produces units: its queue, the progress of the unit in production and its rally point
    /// (`factions/gdo/structures/barracks.md > BarracksInstanceState`; `production`). Optional in files, so that
    /// states saved before it existed still load.
    #[serde(default)]
    pub production: Option<Production>,
    /// A structure that constructs buildings, the Deployment Center and the Extraction Facility: what it is
    /// building, or the building it holds ready to place (`factions/gdo/structures/deployment_center.md >
    /// DeploymentCenterInstanceState`, `factions/gdo/economy.md > ExtractionFacility`; `construction`). `None` for
    /// everything else. Optional in files, so that states saved before it existed still load.
    #[serde(default)]
    pub constructor: Option<Constructor>,
    /// A worker, the Drone: the load it carries, its AssignedDropOff and the patch it gathers
    /// (`factions/colonists/units/drone.md > Gathering`, `factions/colonists/units/drone.md > Assigned Drop-off`;
    /// `economy::gathering`). `None` for everything else. Optional in files, so that states saved before it existed
    /// still load.
    #[serde(default)]
    pub worker: Option<Worker>,
    /// An object transforming into its kind, a building being warped in from a Beacon: what it was, its progress
    /// and what it paid (`factions/colonists/economy.md > Warp In`; `transform`, which also gives
    /// its interpolated maxima, `Object::max_hp`). `None` for everything else. Optional in files.
    #[serde(default)]
    pub transform: Option<Transform>,
    /// A Tunnel: its tier (`factions/syndicate/tunnels.md > Tunnel > Tiers`; `tunnel`), which its
    /// MaxHP follows (`Object::max_hp`). `None` for everything else. Optional in files, and left out of them while
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel: Option<TunnelState>,
    /// A site, a structure under construction on its site: its progress and the unit that builds it
    /// (`factions/syndicate/units/agent.md > Building > Tunnel Construction Flow`;
    /// `construction::site`, which also gives its maximum HP by the ConstructionHP Rule, `Object::max_hp`). `None` for
    /// everything else. Optional in files, and left out of them while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub construction: Option<Construction>,
    /// A neutral expansion's decay (`factions/syndicate/tunnels.md > Losing Tunnels`; `sim/tunnels.rs`): how much of
    /// its MaxHP it has lost to it, counted out exactly per tick
    /// from the tick its Tunnel fell until it is reclaimed or destroyed. `None` for everything else. Optional in files,
    /// and left out of them while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decay: Option<Progress>,
    /// A turret with a pop-up form: where it is between underground and the surface
    /// (`factions/syndicate/structures/laser_turret.md > Pop-up turret`; `popup`), set from its first tick, lowered.
    /// `None` for everything else. Optional in files, and left out of them while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub popup: Option<PopUp>,
    /// A Cults unit's lineage, one entry per Recruit the unit embodies: the Recruitment Hall that produced each
    /// (`factions/cults/structures/recruitment_hall.md > Unit Control Tracking`). A Recruit has one entry, the Hall
    /// that made it (`Sim::release_unit`; the starting Hall's for the starting Recruits); a unit trained from several
    /// Recruits, a Seeker from two, has one per Recruit consumed, the same Hall perhaps twice (`Sim::train` joins the
    /// consumed Recruits' entries). Each entry is a point of Unit Control used at its Hall
    /// (`crate::recruitment::Lineages`); an entry whose Hall is gone stays, and is an orphaned point, which counts
    /// toward the global usage only (`factions/cults/structures/recruitment_hall.md > On Destruction`). Empty for
    /// everything else, and for a Cults unit that no Hall produced (a map's or a debug spawn's), whose whole cost is
    /// orphaned. A kind change keeps it (`Sim::change_kind`). Optional in files, and left out of them while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lineage: Vec<ObjectId>,
    /// A Cults infantry unit's Augmentations (`factions/cults/augmentation.md > AugmentationState (per unit
    /// instance)`, `crate::augmentation`), by which the buildings that hold it choose it: neither
    /// for every other unit. It stays with the unit inside a building and when it is trained into infantry, and goes
    /// when it is trained into a vehicle or an aircraft (`Sim::train`), or changes into any kind that can't
    /// have it (`Sim::change_kind`). Its effects are read through the accessors (`Object::max_hp_with`,
    /// `Object::movement`, `Object::max_speed`, `combat::weapons`), at its owner's current levels, never stored.
    /// Optional in files and left out of them while it has neither, and hashed only then, so that states saved before
    /// it existed load and those without one hash as they did.
    #[serde(default, skip_serializing_if = "Augmentation::is_none")]
    pub augmentation: Augmentation,
    /// The energy of an object whose type has an energy pool (`ObjectDef::energy`; `crate::energy`), the Disciple's: a
    /// whole number of [`crate::energy::ONE`]s, a point each, from 0 to its type's maximum. It comes with the type's
    /// start, as the object comes into the game or becomes of the type (`Sim::change_kind`), and regenerates every tick
    /// (`crate::energy::step`). `None` for every other object. Optional in files and left out of them while `None`, and
    /// hashed only while set (`sim/load.rs`: an object of such a type at its start when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<u32>,
    /// The room its energy pool has gained from research (`crate::energy::max_of`; `Effect::Capacity` with
    /// `PoolUse::Energy`, `crate::tech_effects`), in `energy`'s units: 0 for most objects. Optional in files and left
    /// out of them while 0, and hashed only while set.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub energy_raised: u32,
    /// The defeated player whose research a neutral unit keeps (`core/game_rules.md > On Defeat`): its owner, set as
    /// it turns neutral (`economy::defeat`) if its stats follow research (`economy::defeat::keeps_research`: an
    /// Augmentation, or a weapon raised by a level of its owner's). Their research is frozen with no copy of it: a
    /// defeated player owns no structure, so completes no research again
    /// (`Sim::complete_research`). Only research reads it (`augmentation::Research::levels_of`): for everything else
    /// the unit is no one's. `None` for every other object. Optional in files and left out of them while `None`, and
    /// hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_research: Option<PlayerId>,
    /// The buffs a unit holds (`crate::buffs`): each an area ability's effect until its end
    /// (`factions/cults/structures/shrine.md > Abilities`), at most one of each ability, in the abilities' order. It
    /// stays with the unit inside a building, and through a change of kind while the ability affects the new kind
    /// (`Sim::change_kind`). Empty for every other object. Optional in files and left out of them while empty, and
    /// hashed only then.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buffs: Vec<Buff>,
    /// A unit's stock (`crate::stock`): the items its type carries (`UnitDef::stock`), the
    /// Drone Operator's drones, and the purchase under way. `None` for every other object. Optional in files and left
    /// out of them while `None`, and hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock: Option<Stock>,
    /// A launched drone's leash (`crate::tether`): the operator that launched it, whose
    /// [`Object::drone`] it is, and the tick its battery runs out in. `None` for every other object, a drone a debug
    /// command spawned among them. Optional in files, left out of them and hashed only while set, as [`Object::stock`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tether: Option<Tether>,
    /// The drone an operator has out (`crate::tether`), whose [`Object::tether`] names it: an operator with one out
    /// can't move (`combat::may_move`). `None` while it has none out, and for every other object. Optional in files,
    /// left out of them and hashed only while set, as [`Object::stock`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drone: Option<ObjectId>,
    /// The wait after a cast of an ability with a cooldown (`AbilityDef::cooldown`), under
    /// way: the Radar Station's Scan's (`factions/gdo/structures/radar_station.md > Placeholder stats`), each Radar
    /// Station having its own cooldown. It casts again once the wait is
    /// over. Set by the cast, from the tick of the cast on; each tick's economy phase takes it on by its owner's Power
    /// ratio, a consumer's slowed at negative Power (`crate::cooldown`), and drops it once done.
    /// `None` for every other object, and once the wait is over. It is counted down rather than stored as a tick
    /// (`cooldown_until`), which the Power ratio can't slow. Optional in files and left out of them while `None`, and
    /// hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown: Option<Progress>,
    /// An aircraft's ammo and base (`crate::aircraft`): the rounds it has left and the
    /// Airfield it is assigned to (`factions/gdo/structures/airfield.md > Aircraft Support`), for a unit whose type
    /// has ammo (`UnitDef::ammo`, the Hornet). `None` for every other object. Optional in files and left out of them
    /// while `None`, and hashed only while set (`sim/load.rs`: full ammo, unassigned when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aircraft: Option<AircraftState>,
    /// An illusion's parent (`crate::mirage`; `factions/cults/units/disciple.md > Spells > Mirage`): the Disciple whose
    /// Mirage made it, of its kind, which it vanishes with. The illusion is an object of its parent's kind, so that
    /// every enemy sees a Disciple: what this link makes of it (double damage, no Unit Control, no energy and no spell
    /// of its own, its parent's energy shown, its parent's channel mirrored) is read from it, and only its owner's
    /// client shows it. `None` for every other object. Optional in files and left out of them while `None`, and hashed
    /// only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub illusion_of: Option<ObjectId>,
    /// `systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle`: the enemy whose hit last
    /// damaged this unit while it stood idle, scanning, from phase 5e (`combat::answer`) to the unit's next turn in the
    /// behaviours (`orders::run`), which clears it, its idle scan acquiring it (`orders::engage::idle`). `None` for
    /// every other object. Optional in files and left out of them while `None`, and hashed only while set, so that
    /// states saved before it existed load and those without one hash as they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacked_by: Option<ObjectId>,
    /// A unit's tanks and their toggles (`crate::patches`): how much of each charge it has
    /// used, whether its toggle is on, and where it laid its trail's last patch, for a unit whose type has tanks
    /// (`UnitDef::tanks`, the Shadebringer). `None` for every other object. Optional in files and left out of them
    /// while `None`, and hashed only while set (`sim/load.rs`: full and off when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tanks: Option<Tank>,
    /// A unit's thrusts (`crate::thrust`; `factions/syndicate/units/prism.md > Movement`): the charges it has spent and
    /// its burst under way, for a unit whose type has thrusts (`UnitDef::thrust`, the Prism). `None` for every other
    /// object. Optional in files and left out of them while `None`, and hashed only while set, so that states saved
    /// before it existed load (a Prism's with none spent: `sim/load.rs`) and those without one hash as they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thrust: Option<Thrust>,
    /// A Supply Chopper's cargo, attachment and landing (`crate::supply_run`), for a unit whose type has a
    /// `UnitDef::supply_chopper`. `None` for every other object. Optional in files and left out of them while `None`,
    /// and hashed only while set, so that states saved before it existed load (a chopper's empty, unattached and in the
    /// air: `sim/load.rs`) and those without one hash as they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chopper: Option<ChopperState>,
    /// A Supply Tower's Scheduled Supply Delivery Station (`factions/gdo/economy.md > SupplyTower >
    /// SupplyTowerInstanceState`: "ScheduledSDS"; `Sim::step_schedules`), set by a `Command::Schedule`. `None` for
    /// every other object, and for a tower with no schedule. Optional in files and left out of them while `None`, and
    /// hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<ObjectId>,
    /// Its landing on a spot, for an aircraft from the first frame of its landing to its take-off (`crate::landing`;
    /// `systems/mechanics/aircraft_landing.md > Landing archetypes`): an Airfield's aircraft on one of its slots, a
    /// Supply Chopper on a Supply Tower's or a Supply Delivery Station's spot. `None` in the air, and for every other
    /// object. Optional in files and left out of them while `None`, and hashed only while set, with the state of an
    /// aircraft or a chopper (`hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing: Option<Landing>,
    /// Amplify's mark (`crate::surge`): the unit's next surge uses its whole energy pool. `false` for every other
    /// object, and once that surge is fired. Optional in files and left out of them while `false`, and hashed only
    /// while set, so that states saved before it existed load and those without it hash as they did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub amplified: bool,
    /// The payload of its next missile (`crate::blight`): Smite for every object, Blight once a Hand of Heaven has
    /// switched to it (`Ability::Payload`). Optional in files and left out of them while Smite, and hashed only while
    /// Blight.
    #[serde(default, skip_serializing_if = "crate::blight::Payload::is_smite")]
    pub payload: crate::blight::Payload,
    /// Its blight timer (`crate::blight`): what is left of the Blight it carries. `None` for a clean object. Optional
    /// in files and left out of them while `None`, and hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blight: Option<crate::blight::Poisoned>,
    /// Its part in a relay (`crate::relay`): a relaying unit's lock, or an armed Prism's units. `None` for every other
    /// object. Optional in files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<crate::relay::Relay>,
    /// Its fall after a Drop's jump (`crate::paradrop`). `None` for every other object, and once it has landed.
    /// Optional in files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fall: Option<crate::paradrop::Fall>,
    /// A mine's fuse once it is set off (`crate::combat::mines`): the tick it blasts in. `None` for every other object,
    /// and for a mine not set off. Optional in files and left out of them while `None`, and hashed only while set,
    /// under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuse: Option<crate::units::Tick>,
    /// The reloads its weapons out of hand keep (`crate::kept_reloads`), each until the weapon is in hand again. Empty
    /// for every other object. Optional in files and left out of them while empty, and hashed only while set, under a
    /// tag of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept_reloads: Vec<crate::kept_reloads::KeptReload>,
    /// Its upgrade in place to its next stage while one is under way (`crate::stage_upgrade`). `None` for every other
    /// object. Optional in files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_upgrade: Option<crate::stage_upgrade::StageUpgrade>,
    /// Its Transport's delay while it is in one (`crate::transport`). `None` for every other object. Optional in files
    /// and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transport: Option<crate::transport::Transport>,
    /// The tick its stasis ends in while it is in stasis (`crate::stasis`). `None` for every other object. Optional in
    /// files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stasis: Option<crate::units::Tick>,
    /// Its abilities' cooldowns under way (`crate::ability_cooldown`), one per spell, sorted by it. Empty for every
    /// other object. Optional in files and left out of them while empty, and hashed only while set, under a tag of its
    /// own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ability_cooldowns: Vec<crate::ability_cooldown::AbilityCooldown>,
    /// Its sources while it is disabled (`crate::disabled`). `None` for every other object. Optional in files and left
    /// out of them while `None`, and each source hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<crate::disabled::Disabled>,
    /// Its anchor in flight, for a caster that launched one (`crate::anchor`). `None` for every other object. Optional
    /// in files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<crate::anchor::Anchor>,
    /// Whether it has thrown the grenade it carries (`crate::grenades`). False for every other object.
    /// Optional in files and left out of them while false, and hashed only while true, under a tag of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grenade_thrown: bool,
    /// The ticks left of its Refract while it is refracted (`crate::refract`). `None` for every other object. Optional
    /// in files and left out of them while `None`, and hashed only while set, under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refract: Option<crate::units::Tick>,
    /// Its cast source with a turn rate, from the first time it turns or a cast waits for it (`crate::cast_source`).
    /// `None` for every other object. Optional in files and left out of them while `None`, and hashed only while set,
    /// under a tag of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_source: Option<crate::cast_source::CastSource>,
}

impl Object {
    /// An object of `kind` at `pos`, at full HP and shields, facing 0, with no placement and no capability state:
    /// every other field is empty. Callers set what they need with struct-update syntax.
    pub fn new(id: ObjectId, kind: ObjectKind, owner: Option<PlayerId>, pos: Vec2) -> Self {
        Object {
            id,
            kind,
            owner,
            pos,
            prev_pos: pos,
            facing: 0.0,
            prev_facing: 0.0,
            hp: kind.def().max_hp,
            shields: kind.def().max_shields,
            placement: None,
            resource: None,
            orders: None,
            mover: None,
            attack: None,
            mode_toggle: None,
            extractor: None,
            production: None,
            constructor: None,
            worker: None,
            transform: None,
            tunnel: None,
            construction: None,
            decay: None,
            popup: None,
            lineage: Vec::new(),
            augmentation: Default::default(),
            energy: None,
            energy_raised: 0,
            kept_research: None,
            buffs: Vec::new(),
            stock: None,
            tether: None,
            drone: None,
            cooldown: None,
            aircraft: None,
            illusion_of: None,
            attacked_by: None,
            tanks: None,
            thrust: None,
            chopper: None,
            schedule: None,
            landing: None,
            amplified: false,
            payload: crate::blight::Payload::Smite,
            blight: None,
            relay: None,
            fall: None,
            fuse: None,
            kept_reloads: Vec::new(),
            stage_upgrade: None,
            transport: None,
            stasis: None,
            ability_cooldowns: Vec::new(),
            disabled: None,
            anchor: None,
            grenade_thrown: false,
            refract: None,
            cast_source: None,
        }
    }

    pub fn def(&self) -> &'static ObjectDef {
        self.kind.def()
    }

    /// Where the object counts as being for vision, targeting, the grids and selection: its position, which only a
    /// Glider's leaves the map (`systems/units.md > Air Collision`), clamped onto the map, to the nearest point of the
    /// nearest edge tile (`Map::clamp_point`): so a Glider off the map is still seen and attacked. Only the movement
    /// and the client's drawing read the true position.
    pub fn map_pos(&self, map: &Map) -> Vec2 {
        map.clamp_point(self.pos)
    }
}

/// `core/entities.md > Structure Instance`: rotation in 90° steps, plus flips.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rotation {
    #[default]
    R0,
    R90,
    R180,
    R270,
}

/// Where a tile-based object sits.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    /// Top-left tile of the footprint.
    pub origin: TilePos,
    /// Footprint size in tiles **after** rotation (90°/270° swap w and h).
    pub w: u32,
    pub h: u32,
    pub rotation: Rotation,
    pub flip_h: bool,
    pub flip_v: bool,
}

impl Placement {
    /// Unrotated placement of `footprint` with its top-left at `origin`.
    /// Panics for unit silhouettes (units have no tile placement).
    pub fn new(origin: TilePos, footprint: Footprint) -> Self {
        let Footprint::Tiles { w, h } = footprint else {
            panic!("only tile footprints can be placed");
        };
        Self {
            origin,
            w,
            h,
            rotation: Rotation::R0,
            flip_h: false,
            flip_v: false,
        }
    }

    /// Center of the footprint, space units.
    pub fn center(&self) -> Vec2 {
        self.origin.corner() + Vec2::new(self.w as f32, self.h as f32) * (SU_PER_GU / 2.0)
    }

    /// All tiles covered, row by row.
    pub fn tiles(&self) -> impl Iterator<Item = TilePos> + '_ {
        let o = self.origin;
        (0..self.h as i32).flat_map(move |dy| (0..self.w as i32).map(move |dx| TilePos::new(o.x + dx, o.y + dy)))
    }

    /// Whether it covers a tile that `other` covers.
    pub fn overlaps(&self, other: &Placement) -> bool {
        // 64-bit ends: no overflow, wherever a footprint lies.
        let span = |start: i32, len: u32| (i64::from(start), i64::from(start) + i64::from(len));
        let apart = |(a0, a1): (i64, i64), (b0, b1): (i64, i64)| a1 <= b0 || b1 <= a0;
        !(apart(span(self.origin.x, self.w), span(other.origin.x, other.w))
            || apart(span(self.origin.y, self.h), span(other.origin.y, other.h)))
    }

    /// How it is turned (`core/entities.md > Structure Type`).
    pub fn orientation(&self) -> BuildingOrientation {
        BuildingOrientation {
            rotation: self.rotation,
            flip_h: self.flip_h,
            flip_v: self.flip_v,
        }
    }
}

/// State of map resources (`core/map.md`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ResourceState {
    /// `core/map.md > SpaceCrystalsPatch > RemainingAmount`.
    CrystalPatch { remaining: u32 },
    /// `core/map.md > SupplyDeliveryStation`. Delivery countdown only runs while
    /// `current_supplies == 0`.
    SupplyStation {
        delivery_size: u32,
        /// Ticks between deliveries (`DeliveryInterval`).
        delivery_interval: u32,
        current_supplies: u32,
        /// Ticks until the next delivery (`NextDeliveryTime`); `None` while supplies remain.
        next_delivery_in: Option<u32>,
    },
}

/// Whether `n` is 0: a field serialized only while set.
fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// A full `Object` literal names every field, the newest one included, so a line `kept_reloads: Vec::new(),` outside
    /// `object.rs` means an object built without `Object::new`.
    #[test]
    fn no_full_object_literal_outside_the_constructor() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        rust_files(&crates, &mut files);
        let marker = ["kept_reloads:", " Vec::new(),"].concat();
        let offenders: Vec<_> = files
            .iter()
            .filter(|p| !p.ends_with("sim/src/object.rs"))
            .filter(|p| std::fs::read_to_string(p).is_ok_and(|s| s.lines().any(|l| l.trim() == marker)))
            .collect();
        assert!(
            offenders.is_empty(),
            "build an `Object` with `Object::new`: {offenders:?}"
        );
    }
}
