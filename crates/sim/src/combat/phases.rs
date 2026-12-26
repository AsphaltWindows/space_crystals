//! A unit's attack sequence, one tick at a time — `systems/combat.md > AttackPhase`. A structure that attacks runs the
//! same sequence: it fires in any direction. So does a unit that attacks from its turret (`super::turret`), at its
//! LockedTarget, which its turret turns toward before the phases run; at a target within its arc. Aiming at an object
//! lasts until the unit's line of fire, its turret's or its base's, meets the target's shape within Range and beyond
//! MinRange (`systems/combat.md > Range Measurement`, Firing), and a unit aiming with its base turns toward the
//! target's centre through the whole sequence (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`
//! 2, Aiming).
//!
//! The tick's time goes to the first phase that hasn't run its full duration yet. A phase that has run it ends at
//! once, with its effect, and the next one begins, so each phase lasts exactly its duration in ticks, zero included.
//! A sequence that starts in tick `t` aims in ticks `t .. t + Aim`, and its hit lands at the end of tick
//! `t + Aim + Firing − 1`, the last tick of Firing (tick `t` if both are 0). A new sequence starts at most once per
//! tick, in the tick after the last one's Reloading ends, so a cycle takes Aim + Firing + Cooldown + Reload ticks.
//!
//! A multi-hit attack (`systems/mechanics/multi_hit_attacks.md`, [`AttackAttrs::hit_count`]) delivers HitCount times in
//! one Firing: at its end, as a single hit does, and HitInterval ticks apart before it, each tick a Firing's elapsed
//! count reaches one ([`delivers_early`]). Each delivery is what the end of Firing does for its AttackType ([`deliver`]),
//! but for its ammo round and its surge's charge, which the cycle spends once, with its first delivery
//! ([`opens_cycle`]).
//!
//! A DoublyDisjointed attack (`systems/combat.md > DoublyDisjointed`) aims at an object or at a location
//! ([`AttackState::location`]), and locks the location at the end of Aiming: where its target stands then, or the
//! location aimed at. At the end of its Firing it launches a projectile there (`super::projectiles`), which lands where
//! it was locked, whatever the target did since. A location stays engaged after the launch, so its sequences follow one
//! another as an attack on a target that never dies does: an Attack Ground keeps firing until another order.
//!
//! A TailDisjointed attack aims, locks and stays engaged at a location the same way, with no projectile ([`strike`]). A
//! target that has left the spot by then is missed, and whatever stands there is hit in its place, whoever owns it.
//!
//! A HeadDisjointed attack (`systems/combat.md > HeadDisjointed`: the Rocketman's locked missile,
//! `factions/gdo/units/rocketman.md > Target Lock`) aims at its target as a FullyConnected one does, and at the end of
//! its Firing launches a projectile that homes in on it (`super::projectiles::Homing`), instead of hitting it there and
//! then.
//!
//! A suppressed unit holds its fire: its shooter starts no sequence, and an aim under way is cancelled, as a new
//! command cancels one, while a Firing, a Cooldown and a Reloading under way run on to their ends.
//!
//! A FullyConnected area attack aims at its target as a melee attack does, and at the end of its Firing blasts the
//! circle round its attacker (`effects::strike`, by `super::area`'s rule: every object of its TargetDomain in the
//! circle, whoever owns it), whatever became of its target. A tethered unit's attack spends it then: it leaves with the
//! tick's dead.
//!
//! A consumer structure's tick at low Power is a share of one: its phase takes a tick only once the shares banked make
//! one.

use glam::Vec2;

use super::damage::{Hit, Origins, falloff_damage};
use super::power;
use super::projectiles::Projectile;
use super::ramp::{self, Holding};
use super::targeting::{TargetView, Targets, can_target_ground, domain_allows, fires_along, reaches, reaches_point};
use super::turret::{self, Source, TurretState};
use super::weapons::{Threat, Weapons};
use super::{AttackPhase, AttackState};
use crate::defs::{AttackAttrs, AttackType, TargetType};
use crate::economy::RATIO_ONE;
use crate::elevation::Elevation;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::math;
use crate::movement;
use crate::object::Object;
use crate::shape::Shape;
use crate::suppress;
use crate::surge::{self, Surge};
use crate::units::Tick;
use crate::vision::PlayerVision;

mod effects;

use crate::ruleset::rules;
use effects::{fire, launch, strike};

