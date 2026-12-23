//! The soak's fight (`super`, module docs, 2): each player's [`EXTRAS`], debug spawns by their home, sent at the
//! point halfway to the next player's home, where they meet that player's, with the casts, channels and locks of a
//! player who uses them:
//! - the Cults' **Hand of Heaven** drives there on a Move, through whatever is in its way (a crusher crushes only on
//!   the move, `movement::crush`), then back and forth across it;
//! - their first **Sparrow** circles a map corner first (the seed's), off the map's edge as its turns take it
//!   (`systems/units.md > Air Collision`);
//! - their **Prayer-mobile** casts Suppress at enemies in its arc and Inspire on its own infantry around it, the seed
//!   choosing which comes first (it starts with 50 energy, regains 0.5 a second, and they cost 100 and 75): for
//!   Suppress first it waits at home until it can, then drives to the meeting point;
//! - their **Shrine**, spawned with the Recruits that charge it (`Refill::PerUnitInside`), casts Health
//!   regeneration on their army and Empowerment on their casters, in turn;
//! - their **Disciples** channel Shroud with enemies near, the first of each player's casting Mirage once
//!   first, its illusions mirroring its channels from then on; and the GDO's **Rocketmen** lock on;
//! - the Colonists' **Carriers** take their Talons aboard, launch them, are put in stasis and one is removed loaded,
//!   and their Star Portal trains Talons into them by its rally (`Fight::carriers`).
//! - the GDO's, the Syndicate's and the Cults' labs research at random, Recruits staffing the Cults'
//!   (`super::labs`), and the Syndicate's **Guards** and **Grenadiers** throw their grenades and are rearmed
//!   beside their Vault (`super::grenades`).
//!
//! Each command is one the gate takes as the game stands before its step, a caster's one a tick.

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::buffs;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
use sc_sim::hp_restoration::repair::is_vehicle;
use sc_sim::overcharge;
use sc_sim::{
    Ability, AreaAbility, Command, DebugCommand, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, ProductionCommand, Reject, Rng, SU_PER_GU, Sim, SimEvent, SpawnAt, TICKS_PER_SECOND, Target, Tick,
    TilePos, Vec2,
};

use super::Tally;
use super::grenades::Grenades;
use super::labs::Labs;

use ObjectKind::{
    AdvancedMechanics, AerospaceAssembly, Arsenal, AssaultBike, CareerCampus, Carrier, ChemicalPlant, Demolisher,
    Disciple, ExophysicsEngine, FieldEngineer, Forge, FusionCore, Generator, GreasePit, Grenadier, Guard, Gunner,
    Gunworks, HandOfHeaven, IndustrialPowerplant, Lancer, Militant, NavigationSpire, NullChamber, Observer, OpticsLab,
    OrbitalCommand, Peacekeeper, Phantom, PrayerMobile, PropulsionLabs, Psion, PsionicAmplifier, Recruit, RelayArray,
    RifleLegionnaire, Rocketman, SabreLegionnaire, ScrapHangar, Seeker, Shadebringer, ShieldBattery, Shrine, Skysling,
    SlingerMissile, SlingerRifle, Sparrow, StarPortal, StructuralAnalyzer, SupplyTower, Talon, Temple, Transporter,
    Vault, VehicleAssembly, Warden,
};

/// Each faction's extras for the fight, spawned by their home: the GDO's labs research (`super::labs`), the Supply
/// Tower, the Industrial Powerplant and the Generators giving the power they draw; the Syndicate's labs research too,
/// the Vehicle Assembly, the Vault and the Aerospace Assembly being the buildings some of their one-offs require
/// (`factions/syndicate/structures/optics_lab.md > Research > Level requirements`), and its Shadebringer, Phantom and
/// Assault Bikes press Refract, its Guards and Grenadiers throw their grenades (`super::grenades`); the Cults' first
/// [`SHRINE_STAFF`] Recruits go into their Shrine, and the rest staff their labs, which research (`super::labs`); the
/// Colonists' Fusion Core, Structural Analyzer, Exophysics Engine, Psionic Amplifier and Relay Array research there
/// too, as do their Navigation Spires; their Carriers, Talons, Star Portal and second Shield Battery play the Carriers'
/// arm ([`Fight::carriers`]), and their Navigation Spires, buildings that do nothing else, give the Beacon Capacity the
/// Star Portal's Talons need to start (`factions/colonists/economy.md > Beacon > BeaconCapacity provided - 5`), past
/// what the other extras use.
const EXTRAS: &[(Faction, &[(ObjectKind, usize)])] = &[
    (
        Faction::Gdo,
        &[
            (Peacekeeper, 4),
            (Rocketman, 2),
            (FieldEngineer, 1),
            (Arsenal, 1),
            (CareerCampus, 1),
            (AdvancedMechanics, 1),
            (PropulsionLabs, 1),
            (SupplyTower, 1),
            (IndustrialPowerplant, 1),
            (Generator, 3),
        ],
    ),
    (
        Faction::Colonists,
        &[
            (SabreLegionnaire, 3),
            (RifleLegionnaire, 2),
            (SlingerMissile, 1),
            (SlingerRifle, 1),
            (Skysling, 1),
            (Lancer, 1),
            (Warden, 1),
            (Demolisher, 1),
            (Talon, 8),
            (Observer, 1),
            (Transporter, 1),
            (ShieldBattery, 2),
            (Psion, 2),
            (Carrier, 2),
            (StarPortal, 1),
            (FusionCore, 1),
            (StructuralAnalyzer, 1),
            (ExophysicsEngine, 1),
            (PsionicAmplifier, 1),
            (RelayArray, 1),
            (NavigationSpire, 16),
        ],
    ),
    (
        Faction::Syndicate,
        &[
            (Guard, 2),
            (Grenadier, 2),
            (AssaultBike, 2),
            (Shadebringer, 1),
            (Phantom, 1),
            (Vault, 1),
            (OpticsLab, 1),
            (ChemicalPlant, 1),
            (NullChamber, 1),
            (Forge, 1),
            (OrbitalCommand, 1),
            (VehicleAssembly, 1),
            (AerospaceAssembly, 1),
        ],
    ),
    (
        Faction::Cults,
        &[
            (HandOfHeaven, 1),
            (PrayerMobile, 1),
            (Seeker, 1),
            (Sparrow, 2),
            (Militant, 3),
            (Gunner, 1),
            (Disciple, 2),
            (Recruit, 18),
            (Temple, 1),
            (Gunworks, 1),
            (GreasePit, 1),
            (ScrapHangar, 1),
        ],
    ),
];
/// The Cults' Recruits that go into their Shrine, as many as it holds
/// (`factions/cults/structures/shrine.md`); the rest of their extras' Recruits staff their labs (`super::labs`).
const SHRINE_STAFF: usize = 8;
/// The lattice the extras' spots are on, around their home, and how far out it reaches, in steps.
const STEP: f32 = 2.0 * SU_PER_GU;
const REACH: i32 = 7;
/// The nearest to their home's centre an extra spawns.
const CLEAR: f32 = 4.0 * SU_PER_GU;
/// How often idle extras are sent at the meeting point again, and how long the first Sparrow circles its corner.
const REORDER: Tick = 4 * TICKS_PER_SECOND;
const CORNER_TIME: Tick = 15 * TICKS_PER_SECOND;
/// How far an enemy may be for a Disciple to channel Shroud, or a Rocketman to lock on, and how long a Disciple
/// waits between two channels.
const SHROUD_RANGE: f32 = 6.0 * SU_PER_GU;
const LOCK_RANGE: f32 = 12.0 * SU_PER_GU;
const SHROUD_GAP: Tick = 10 * TICKS_PER_SECOND;
/// How often a Slinger converts and a Transporter transports.
const CONVERT_GAP: Tick = 12 * TICKS_PER_SECOND;
const TRANSPORT_GAP: Tick = 20 * TICKS_PER_SECOND;
/// The length of a Psion's cycle of casts, its seconds each one's turn (`Fight::commands`).
const PSION_CYCLE: Tick = 10 * TICKS_PER_SECOND;
/// The length of the Carriers' cycle ([`Fight::carriers`]), and the cycle in which a loaded Carrier is removed.
const CARRIER_CYCLE: Tick = 40 * TICKS_PER_SECOND;
const REMOVAL_CYCLE: Tick = 2;
/// How far from a Carrier the enemy it launches at may be, and what its owner keeps in the bank beside a Talon's
/// price before the Star Portal trains one (so that the opening's commands of the same step are paid first).
const LAUNCH_RANGE: f32 = 20.0 * SU_PER_GU;
const RESERVE: u32 = 500;