/// What one tick of attack sequences puts out (`super::step`): the hits of single-target attacks, for the tick's list,
/// and the projectiles launched, for the store; where each attack with hits leaves from, while there is a cloud
/// (`super::damage::Origins`); the units their attack spent, in the order they attacked.
pub(super) struct Volley {
    pub tick: Tick,
    pub hits: Vec<Hit>,
    pub origins: Origins,
    pub launched: Vec<Projectile>,
    /// The units whose attack was their end ([`Shooter::spent_by_attack`]): the drones that exploded, which
    /// leave with the tick's dead (`super::step`).
    pub spent: Vec<ObjectId>,
    /// The aircraft that fired a round of their ammo ([`Shooter::spends_rounds`]), once per attack cycle, in the
    /// order they fired: `super::step` spends them (`crate::aircraft::spend`).
    pub rounds: Vec<ObjectId>,
    /// The surges fired ([`Shooter::surge`]), each with the charge it used, once per attack cycle, in the order they
    /// fired: `super::step` spends them from their pools (`crate::surge::spend`).
    pub surges: Vec<(ObjectId, u32)>,
    /// The units whose attack went from Aiming to Firing, in the order they did: `super::step` ends their Refract
    /// (`crate::refract`).
    pub fired: Vec<ObjectId>,
}

impl Volley {
    /// `origins`: whether to keep where the attacks leave from (`super::damage::Origins::new`).
    pub(super) fn new(tick: Tick, origins: bool) -> Self {
        Self {
            tick,
            hits: Vec::new(),
            origins: Origins::new(origins),
            launched: Vec::new(),
            spent: Vec::new(),
            rounds: Vec::new(),
            surges: Vec::new(),
            fired: Vec::new(),
        }
    }
}

/// The attacking unit, or structure, as its sequence needs it.
pub(super) struct Shooter<'a> {
    pub id: ObjectId,
    /// Its owner, whom a projectile it launches remembers (`super::projectiles`).
    owner: Option<PlayerId>,
    pub pos: Vec2,
    /// Its shape: Range is measured from its edge (`systems/combat.md > Range Measurement`), a structure's footprint.
    shape: Shape,
    elevation: Elevation,
    /// For the ground's elevation at a location it aims at.
    map: &'a Map,
    pub attrs: &'a AttackAttrs,
    /// The domains all its weapons hit (`super::Weapons::threat`): its weapon's, or a unit's two
    /// ([`Shooter::holding`]). A target in one of them stays engaged while the other weapon is in hand.
    held: Threat,
    /// One of its weapons can target the ground (`super::Weapons::targets_ground`): a location stays engaged.
    ground: bool,
    /// (G) What is left of its TurnRate this tick (`systems/combat.md > LocomotionOrientationConstraints`), radians:
    /// one budget per tick, of which phase 5d may have spent some (`movement::Turns`). `f32::INFINITY` for the
    /// movement models whose turn rate depends on speed, and for a structure.
    turn_left: f32,
    /// Where its attack comes from: its base, its turret, or a structure's, which fires in any direction ([`Source`]).
    source: Source,
    /// Its owner's vision as of the end of the last tick; `None` for a unit without an owner, which sees nothing.
    sight: Option<&'a PlayerVision>,
    /// It is a unit firing from inside a building (`super::occupants`): its shots leave from the footprint's
    /// edge ([`Shooter::muzzle`]).
    inside: bool,
    /// It holds its fire, suppressed (`crate::suppress::holds_fire`): it starts no sequence ([`run`]).
    holds_fire: bool,
    /// Its attack is its end (`UnitDef::tether`: the operator's drone, `crate::tether`): the end of its Firing spends
    /// it ([`Volley::spent`]).
    spent_by_attack: bool,
    /// Each attack cycle it fires or launches spends a round of its ammo ([`Volley::rounds`]): an aircraft that
    /// rearms at an Airfield (`Object::aircraft`, `crate::aircraft`).
    spends_rounds: bool,
    /// Its share of each tick, in `RATIO_ONE`s (`super::power`): a whole one but for a consumer's weapon at low
    /// Power.
    pub(super) speed: u32,
    /// The surge its attack would fire now, for an attack with surges (`AttackAttrs::surge`, `crate::surge`): what it
    /// uses of its energy pool and deals.
    surge: Option<Surge>,
    /// An armed Prism relaying units, each with the charge its share of a surge uses (`crate::relay::Feed`): each
    /// surge it fires spends theirs ([`Volley::surges`]). Empty for every other shooter.
    feeds: &'a [(ObjectId, u32)],
    /// The Blight its missile carries, if its payload is Blight (`crate::blight::loaded`): fixed in the projectile it
    /// launches. `None` for every other shooter.
    blight: Option<crate::defs::BlightDef>,
}

impl<'a> Shooter<'a> {
    /// The object `o`, attacking with `attrs` (`super::weapon`), its owner's vision `sight`, after phase 5d turned it
    /// by `turned` this tick, holding its fire while it is suppressed (`crate::suppress`).
    pub(super) fn new(
        map: &'a Map,
        o: &Object,
        attrs: &'a AttackAttrs,
        sight: Option<&'a PlayerVision>,
        turned: f32,
    ) -> Self {
        let unit = o.def().unit.as_ref();
        Self {
            id: o.id,
            owner: o.owner,
            // Where it counts as being (`Object::map_pos`): a Glider past the map's edge fires from the
            // nearest edge tile, as it is attacked there.
            pos: o.map_pos(map),
            // A unit's silhouette where it stands, a structure's footprint (`Shape::of`).
            shape: Shape::on_map(o, map),
            elevation: Elevation::of_object(map, o),
            map,
            attrs,
            held: Threat::of(attrs.target_domain),
            ground: can_target_ground(attrs.attack_type),
            turn_left: unit.map_or(f32::INFINITY, |unit| movement::turn_rate(&unit.movement) - turned),
            source: Source::of(unit),
            sight,
            inside: false,
            holds_fire: suppress::holds_fire(o),
            spent_by_attack: unit.is_some_and(|unit| unit.tether.is_some()),
            spends_rounds: o.aircraft.is_some(),
            speed: RATIO_ONE,
            surge: attrs.surge.map(|def| surge::next(o, &def, attrs.damage)),
            feeds: &[],
            blight: crate::blight::loaded(o),
        }
    }

    /// Unit `id`, held inside `building`, firing from it with `attrs`: `building`'s footprint and elevation, its owner
    /// and its owner's vision `sight`, firing in any direction as a structure does. Its hits and its events name the
    /// unit.
    pub(super) fn occupant(
        map: &'a Map,
        building: &Object,
        id: ObjectId,
        attrs: &'a AttackAttrs,
        sight: Option<&'a PlayerVision>,
    ) -> Self {
        Self {
            id,
            owner: building.owner,
            pos: building.pos,
            shape: Shape::of(building),
            elevation: Elevation::of_object(map, building),
            map,
            attrs,
            held: Threat::of(attrs.target_domain),
            ground: can_target_ground(attrs.attack_type),
            turn_left: f32::INFINITY,
            source: Source::Structure,
            sight,
            inside: true,
            holds_fire: false,
            spent_by_attack: false,
            spends_rounds: false,
            speed: RATIO_ONE,
            // No unit whose attack has surges goes into a building: a hit from inside deals the attack's Damage.
            surge: None,
            feeds: &[],
            blight: None,
        }
    }

    /// The shot it fired or launched spends a round of its ammo, if it has ammo ([`Shooter::spends_rounds`]).
    fn spend_round(&self, volley: &mut Volley) {
        if self.spends_rounds {
            volley.rounds.push(self.id);
        }
    }

    /// The damage of its single-target hit on `t`: its surge's ([`Shooter::surge`]), else its attack's Damage, or with
    /// a falloff its damage by distance across its distance to `t` now, as the hit is delivered ([`falloff_damage`]),
    /// point-blank up to its own extent along the line from its centre to `t`'s point nearest it
    /// ([`Shape::extent_toward`]): the full damage exactly where that point lies within its Silhouette, touching it or
    /// inside it. Each delivery of a multi-hit attack is a hit of its own, with its own distance, so a bonus to it
    /// applies once per damage instance (`systems/mechanics/multi_hit_attacks.md`), after the falloff and before armour
    /// (`systems/mechanics/damage_by_distance.md`).
    pub(super) fn damage(&self, t: &TargetView) -> f32 {
        match (self.surge, self.attrs.falloff) {
            (Some(surge), _) => surge.damage,
            (None, None) => self.attrs.damage,
            (None, Some(falloff)) => {
                let point_blank = self.shape.extent_toward(t.shape.nearest_point(self.shape.centre()));
                falloff_damage(self.attrs, falloff, point_blank, self.distance(t))
            }
        }
    }