/// The fight (module docs): spawned in its first two ticks (the Shrines in the first, the units in the second), then
/// played from its third.
pub(super) struct Fight {
    from: Tick,
    /// Each player, and the player whose extras theirs meet.
    players: Vec<(PlayerId, Faction, PlayerId)>,
    /// The spawns not yet seen in the game: whose, what, where.
    pending: Vec<(PlayerId, ObjectKind, Vec2)>,
    /// Each player's extras and Shrine, once spawned.
    army: BTreeMap<PlayerId, Vec<ObjectId>>,
    shrines: BTreeMap<PlayerId, ObjectId>,
    /// The Sparrow that circles a corner first, and the corner the seed picked.
    corner: Option<ObjectId>,
    corner_pick: u32,
    /// Whether a Prayer-mobile saves its energy for Suppress until it has cast one (the seed's pick), and those that
    /// have.
    suppress_first: bool,
    /// The Psions' commands the gate took and refused, and the Preservations (self-casts of Stasis) among those taken,
    /// since the last [`Fight::after`].
    psion_taken: u32,
    psion_refused: u32,
    psion_preservations: u32,
    suppressed: Vec<ObjectId>,
    /// The ability each Shrine casts next.
    next: BTreeMap<ObjectId, AreaAbility>,
    /// How many times each Hand of Heaven has crossed the meeting point.
    crossings: BTreeMap<ObjectId, u32>,
    /// The Disciples that have cast Mirage.
    mirrored: Vec<ObjectId>,
    /// The tick each Disciple last channelled Shroud from.
    channelled: BTreeMap<ObjectId, Tick>,
    /// The Carriers' arm ([`Fight::carriers`]): each player's Shield Battery that casts Stasis on their Carrier; what
    /// each player's commands of the step paid (the Star Portal's trainings, for the books); the Carriers given an
    /// order without Shift in the step; the Carriers in stasis that were given a Launch Talons in it; the Carriers
    /// launching at an enemy as the last step left them, and the enemy; the passengers Charged aboard then.
    batteries: BTreeMap<PlayerId, ObjectId>,
    paid: BTreeMap<PlayerId, u32>,
    ordered: BTreeSet<ObjectId>,
    tried_in_stasis: BTreeSet<ObjectId>,
    launching: BTreeMap<ObjectId, ObjectId>,
    charged: BTreeSet<ObjectId>,
    /// The Launch Talons the gate took, and those it refused because nothing was aboard or the Carrier was in stasis,
    /// since the last [`Fight::after`].
    launches: u32,
    refused_empty: u32,
    refused_stasis: u32,
    /// The GDO and Syndicate sides' research and gated presses (Riot Shield, Refract), and the Syndicate sides'
    /// grenades (Sonic, EMP), each on their own random numbers.
    labs: Labs,
    grenades: Grenades,
}