    /// A unit holding the two weapons `held` (`super::Weapons::two_held`), its sequence's with `attrs`: a target or a
    /// location its other weapon takes stays engaged while a Firing or a Cooldown ends before the switch
    /// (`super::take_weapon`).
    pub(super) fn holding(self, held: Weapons) -> Self {
        Self {
            held: held.threat(),
            ground: held.targets_ground(),
            ..self
        }
    }

    /// Whether one of its weapons can attack `t` at all (another object, in a domain one of them hits): what keeps a
    /// target engaged, and a turret's lock, as [`Shooter::can_target`] does for the weapon in hand.
    pub(super) fn may_hold(&self, t: &TargetView) -> bool {
        t.id != self.id && self.held.hits(t.domain)
    }

    /// The same shooter, an armed Prism fed by `feed` (`crate::relay`): its surge deals the sum of its relaying
    /// units and spends the charge of each.
    pub(super) fn relayed(self, feed: &'a crate::relay::Feed) -> Self {
        Self {
            surge: Some(Surge {
                used: 0,
                damage: feed.damage,
            }),
            feeds: &feed.used,
            ..self
        }
    }

    /// Its surge, fired: the charge it used, for `super::step` to spend ([`Volley::surges`]).
    fn spend_surge(&self, volley: &mut Volley) {
        if !self.feeds.is_empty() {
            volley.surges.extend_from_slice(self.feeds);
            return;
        }
        if let Some(surge) = self.surge {
            volley.surges.push((self.id, surge.used));
        }
    }

    /// The same shooter, holding its fire if `holds`: a unit inside a building that is suppressed
    /// (`crate::suppress::holds_fire`, `super::occupants`).
    pub(super) fn holding_fire(self, holds: bool) -> Self {
        Self {
            holds_fire: holds,
            ..self
        }
    }

    /// Where its shot at the point `at` leaves from: its centre (`Shooter::pos`), the Laser Turret's too; for a unit
    /// firing from inside a building, the point of the footprint's edge nearest `at`. Its drawn path starts there
    /// (`SimEvent::Attacked::from`), a projectile's flight too, and the side of a target with directional armour it
    /// hits is the one facing it.
    pub(super) fn muzzle(&self, at: Vec2) -> Vec2 {
        if self.inside {
            let (lo, hi) = self.shape.bounds();
            at.clamp(lo, hi)
        } else {
            self.pos
        }
    }

    /// Its owner, if it has one.
    pub(super) fn owner(&self) -> Option<PlayerId> {
        self.owner
    }

    /// Whether `t` is within its Range and beyond its MinRange, and its owner sees it (`systems/combat.md >
    /// ValidTarget` 2): what a structure's own pick asks of a target (`super::structures`).
    pub(super) fn sees_in_range(&self, t: &TargetView) -> bool {
        self.can_target(t) && self.sees(t) && self.reaches(t)
    }

    /// How far `t` is from it, as its Range measures (`super::range_distance`).
    pub(super) fn distance(&self, t: &TargetView) -> f32 {
        super::range_distance(self.attrs, &self.shape, &t.shape)
    }

    /// Whether its attack can target `t` at all: not itself, and in a domain its TargetDomain allows
    /// (`systems/combat.md > ValidTarget` 3).
    pub(super) fn can_target(&self, t: &TargetView) -> bool {
        t.id != self.id && domain_allows(self.attrs.target_domain, t.domain)
    }

    /// Whether its attack locks a location at the end of Aiming, where its effect lands, and may aim at
    /// a location: a DoublyDisjointed one, which launches a projectile there, and a TailDisjointed one, which strikes
    /// there at the end of Firing (module docs). They are the attacks that can target the ground
    /// (`super::can_target_ground`).
    fn locks(&self) -> bool {
        matches!(
            self.attrs.attack_type,
            AttackType::DoublyDisjointed | AttackType::TailDisjointed
        )
    }

    /// Whether its attack launches a projectile that homes in on its target at the end of its Firing, a
    /// HeadDisjointed one (module docs), instead of hitting it there and then.
    fn homes(&self) -> bool {
        matches!(self.attrs.attack_type, AttackType::HeadDisjointed)
    }

    /// Whether its attack bursts round it at the end of its Firing (module docs): a FullyConnected area attack, the
    /// operator's drone's explosion, a blast centred on the attacker.
    fn bursts(&self) -> bool {
        matches!(self.attrs.attack_type, AttackType::FullyConnected(_))
            && matches!(self.attrs.target_type, TargetType::AoE { .. })
    }

    /// `systems/combat.md > ValidTarget` 2: whether its owner sees `t` (`PlayerVision::object_box_state`: `t` isn't
    /// hidden from the owner, and a tile it covers is Visible, or it is revealed to the owner). Phase 5e reads the
    /// vision phase 5f left at the end of the last tick (`docs/movement.md > 4`).
    pub(super) fn sees(&self, t: &TargetView) -> bool {
        let (lo, hi) = t.shape.bounds();
        self.sight.is_some_and(|v| v.sees_object_box(t.id, lo, hi, t.hiding))
    }

    /// Whether `t` is within its Range and beyond its MinRange from where it stands.
    pub(super) fn reaches(&self, t: &TargetView) -> bool {
        reaches(self.attrs, &self.shape, self.elevation, &t.shape, t.elevation)
    }

    /// Whether the location `at` is within its Range and beyond its MinRange from where it stands.
    fn reaches_point(&self, at: Vec2) -> bool {
        reaches_point(
            self.attrs,
            &self.shape,
            self.elevation,
            at,
            Elevation::ground(self.map, at),
        )
    }

    /// The direction to `at`, or `None` if it is right here.
    fn bearing(&self, at: Vec2) -> Option<f32> {
        let to = at - self.pos;
        (to != Vec2::ZERO).then(|| math::wrap_angle(math::vector_angle(to)))
    }

    /// Whether a unit facing `facing` faces `aim`, its target's shape or a location (`Shape::point`): its turret in
    /// `turret`, on that base (`super::turret::aim_facing`), any part of it (`super::turret::aimed`); its base, its
    /// centre (`Combat::facing_tolerance`). A structure always does.
    fn faces(&self, facing: f32, turret: Option<TurretState>, aim: &Shape) -> bool {
        match self.source {
            Source::Base => self
                .bearing(aim.centre())
                .is_none_or(|wanted| math::wrap_angle(wanted - facing).abs() <= rules().tuning.combat.facing_tolerance),
            Source::Turret(attrs) => turret::aimed(&attrs, facing, turret::aim_facing(turret, facing), self.pos, aim),
            Source::Structure => true,
        }
    }

    /// The direction of its line of fire on its base facing `facing`, radians (`systems/controls/command_behaviors.md >
    /// AttackingObject > Algorithm` 2, Aiming): its turret's, in `turret` (`super::turret::aim_facing`; a TurnAngle of
    /// 0 keeps it centred, along the hull), else its base's own. `None` for a structure, or a unit inside one, which
    /// faces its target at once and so fires along the line to its centre.
    fn line_of_fire(&self, facing: f32, turret: Option<TurretState>) -> Option<f32> {
        match self.source {
            Source::Base => Some(facing),
            Source::Turret(_) => Some(turret::aim_facing(turret, facing)),
            Source::Structure => None,
        }
    }

    /// `systems/combat.md > Range Measurement`, Firing: whether it may fire at `t` now, its base facing `facing`, its
    /// turret in `turret`: its line of fire ([`Shooter::line_of_fire`]) meets `t`'s shape within Range and beyond
    /// MinRange (`super::targeting::fires_along`). A structure's whenever `t` is in range.
    pub(super) fn fires_at(&self, facing: f32, turret: Option<TurretState>, t: &TargetView) -> bool {
        match self.line_of_fire(facing, turret) {
            Some(aim) => fires_along(self.attrs, &self.shape, self.elevation, aim, &t.shape, t.elevation),
            None => self.reaches(t),
        }
    }

    /// Whether any part of `aim`, its target's shape or a location (`Shape::point`), is within its turret's arc, on
    /// its base facing `facing` (`super::turret::in_arc`); always for an attack from its base or a structure's.
    pub(super) fn in_arc(&self, facing: f32, aim: &Shape) -> bool {
        match self.source {
            Source::Turret(attrs) => turret::in_arc(&attrs, facing, self.pos, aim),
            Source::Base | Source::Structure => true,
        }
    }

    /// The object its sequence aims at: its turret's LockedTarget (`super::turret`), else what its behaviour
    /// engages.
    pub(super) fn aimed(&self, state: &AttackState) -> Option<ObjectId> {
        match self.source {
            Source::Turret(_) => state.locked(),
            Source::Base | Source::Structure => state.target,
        }
    }