impl Fight {
    pub(super) fn new(players: &[(PlayerId, Faction)], from: Tick, rng: &mut Rng) -> Self {
        let n = players.len();
        let players = (players.iter().enumerate())
            .map(|(i, &(player, faction))| (player, faction, players[(i + 1) % n].0))
            .collect();
        Self {
            from,
            players,
            pending: Vec::new(),
            army: BTreeMap::new(),
            shrines: BTreeMap::new(),
            corner: None,
            corner_pick: rng.below(4),
            suppress_first: rng.below(2) == 1,
            psion_taken: 0,
            psion_refused: 0,
            psion_preservations: 0,
            suppressed: Vec::new(),
            next: BTreeMap::new(),
            crossings: BTreeMap::new(),
            mirrored: Vec::new(),
            channelled: BTreeMap::new(),
            batteries: BTreeMap::new(),
            paid: BTreeMap::new(),
            ordered: BTreeSet::new(),
            tried_in_stasis: BTreeSet::new(),
            launching: BTreeMap::new(),
            charged: BTreeSet::new(),
            launches: 0,
            refused_empty: 0,
            refused_stasis: 0,
            // Their own numbers, drawn after the picks above: nothing draws from `rng` after these, so the games play
            // as before.
            labs: Labs::new(rng.next_u64()),
            grenades: Grenades::new(rng.next_u64()),
        }
    }

    /// What `player`'s fight commands of the step being prepared pay, in Space Crystals and in Supplies: the Star
    /// Portal's trainings and the research (`super::labs`).
    pub(super) fn paid(&self, player: PlayerId) -> (u32, u32) {
        let (crystals, supplies) = self.labs.paid(player);
        (self.paid.get(&player).copied().unwrap_or(0) + crystals, supplies)
    }

    /// Whether `player` is granted the research's means in the step being prepared (`labs::Labs::granting`).
    pub(super) fn granting(&self, player: PlayerId) -> bool {
        self.labs.granting(player)
    }

    /// The fight's commands for the step to the next tick, each one the gate takes now (module docs).
    pub(super) fn commands(&mut self, sim: &Sim) -> Vec<PlayerCommand> {
        let tick = sim.tick() + 1;
        if tick < self.from {
            return Vec::new();
        }
        let mut commands = Vec::new();
        self.paid.clear();
        self.labs.clear();
        self.ordered.clear();
        let players = self.players.clone();
        for &(player, faction, enemy) in &players {
            let (Some(home), Some(theirs)) = (home(sim, player), home(sim, enemy)) else {
                continue;
            };
            let meet = (home + theirs) / 2.0;
            let across = (theirs - home).normalize_or_zero().perp() * 4.0 * SU_PER_GU;
            let mut give = |command: Command| {
                let c = PlayerCommand { player, command };
                let takes = sim.validate(&c).is_ok();
                if takes {
                    commands.push(c);
                }
                takes
            };
            if tick == self.from {
                let mut avoid = None;
                if faction == Faction::Cults
                    && let Some(origin) = shrine_site(sim, player, home)
                    && give(spawn(Shrine, player, SpawnAt::Tile(origin)))
                {
                    self.pending.push((player, Shrine, Vec2::ZERO));
                    avoid = Some(origin.center());
                }
                // The structures, before the units: a unit's spot is checked against them.
                for (kind, pos) in spots(sim, player, home, meet, true, avoid) {
                    if give(spawn(kind, player, at(kind, pos))) {
                        self.pending.push((player, kind, pos));
                    }
                }
                continue;
            }
            if tick == self.from + 1 {
                for (kind, pos) in spots(sim, player, home, meet, false, None) {
                    if give(spawn(kind, player, at(kind, pos))) {
                        self.pending.push((player, kind, pos));
                    }
                }
                continue;
            }
            let army: Vec<&Object> = (self.army.get(&player).into_iter().flatten())
                .filter_map(|&id| sim.object(id))
                .collect();
            let first = tick == self.from + 2;
            if first && let Some(battery) = army.iter().rev().find(|o| o.kind == ShieldBattery) {
                self.batteries.insert(player, battery.id);
            }
            let battery = self.batteries.get(&player).copied();
            let shrine = self.shrines.get(&player).copied();
            let mut attackers = Vec::new();
            let mut charging = Vec::new();
            let decoy = army.iter().find(|o| o.kind == Disciple).map(|o| o.id);
            for o in &army {
                let current = (o.orders.as_ref())
                    .and_then(|orders| orders.current.as_ref())
                    .map(|a| a.order.kind);
                let idle = o.orders.as_ref().is_none_or(|orders| orders.is_idle());
                let corner_ends = self.from + 2 + CORNER_TIME;
                let cornered = self.corner == Some(o.id);
                if o.kind == Recruit {
                    if first && charging.len() < SHRINE_STAFF {
                        charging.push(o.id);
                    }
                    continue;
                }
                let reorder = idle && (tick - self.from).is_multiple_of(REORDER);
                let waits = o.kind == PrayerMobile && self.suppress_first && !self.suppressed.contains(&o.id);
                if o.kind == HandOfHeaven {
                    if first || reorder {
                        let n = self.crossings.entry(o.id).or_default();
                        let side = [0.0, 1.0, -1.0][(*n as usize).min(1) + (*n as usize % 2)];
                        *n += 1;
                        give(order(o.id, OrderKind::Move(Target::Point(meet + across * side))));
                    }
                } else if waits {
                    // At home until it can cast Suppress, then to the meeting point.
                    let ready = sim.can_cast(player, &[o.id], AreaAbility::Suppress).is_ok();
                    if ready && current.is_none() && (idle || first) {
                        give(order(o.id, OrderKind::Move(Target::Point(meet))));
                    }
                } else if first && self.corner.is_none() && o.kind == Sparrow {
                    self.corner = Some(o.id);
                    give(order(
                        o.id,
                        OrderKind::Move(Target::Point(corner(sim, self.corner_pick))),
                    ));
                } else if cornered && tick < corner_ends {
                    // Circling its corner until then.
                } else if matches!(
                    o.kind,
                    Skysling
                        | Arsenal
                        | CareerCampus
                        | AdvancedMechanics
                        | PropulsionLabs
                        | Temple
                        | Gunworks
                        | GreasePit
                        | ScrapHangar
                        | Vault
                        | OpticsLab
                        | ChemicalPlant
                        | NullChamber
                        | Forge
                        | OrbitalCommand
                        | VehicleAssembly
                        | AerospaceAssembly
                        | SupplyTower
                        | IndustrialPowerplant
                        | Generator
                        | FusionCore
                        | StructuralAnalyzer
                        | ExophysicsEngine
                        | PsionicAmplifier
                        | RelayArray
                ) {
                    // A structure: it stands where it spawned.
                } else if matches!(o.kind, StarPortal | Carrier | Talon) || Some(o.id) == battery {
                    // The Carriers' arm's (`Fight::carriers`).
                } else if (cornered && tick == corner_ends) || first || reorder {
                    attackers.push(o.id);
                }
                match o.kind {
                    // The first Disciple casts Mirage once, with an enemy near, as soon as it can.
                    Disciple
                        if Some(o.id) == decoy
                            && !self.mirrored.contains(&o.id)
                            && nearest_enemy(sim, player, o.pos, SHROUD_RANGE).is_some()
                            && sim
                                .validate(&PlayerCommand {
                                    player,
                                    command: mirage(o.id),
                                })
                                .is_ok() =>
                    {
                        if give(mirage(o.id)) {
                            self.mirrored.push(o.id);
                        }
                    }
                    Disciple
                        if current != Some(OrderKind::Shroud)
                            && (self.channelled.get(&o.id)).is_none_or(|&at| tick >= at + SHROUD_GAP)
                            && nearest_enemy(sim, player, o.pos, SHROUD_RANGE).is_some() =>
                    {
                        if give(order(o.id, OrderKind::Shroud)) {
                            self.channelled.insert(o.id, tick);
                        }
                    }
                    Rocketman if !matches!(current, Some(OrderKind::TargetLock(_))) => {
                        if let Some(enemy) = nearest_enemy(sim, player, o.pos, LOCK_RANGE) {
                            give(order(o.id, OrderKind::TargetLock(enemy)));
                        }
                    }
                    SlingerMissile | SlingerRifle if (tick - self.from).is_multiple_of(CONVERT_GAP) => {
                        give(ability(o.id, Ability::Convert));
                    }
                    Transporter if (tick - self.from).is_multiple_of(TRANSPORT_GAP) => {
                        let cargo = (army.iter()).filter(|u| u.id != o.id && u.kind != Skysling);
                        let tried = cargo.map(|u| cast_on(o.id, OnUnitEffect::Transport, u.id));
                        for command in tried {
                            if sim
                                .validate(&PlayerCommand {
                                    player,
                                    command: command.clone(),
                                })
                                .is_ok()
                            {
                                give(command);
                                break;
                            }
                        }
                    }
                    ShieldBattery if Some(o.id) != battery => {
                        if let Some(hurt) = (army.iter()).find(|u| u.hp.zip(u.max_hp()).is_some_and(|(h, m)| h < m)) {
                            give(cast_on(o.id, OnUnitEffect::Overcharge, hurt.id));
                        }
                        if let Some(enemy) = nearest_enemy(sim, player, o.pos, LOCK_RANGE) {
                            give(cast_on(o.id, OnUnitEffect::Stasis, enemy));
                        }
                    }
                    Psion => {
                        // One cast a tick, by the tick in the cycle: plain ones, then some queued behind a Move.
                        let t = (tick - self.from) % PSION_CYCLE;
                        let second = TICKS_PER_SECOND;
                        let spot = o.pos + across;
                        let vehicle = (sim.objects())
                            .filter(|e| {
                                enemy_unit(e, player) && is_vehicle(e.kind) && e.pos.distance(o.pos) <= LOCK_RANGE
                            })
                            .min_by(|a, b| a.pos.distance_squared(o.pos).total_cmp(&b.pos.distance_squared(o.pos)))
                            .map(|e| e.id);
                        let spell = OnSelfEffect::Stasis;
                        let command = match t {
                            0 => vehicle.map(|target| cast_on(o.id, OnUnitEffect::Disable, target)),
                            x if x == second => Some(ability(o.id, Ability::PhaseAnchor { at: spot })),
                            x if x == 2 * second => Some(ability(o.id, Ability::PhaseShift)),
                            x if x == 4 * second => Some(ability(o.id, Ability::CastSelf { spell })),
                            x if x == 6 * second => Some(order(o.id, OrderKind::Move(Target::Point(meet)))),
                            x if x == 6 * second + 1 => Some(queued(o.id, OrderKind::PhaseAnchor { at: spot })),
                            x if x == 6 * second + 2 => Some(queued(o.id, OrderKind::PhaseShift)),
                            x if x == 6 * second + 3 => Some(queued(o.id, OrderKind::CastSelf { spell })),
                            x if x == 6 * second + 4 => vehicle.map(|target| {
                                let spell = OnUnitEffect::Disable;
                                queued(o.id, OrderKind::CastOn { spell, target })
                            }),
                            _ => None,
                        };
                        if let Some(command) = command {
                            let preservation = matches!(
                                command,
                                Command::Ability {
                                    ability: Ability::CastSelf { .. },
                                    ..
                                } | Command::Order {
                                    kind: OrderKind::CastSelf { .. },
                                    ..
                                }
                            );
                            if give(command) {
                                self.psion_taken += 1;
                                self.psion_preservations += u32::from(preservation);
                            } else {
                                self.psion_refused += 1;
                            }
                        }
                    }
                    PrayerMobile => {
                        let ahead = (sim.objects()).any(|e| {
                            enemy_unit(e, player) && buffs::in_area(AreaAbility::Suppress, o.pos, o.facing, e.pos)
                        });
                        let around = (sim.objects()).any(|u| {
                            u.id != o.id
                                && u.owner == Some(player)
                                && AreaAbility::Inspire.affects(u.kind)
                                && buffs::in_area(AreaAbility::Inspire, o.pos, o.facing, u.pos)
                        });
                        let saving = self.suppress_first && !self.suppressed.contains(&o.id);
                        if ahead && sim.can_cast(player, &[o.id], AreaAbility::Suppress).is_ok() {
                            if give(cast(o.id, AreaAbility::Suppress, o.pos)) {
                                self.suppressed.push(o.id);
                            }
                        } else if !saving && around && sim.can_cast(player, &[o.id], AreaAbility::Inspire).is_ok() {
                            give(cast(o.id, AreaAbility::Inspire, o.pos));
                        }
                    }
                    _ => {}
                }
            }
            if !attackers.is_empty() {
                give(Command::Order {
                    units: attackers,
                    kind: OrderKind::AttackMove(meet),
                    queue: false,
                });
            }
            if let Some(shrine) = shrine {
                if !charging.is_empty() {
                    give(Command::Order {
                        units: charging,
                        kind: OrderKind::Enter(shrine),
                        queue: false,
                    });
                }
                let next = *self.next.entry(shrine).or_insert(AreaAbility::Perseverance);
                let on = (army.iter())
                    .find(|o| o.kind != Recruit && next.affects(o.kind))
                    .map(|o| o.pos);
                if let Some(at) = on
                    && sim.sees_point(player, at)
                    && sim.can_cast(player, &[shrine], next).is_ok()
                    && give(cast(shrine, next, at))
                {
                    let other = match next {
                        AreaAbility::Perseverance => AreaAbility::Empowerment,
                        _ => AreaAbility::Perseverance,
                    };
                    self.next.insert(shrine, other);
                }
            }
            let arm = self.carriers(sim, player, tick, home, meet, across, &army);
            commands.extend(arm);
            commands.extend(self.labs.commands(sim, player, faction, first, &army));
            commands.extend(self.grenades.commands(sim, player, faction, tick, &army));
        }
        commands
    }