    /// `systems/combat.md > Aiming`: the unit turns towards the point `at`, at most its TurnRate this tick
    /// (`systems/combat.md > LocomotionOrientationConstraints[TurnRateMovement]`, `Stationary + Turning`), landing
    /// exactly on the direction once within it. (G) The TurnRate is one budget per tick: the aim has what phase 5d left
    /// of it ([`Shooter::turn_left`]), and it turns a unit at most once per tick.
    pub(super) fn turn_toward(&self, facing: &mut f32, at: Vec2) {
        let Some(wanted) = self.bearing(at).filter(|_| self.source == Source::Base) else {
            return;
        };
        // TODO(movement models): only TurnRateMovement has a fixed rate; the others turn at once.
        math::turn_toward(facing, wanted, self.turn_left);
    }
}

/// The duration of `phase`, ticks (`systems/combat.md > AttackAttributes`).
fn duration(attrs: &AttackAttrs, phase: AttackPhase) -> u32 {
    match phase {
        AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. } => attrs.aim_ticks,
        AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. } => attrs.firing_ticks,
        AttackPhase::Cooldown => attrs.cooldown_ticks,
        AttackPhase::Reloading => attrs.reload_ticks,
    }
}

/// One tick of a unit's attack sequence (module docs): drop a target it can't attack, start a sequence if the
/// weapon is ready and the target in range, then spend the tick in the current phase, ending the phases that have
/// run their course. `facing` is the unit's; hits and projectiles go to `volley`. A shooter that holds its
/// fire (`crate::suppress`) starts none, and cancels an aim under way.
pub(super) fn run(
    state: &mut AttackState,
    facing: &mut f32,
    shooter: &Shooter,
    targets: &Targets,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) {
    // A target this unit can't attack at all (gone, itself, or in a domain its attack can't reach) is dropped, and the
    // order that engaged it completes (`orders::update`). One its owner doesn't see stays engaged here: what to do
    // about it is the behaviour's.
    if let Some(target) = state.target
        && !targets.get(target).is_some_and(|t| shooter.may_hold(t))
    {
        state.engage(None);
    }
    // So is a location, for an attack that doesn't aim at one (module docs): the gate gives an Attack Ground
    // only to attacks that can target the ground, but a weapon may change under an order.
    if state.location.is_some() && !shooter.ground {
        state.engage(None);
    }
    // A turret turns first, by its own TurnRate (`super::turret::step`); the base turned in phase 5d.
    if let Source::Turret(attrs) = &shooter.source {
        turret::step(state, attrs, *facing, shooter, targets);
    }
    // A damage ramp under way ends once the attack leaves its target (`super::ramp`): one test while none is.
    ramp::check(state, *facing, shooter, targets);
    // A unit that holds its fire, suppressed, starts no sequence, and an aim under way is cancelled; a shot, a
    // cooldown or a reload under way runs on to its end (`crate::suppress`: **Placeholder (not in the design)**). It
    // keeps what it engages.
    if shooter.holds_fire
        && matches!(
            state.phase,
            Some(AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. })
        )
    {
        state.cancel();
    }
    // `systems/controls/command_behaviors.md > AttackingObject` 3: a sequence begins once the target is in range (and
    // within a turret's arc) and no sequence runs, and only at a target the unit's owner sees (`systems/combat.md >
    // ValidTarget` 2). `systems/controls/command_behaviors.md > AttackingLocation`: the same at a location in range,
    // which no one needs to see.
    if state.phase.is_none() && !shooter.holds_fire {
        if let Some(target) = shooter.aimed(state)
            && targets
                .get(target)
                .is_some_and(|t| shooter.sees(t) && shooter.reaches(t) && shooter.in_arc(*facing, &t.shape))
        {
            state.phase = Some(AttackPhase::Aiming { target });
            state.elapsed = 0;
        } else if let Some(at) = state.location
            && shooter.reaches_point(at)
            && shooter.in_arc(*facing, &Shape::point(at))
        {
            state.phase = Some(AttackPhase::AimingAt { at });
            state.elapsed = 0;
        }
    }
    // A unit aiming with its base keeps turning toward its target's centre through the whole sequence, while the target
    // is in range and seen (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming); in Aiming
    // it turns below, so that it turns once a tick. A base whose turn depends on its speed (a Glider's, flying its
    // strafing runs) turns by its movement alone outside Aiming.
    if matches!(
        state.phase,
        Some(AttackPhase::Firing { .. } | AttackPhase::Cooldown | AttackPhase::Reloading)
    ) && shooter.turn_left.is_finite()
        && let Some(t) = (shooter.aimed(state))
            .and_then(|target| targets.get(target))
            .filter(|t| shooter.sees(t) && shooter.reaches(t))
    {
        shooter.turn_toward(facing, t.shape.centre());
    }
    let mut tick_left = true;
    while let Some(phase) = state.phase {
        let (aimed_at, ready) = match phase {
            // `systems/combat.md > Aiming`: the target must stay valid throughout (`systems/combat.md > ValidTarget`:
            // seen by the owner too) and in range, or the sequence is cancelled; the unit keeps turning to face it. A
            // different command already cancelled it (`AttackState::engage`).
            AttackPhase::Aiming { target } => {
                let valid = targets.get(target).filter(|t| {
                    shooter.aimed(state) == Some(target)
                        && shooter.can_target(t)
                        && shooter.sees(t)
                        && shooter.reaches(t)
                        && shooter.in_arc(*facing, &t.shape)
                });
                let Some(t) = valid else {
                    state.cancel();
                    break;
                };
                (Some(t.shape), shooter.fires_at(*facing, state.turret, t))
            }
            // The same at a location: still the one engaged, and in range.
            AttackPhase::AimingAt { at } => {
                let aim = Shape::point(at);
                if state.location != Some(at) || !shooter.reaches_point(at) || !shooter.in_arc(*facing, &aim) {
                    state.cancel();
                    break;
                }
                (Some(aim), shooter.faces(*facing, state.turret, &aim))
            }
            AttackPhase::Firing { .. }
            | AttackPhase::FiringAt { .. }
            | AttackPhase::Cooldown
            | AttackPhase::Reloading => (None, true),
        };
        // Aiming also lasts until the unit may fire (a placeholder reading: the design gives Aiming a duration and a
        // turn, and doesn't say which wins): at an object, until its line of fire meets the target's shape within Range
        // and beyond MinRange (`systems/combat.md > Range Measurement`, Firing), wherever on the shape; at a location,
        // until it faces it.
        let over = state.elapsed >= duration(shooter.attrs, phase) && ready;
        if over {
            let mut holding = Holding { ramp: &mut state.ramp };
            let aimed_at = aimed_at.map(|aim| aim.centre());
            state.phase = end(phase, aimed_at, shooter, targets, &mut holding, volley, events);
            state.elapsed = 0;
            if aimed_at.is_some() {
                volley.fired.push(shooter.id);
            }
            continue;
        }
        // At low Power, only once the shares banked make a tick (`super::power`).
        if !tick_left || !power::spend(&mut state.power_carry, shooter.speed) {
            break;
        }
        if let Some(at) = aimed_at {
            shooter.turn_toward(facing, at.centre());
        }
        state.elapsed = state.elapsed.saturating_add(1);
        tick_left = false;
        if delivers_early(shooter.attrs, phase, state.elapsed) {
            let opens = opens_cycle(shooter.attrs, shooter.attrs.firing_ticks - state.elapsed);
            let mut holding = Holding { ramp: &mut state.ramp };
            deliver(phase, opens, shooter, targets, &mut holding, volley, events);
        }
    }
    // A sequence over keeps no share of a tick: the next starts with none.
    if state.phase.is_none() {
        state.power_carry = 0;
    }
}