    /// The Carriers' arm (`factions/colonists/units/carrier.md`), `player`'s commands for the step to `tick`, on a
    /// cycle of [`CARRIER_CYCLE`] from the fight's first played tick, each a command a player gives. Their first
    /// Carrier on the map is the one the Talons board, the second the empty one:
    /// - at its start the Carriers move out past halfway to the meeting point, the Shield Battery following the first,
    ///   and every Talon on the map Enters the first (more than it holds, so that some follow it full:
    ///   `factions/colonists/units/carrier.md > Carrying Talons`), as again at 20 s and 28 s;
    /// - at 1 s the Star Portal rallies on the first and trains a Talon, if the bank holds its price and [`RESERVE`]
    ///   (`factions/colonists/units/carrier.md > Rally into the Carrier`);
    /// - in odd cycles, from 4 s to 6 s, the Shield Battery casts Stasis on the first, loaded; any Carrier in stasis is
    ///   given a Launch Talons once in it (`factions/colonists/units/carrier.md > In stasis`);
    /// - at 16 s both launch at the weakest enemy unit the player sees in [`LAUNCH_RANGE`], the empty one refused
    ///   (`factions/colonists/units/carrier.md > Launch Talons`); at 26 s at a point beyond the meeting point; at 34 s
    ///   the first moves to the meeting point, a launch at the nearest enemy unit it sees queued behind (Shift);
    /// - in the cycle [`REMOVAL_CYCLE`], from 10 s to 16 s, the first, loaded, is removed: the path a destruction takes
    ///   (`Sim::remove_objects`; `factions/colonists/units/carrier.md > Destroyed`).
    #[expect(
        clippy::too_many_arguments,
        reason = "the player's places, as `Fight::commands` worked them out"
    )]
    fn carriers(
        &mut self,
        sim: &Sim,
        player: PlayerId,
        tick: Tick,
        home: Vec2,
        meet: Vec2,
        across: Vec2,
        army: &[&Object],
    ) -> Vec<PlayerCommand> {
        let mut commands = Vec::new();
        let carriers: Vec<&Object> = army.iter().copied().filter(|o| o.kind == Carrier).collect();
        let Some(&first) = carriers.first() else {
            return commands;
        };
        let since = tick - (self.from + 2);
        let (cycle, t) = (since / CARRIER_CYCLE, since % CARRIER_CYCLE);
        let second = TICKS_PER_SECOND;
        let loaded = !sim.passengers(first.id).is_empty();
        let talons: Vec<ObjectId> = (army.iter()).filter(|o| o.kind == Talon).map(|o| o.id).collect();
        let battery = (self.batteries.get(&player)).and_then(|&id| sim.object(id));
        let portal = army.iter().find(|o| o.kind == StarPortal);
        let sees = |e: &&Object| enemy_unit(e, player) && sim.vision().sees(player, e);
        let enemies = |at: Vec2| {
            (sim.objects())
                .filter(sees)
                .filter(move |e| e.pos.distance(at) <= LAUNCH_RANGE)
        };
        let weakest = (enemies(first.pos))
            .min_by(|a, b| {
                let hp = |o: &Object| o.hp.unwrap_or(0.0);
                hp(a).total_cmp(&hp(b)).then(
                    a.pos
                        .distance_squared(first.pos)
                        .total_cmp(&b.pos.distance_squared(first.pos)),
                )
            })
            .map(|e| e.id);
        let nearest = (enemies(first.pos))
            .min_by(|a, b| {
                a.pos
                    .distance_squared(first.pos)
                    .total_cmp(&b.pos.distance_squared(first.pos))
            })
            .map(|e| e.id);
        let launch = |carrier: ObjectId, target: Target, queue: bool| Command::Order {
            units: vec![carrier],
            kind: OrderKind::LaunchTalons(target),
            queue,
        };
        let mut give = |fight: &mut Self, command: Command| {
            let is_launch = matches!(
                command,
                Command::Order {
                    kind: OrderKind::LaunchTalons(_),
                    ..
                }
            );
            let unqueued = match &command {
                Command::Order {
                    units, queue: false, ..
                } => units.clone(),
                _ => Vec::new(),
            };
            let c = PlayerCommand { player, command };
            match sim.validate(&c) {
                Ok(_) => {
                    commands.push(c);
                    fight.launches += u32::from(is_launch);
                    fight
                        .ordered
                        .extend(unqueued.into_iter().filter(|id| carriers.iter().any(|o| o.id == *id)));
                    true
                }
                Err(Reject::NothingInside) if is_launch => {
                    fight.refused_empty += 1;
                    false
                }
                Err(Reject::InStasis) if is_launch => {
                    fight.refused_stasis += 1;
                    false
                }
                Err(_) => false,
            }
        };
        // Any Carrier in stasis: a Launch Talons, once in it.
        for o in &carriers {
            if o.stasis.is_none() {
                self.tried_in_stasis.remove(&o.id);
            } else if self.tried_in_stasis.insert(o.id) {
                give(self, launch(o.id, Target::Point(meet), false));
            }
        }
        if cycle == REMOVAL_CYCLE && (10 * second..16 * second).contains(&t) && loaded {
            give(self, Command::Debug(DebugCommand::Remove { id: first.id }));
            return commands;
        }
        let board = |talons: Vec<ObjectId>| Command::Order {
            units: talons,
            kind: OrderKind::Enter(first.id),
            queue: false,
        };
        match t {
            0 => {
                let post = home + (meet - home) * 0.6;
                for (i, o) in carriers.iter().enumerate() {
                    give(
                        self,
                        order(o.id, OrderKind::Move(Target::Point(post + across * i as f32))),
                    );
                }
                if let Some(battery) = battery {
                    give(self, order(battery.id, OrderKind::Move(Target::Object(first.id))));
                }
            }
            x if x == second => {
                if let Some(portal) = portal {
                    let rally = Command::Production {
                        objects: vec![portal.id],
                        command: ProductionCommand::SetRally(Target::Object(first.id)),
                    };
                    give(self, rally);
                    let price = (portal.def().structure.as_ref())
                        .and_then(|s| s.production.as_ref())
                        .and_then(|p| p.recipes.iter().find(|r| r.kind == Talon))
                        .map(|r| r.cost);
                    let bank = sim.player(player).map_or(0, |p| p.crystals);
                    if let Some(price) = price
                        && bank >= price + RESERVE
                    {
                        let train = Command::Production {
                            objects: vec![portal.id],
                            command: ProductionCommand::Train(Talon),
                        };
                        if give(self, train) {
                            *self.paid.entry(player).or_default() += price;
                        }
                    }
                }
            }
            x if cycle % 2 == 1 && (4 * second..6 * second).contains(&x) && loaded && first.stasis.is_none() => {
                if let Some(battery) = battery {
                    give(self, cast_on(battery.id, OnUnitEffect::Stasis, first.id));
                }
            }
            x if x == 16 * second => {
                if let Some(enemy) = weakest {
                    for o in &carriers {
                        give(self, launch(o.id, Target::Object(enemy), false));
                    }
                }
            }
            x if x == 26 * second => {
                for o in &carriers {
                    give(self, launch(o.id, Target::Point(meet + across), false));
                }
            }
            x if x == 34 * second => {
                give(self, order(first.id, OrderKind::Move(Target::Point(meet))));
            }
            x if x == 34 * second + 1 => {
                let target = nearest.map_or(Target::Point(meet - across), Target::Object);
                give(self, launch(first.id, target, true));
            }
            _ => {}
        }
        if [0, 20 * second, 28 * second].contains(&t) && !talons.is_empty() {
            give(self, board(talons));
        }
        commands
    }

    /// After the step to `sim.tick()`: the extras spawned in it, by their spots, and what the fight did in it.
    pub(super) fn after(&mut self, sim: &Sim, tally: &mut Tally) {
        if sim.tick() < self.from {
            return;
        }
        tally.psion_taken += std::mem::take(&mut self.psion_taken);
        tally.psion_refused += std::mem::take(&mut self.psion_refused);
        tally.preservations += std::mem::take(&mut self.psion_preservations);
        tally.launches += std::mem::take(&mut self.launches);
        tally.launch_refused_empty += std::mem::take(&mut self.refused_empty);
        tally.launch_refused_stasis += std::mem::take(&mut self.refused_stasis);
        self.carriers_after(sim, tally);
        self.labs.after(sim, tally);
        self.grenades.after(sim, tally);
        for e in sim.events() {
            match *e {
                SimEvent::Spawned(id) => {
                    let Some(o) = sim.object(id) else { continue };
                    let Some(owner) = o.owner else { continue };
                    let found = (self.pending.iter()).position(|&(player, kind, pos)| {
                        player == owner
                            && kind == o.kind
                            && (kind == Shrine || is_structure(kind) || o.pos.distance(pos) < SU_PER_GU)
                    });
                    if let Some(i) = found {
                        self.pending.swap_remove(i);
                        if o.kind == Shrine {
                            self.shrines.insert(owner, id);
                        } else {
                            self.army.entry(owner).or_default().push(id);
                        }
                    }
                }
                SimEvent::Cast { ability, .. } => {
                    let i = match ability {
                        AreaAbility::Perseverance => 0,
                        AreaAbility::Empowerment => 1,
                        AreaAbility::Inspire => 2,
                        AreaAbility::Suppress => 3,
                        AreaAbility::Scan => 4,
                        AreaAbility::SonicGrenade => 5,
                        AreaAbility::EmpGrenade => 6,
                    };
                    tally.casts[i] += 1;
                }
                SimEvent::ShroudStarted { .. } => tally.shrouds += 1,
                SimEvent::Mirage { .. } => tally.mirages += 1,
                SimEvent::Disabled { .. } => tally.disables += 1,
                SimEvent::AnchorLaunched { .. } => tally.anchors += 1,
                SimEvent::PhaseShifted { .. } => tally.shifts += 1,
                SimEvent::Attacked { .. } => tally.attacks += 1,
                SimEvent::Died { .. } | SimEvent::Crushed { .. } => tally.deaths += 1,
                _ => {}
            }
        }
        if sim.tick() == self.from + 1 {
            assert_eq!(self.pending, [], "tick {}: spawns that didn't come", sim.tick());
            for &(player, faction, _) in &self.players {
                let army = self.army.get(&player).map_or(0, Vec::len);
                let wanted: usize = (EXTRAS.iter())
                    .filter(|&&(f, _)| f == faction)
                    .flat_map(|&(_, extras)| extras.iter().map(|&(_, n)| n))
                    .sum();
                assert_eq!(army, wanted, "player {}'s extras", player.0);
                if faction == Faction::Cults {
                    assert!(self.shrines.contains_key(&player), "player {}'s Shrine", player.0);
                }
            }
        }
    }
}

impl Fight {
    /// After the step to `sim.tick()`, the Carriers' arm's part ([`Fight::carriers`]), for every Carrier in the game:
    /// the units the extras' Star Portals produced and their Carriers took aboard join the army; the boardings, those
    /// of units produced in the step (delivered aboard by the rally); the Talons launched and thrown out, of them
    /// those Charged as the last step left them, and those overcharged now; and the launches at an enemy that ended,
    /// with passengers still aboard, as the enemy was lost (dead or out of its owner's sight), the Carrier given no
    /// order without Shift in the step and not in stasis.
    fn carriers_after(&mut self, sim: &Sim, tally: &mut Tally) {
        let produced: BTreeSet<ObjectId> = (sim.events().iter())
            .filter_map(|e| match *e {
                SimEvent::UnitProduced { unit, .. } => Some(unit),
                _ => None,
            })
            .collect();
        let leaving = |unit: ObjectId, tally: &mut Tally| {
            tally.left_charged += u32::from(self.charged.contains(&unit));
            let overcharged = sim.object(unit).is_some_and(|o| overcharge::raise(o) > 0.0);
            tally.left_overcharged += u32::from(overcharged);
        };
        for e in sim.events() {
            match *e {
                SimEvent::UnitProduced { producer, unit }
                | SimEvent::Boarded {
                    unit,
                    carrier: producer,
                } => {
                    if let SimEvent::Boarded { .. } = e
                        && sim.object(producer).is_some_and(|o| o.kind == Carrier)
                    {
                        tally.boardings += 1;
                        tally.delivered += u32::from(produced.contains(&unit));
                    }
                    let army = (self.army.values_mut()).find(|army| army.contains(&producer));
                    if let Some(army) = army
                        && !army.contains(&unit)
                    {
                        army.push(unit);
                    }
                }
                SimEvent::TalonLaunched { unit, .. } => {
                    tally.launched += 1;
                    leaving(unit, tally);
                }
                SimEvent::ThrownOut { unit, .. } => {
                    tally.thrown_out += 1;
                    leaving(unit, tally);
                }
                _ => {}
            }
        }
        for (carrier, enemy) in std::mem::take(&mut self.launching) {
            let Some(c) = sim.object(carrier) else { continue };
            let current = (c.orders.as_ref())
                .and_then(|orders| orders.current.as_ref())
                .map(|a| a.order.kind);
            if current == Some(OrderKind::LaunchTalons(Target::Object(enemy)))
                || self.ordered.contains(&carrier)
                || c.stasis.is_some()
                || sim.passengers(carrier).is_empty()
            {
                continue;
            }
            let seen = |e: &Object| c.owner.is_some_and(|owner| sim.vision().sees(owner, e));
            tally.launches_stopped += u32::from(!sim.object(enemy).is_some_and(seen));
        }
        let carriers: Vec<&Object> = sim.objects().filter(|o| o.kind == Carrier).collect();
        for c in &carriers {
            let current = (c.orders.as_ref())
                .and_then(|orders| orders.current.as_ref())
                .map(|a| a.order.kind);
            if let Some(OrderKind::LaunchTalons(Target::Object(enemy))) = current {
                self.launching.insert(c.id, enemy);
            }
        }
        self.charged = (carriers.iter())
            .flat_map(|c| sim.passengers(c.id))
            .filter(|held| held.charge.is_charged())
            .map(|held| held.object.id)
            .collect();
    }
}