/// Whether `phase`, `elapsed` ticks in, is a multi-hit attack's Firing at one of its deliveries before the last
/// (`systems/mechanics/multi_hit_attacks.md`): they come HitInterval ticks apart, back from the last, which is
/// [`end`]'s. Read off the Firing's own clock, so a sequence keeps no more state than a single hit's.
fn delivers_early(attrs: &AttackAttrs, phase: AttackPhase, elapsed: u32) -> bool {
    if attrs.hit_count <= 1 || !matches!(phase, AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. }) {
        return false;
    }
    let before_end = attrs.firing_ticks.saturating_sub(elapsed);
    before_end > 0
        && before_end.checked_rem(u32::from(attrs.hit_interval)) == Some(0)
        && before_end / u32::from(attrs.hit_interval) < u32::from(attrs.hit_count)
}

/// Whether a multi-hit attack's delivery `before_end` ticks before the end of its Firing is its cycle's first
/// (`systems/mechanics/multi_hit_attacks.md`): HitCount − 1 intervals before the end, or the earliest a Firing too short
/// for them all holds. A single hit's is. Read off the Firing's clock as [`delivers_early`] is.
fn opens_cycle(attrs: &AttackAttrs, before_end: u32) -> bool {
    if attrs.hit_count <= 1 {
        return true;
    }
    let interval = u32::from(attrs.hit_interval);
    interval == 0
        || before_end / interval + 1 >= u32::from(attrs.hit_count)
        || before_end.saturating_add(interval) >= attrs.firing_ticks
}