/// A player's home: their first structure, by id. `None` if they own none.
fn home(sim: &Sim, player: PlayerId) -> Option<Vec2> {
    let structures = (sim.objects()).filter(|o| o.owner == Some(player) && o.def().structure.is_some());
    structures.map(|o| o.pos).next()
}

/// Whether `o` is a unit of an enemy of `player`'s (another player's).
fn enemy_unit(o: &Object, player: PlayerId) -> bool {
    o.owner.is_some_and(|owner| owner != player) && o.def().unit.is_some()
}

/// The enemy unit nearest `at` within `range`, if any.
fn nearest_enemy(sim: &Sim, player: PlayerId, at: Vec2, range: f32) -> Option<ObjectId> {
    let enemies = (sim.objects()).filter(|o| enemy_unit(o, player) && o.pos.distance(at) <= range);
    enemies
        .min_by(|a, b| (a.pos.distance_squared(at)).total_cmp(&b.pos.distance_squared(at)))
        .map(|o| o.id)
}

/// The map corner the seed picked: 0 the north-west, 1 the north-east, 2 the south-west, 3 the south-east, a tile in.
fn corner(sim: &Sim, pick: u32) -> Vec2 {
    let size = Vec2::new(sim.map().width() as f32, sim.map().height() as f32) * SU_PER_GU;
    let x = if pick.is_multiple_of(2) {
        SU_PER_GU
    } else {
        size.x - SU_PER_GU
    };
    let y = if pick < 2 { SU_PER_GU } else { size.y - SU_PER_GU };
    Vec2::new(x, y)
}

/// A debug spawn of `kind` for `owner` at `at`.
fn spawn(kind: ObjectKind, owner: PlayerId, at: SpawnAt) -> Command {
    Command::Debug(DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at,
        orientation: Default::default(),
    })
}

/// Where `kind` spawns for a lattice point `p`: a structure on the tile it is in (its centre then differs from `p`),
/// a unit at the point.
fn at(kind: ObjectKind, p: Vec2) -> SpawnAt {
    match kind {
        k if is_structure(k) => SpawnAt::Tile(TilePos::containing(p)),
        _ => SpawnAt::Point(p),
    }
}