/// One delivery of a Firing `phase` (`systems/mechanics/multi_hit_attacks.md`): what the end of a single-hit attack's
/// Firing does, each delivery its own damage event. All go at the target or the location the sequence started on.
/// One at a target since destroyed is wasted: no hit, no projectile. One at a locked location, or a burst round the
/// attacker, lands whatever became of the target. Any other phase delivers nothing. The cycle's first ([`opens_cycle`]:
/// `opens`) spends its round of ammo and its surge's charge (`systems/mechanics/multi_hit_attacks.md`); the others deal
/// the surge's damage all the same.
fn deliver(
    phase: AttackPhase,
    opens: bool,
    shooter: &Shooter,
    targets: &Targets,
    holding: &mut Holding,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) {
    match phase {
        AttackPhase::Firing { target } => {
            if shooter.bursts() {
                // Round the attacker, whatever became of its target: the blast needs none.
                volley.origins.mark(volley.hits.len(), shooter.pos);
                strike(shooter, shooter.pos, target, targets, holding, &mut volley.hits, events);
            } else if let Some(t) = target.and_then(|id| targets.get(id)) {
                if shooter.homes() {
                    launch(shooter, t.pos, Some(t), volley, events);
                } else {
                    volley.origins.mark(volley.hits.len(), shooter.muzzle(t.pos));
                    fire(shooter, t, holding, &mut volley.hits, events);
                    if opens {
                        shooter.spend_surge(volley);
                    }
                }
                // A round of its ammo, fired.
                if opens {
                    shooter.spend_round(volley);
                }
            }
        }
        AttackPhase::FiringAt { at, target } => {
            match shooter.attrs.attack_type {
                AttackType::TailDisjointed => {
                    volley.origins.mark(volley.hits.len(), shooter.muzzle(at));
                    strike(shooter, at, target, targets, holding, &mut volley.hits, events);
                }
                _ => {
                    let aimed = target.and_then(|id| targets.get(id));
                    launch(shooter, at, aimed, volley, events)
                }
            }
            // A round of its ammo, launched at the locked location (the Hornet's missile).
            if opens {
                shooter.spend_round(volley);
            }
        }
        AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. } | AttackPhase::Cooldown | AttackPhase::Reloading => {}
    }
}

/// `phase` has run its course: its effect, and the phase that follows (`None` after Reloading: the sequence is
/// over). `aimed_at`: where an Aiming phase was aimed, its target's centre or its location.
fn end(
    phase: AttackPhase,
    aimed_at: Option<Vec2>,
    shooter: &Shooter,
    targets: &Targets,
    holding: &mut Holding,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) -> Option<AttackPhase> {
    match phase {
        AttackPhase::Aiming { target } => match aimed_at {
            // The location is locked where the target stands now (module docs).
            Some(at) if shooter.locks() => Some(AttackPhase::FiringAt {
                at,
                target: Some(target),
            }),
            _ => Some(AttackPhase::Firing { target: Some(target) }),
        },
        AttackPhase::AimingAt { at } => Some(AttackPhase::FiringAt { at, target: None }),
        AttackPhase::Firing { .. } => {
            // The last delivery, or a single hit's.
            deliver(
                phase,
                opens_cycle(shooter.attrs, 0),
                shooter,
                targets,
                holding,
                volley,
                events,
            );
            if shooter.spent_by_attack {
                volley.spent.push(shooter.id);
            }
            Some(AttackPhase::Cooldown)
        }
        AttackPhase::FiringAt { .. } => {
            deliver(
                phase,
                opens_cycle(shooter.attrs, 0),
                shooter,
                targets,
                holding,
                volley,
                events,
            );
            Some(AttackPhase::Cooldown)
        }
        AttackPhase::Cooldown => Some(AttackPhase::Reloading),
        AttackPhase::Reloading => None,
    }
}

#[cfg(test)]
mod tests;