/// Whether `kind` is one of the extras that is a structure: it spawns on a tile, before the units.
fn is_structure(kind: ObjectKind) -> bool {
    matches!(
        kind,
        Skysling
            | StarPortal
            | NavigationSpire
            | FusionCore
            | StructuralAnalyzer
            | ExophysicsEngine
            | PsionicAmplifier
            | RelayArray
            | Arsenal
            | CareerCampus
            | AdvancedMechanics
            | PropulsionLabs
            | Temple
            | Gunworks
            | GreasePit
            | ScrapHangar
            | Vault
            | OpticsLab
            | ChemicalPlant
            | NullChamber
            | Forge
            | OrbitalCommand
            | VehicleAssembly
            | AerospaceAssembly
            | SupplyTower
            | IndustrialPowerplant
            | Generator
    )
}

/// An order to one unit, not queued.
fn order(unit: ObjectId, kind: OrderKind) -> Command {
    Command::Order {
        units: vec![unit],
        kind,
        queue: false,
    }
}

/// An order to one unit, queued behind its others.
fn queued(unit: ObjectId, kind: OrderKind) -> Command {
    Command::Order {
        units: vec![unit],
        kind,
        queue: true,
    }
}

/// A cast of `ability` by `caster` at `at`.
fn cast(caster: ObjectId, ability: AreaAbility, at: Vec2) -> Command {
    Command::Cast {
        casters: vec![caster],
        ability,
        at,
    }
}

/// `caster`'s Mirage (`Ability::Mirage`).
fn mirage(caster: ObjectId) -> Command {
    Command::Ability {
        units: vec![caster],
        ability: Ability::Mirage,
    }
}

/// `units`' `ability`.
fn ability(unit: ObjectId, ability: Ability) -> Command {
    Command::Ability {
        units: vec![unit],
        ability,
    }
}

/// `caster`'s spell `spell` on `target`.
fn cast_on(caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> Command {
    ability(caster, Ability::CastOn { spell, target })
}

/// Where `player`'s Shrine spawns: the first origin the gate takes, nearest their home first, within the extras'
/// reach, whose four diagonal neighbours it takes too, so that a tile all round it is clear.
fn shrine_site(sim: &Sim, player: PlayerId, home: Vec2) -> Option<TilePos> {
    let centre = TilePos::containing(home);
    let span = REACH * 2;
    let mut origins: Vec<TilePos> = ((-span..=span).flat_map(|j| (-span..=span).map(move |i| (i, j))))
        .map(|(i, j)| TilePos::new(centre.x + i, centre.y + j))
        .collect();
    origins.sort_by(|a, b| {
        let d = |t: &TilePos| t.center().distance_squared(home);
        d(a).total_cmp(&d(b)).then((a.y, a.x).cmp(&(b.y, b.x)))
    });
    let takes = |origin: TilePos| {
        let c = PlayerCommand {
            player,
            command: spawn(Shrine, player, SpawnAt::Tile(origin)),
        };
        sim.validate(&c).is_ok()
    };
    origins.into_iter().find(|&origin| {
        takes(origin)
            && [(-1, -1), (1, 1), (-1, 1), (1, -1)]
                .iter()
                .all(|&(dx, dy)| takes(TilePos::new(origin.x + dx, origin.y + dy)))
    })
}

/// The spots `player`'s extras spawn at (their faction's [`EXTRAS`], in order): points of a lattice of [`STEP`]
/// round their `home`, at least [`CLEAR`] from it, nearest `toward` first, each the first the gate takes for its kind,
/// and none within a step of another (structures, two). One that finds no spot there takes one further out, as far
/// again on their side of `toward`, nearest `home` first (the Navigation Spires, round a home with little flat ground).
fn spots(
    sim: &Sim,
    player: PlayerId,
    home: Vec2,
    toward: Vec2,
    structures: bool,
    avoid: Option<Vec2>,
) -> Vec<(ObjectKind, Vec2)> {
    let Some(faction) = sim.player(player).map(|p| p.faction) else {
        return Vec::new();
    };
    let kinds = (EXTRAS.iter())
        .filter(|&&(f, _)| f == faction)
        .flat_map(|&(_, extras)| extras.iter().flat_map(|&(kind, n)| std::iter::repeat_n(kind, n)))
        .filter(|&kind| is_structure(kind) == structures);
    let ring = |reach: i32, within: i32| -> Vec<Vec2> {
        ((-reach..=reach).flat_map(|j| (-reach..=reach).map(move |i| (i, j))))
            .filter(|&(i, j)| i.abs().max(j.abs()) > within)
            .map(|(i, j)| home + Vec2::new(i as f32, j as f32) * STEP)
            .filter(|p| p.distance(home) >= CLEAR && sim.map().contains_point(*p))
            .collect()
    };
    let mut lattice = ring(REACH, -1);
    lattice.sort_by(|a, b| (a.distance_squared(toward)).total_cmp(&b.distance_squared(toward)));
    // Further out, only on their own side of the meeting point, clear of where the enemy's extras spawn in the same tick.
    let theirs = 2.0 * toward - home;
    let mut outer = ring(2 * REACH, REACH);
    outer.retain(|p| p.distance(home) + 2.0 * STEP < p.distance(theirs));
    outer.sort_by(|a, b| (a.distance_squared(home)).total_cmp(&b.distance_squared(home)));
    let mut taken: Vec<(ObjectKind, Vec2)> = Vec::new();
    for kind in kinds {
        // A structure's footprint is a tile or more across: it keeps a further step from the others, which spawn in
        // the same tick, each checked as the game stands before it.
        let gap = if structures { 2.0 * STEP } else { STEP };
        let fits = |p: Vec2| {
            let c = PlayerCommand {
                player,
                command: spawn(kind, player, at(kind, p)),
            };
            sim.validate(&c).is_ok()
        };
        let free = |points: &[Vec2]| {
            (points.iter().copied()).find(|&p| {
                taken.iter().all(|&(_, q)| q.distance(p) >= gap)
                    && avoid.is_none_or(|a| a.distance(p) >= 3.0 * STEP)
                    && fits(p)
            })
        };
        let free = free(&lattice).or_else(|| free(&outer));
        if let Some(p) = free {
            taken.push((kind, p));
        }
    }
    taken
}
