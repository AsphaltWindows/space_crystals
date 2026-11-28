//! A unit's attack sequence, one tick at a time — `systems/combat.md > AttackPhase`. A structure that attacks runs the
//! same sequence (plan decision T49, slice M4-S1: the Laser Turret): it fires in any direction. (M5-U1) So does a unit
//! that attacks from its turret (`super::turret`), at its LockedTarget, which its turret turns toward before the
//! phases run; at a target within its arc, and Aiming lasts until the turret faces it.
//!
//! The tick's time goes to the first phase that hasn't run its full duration yet. A phase that has run it ends at
//! once, with its effect, and the next one begins, so each phase lasts exactly its duration in ticks, zero included.
//! A sequence that starts in tick `t` aims in ticks `t .. t + Aim`, and its hit lands at the end of tick
//! `t + Aim + Firing − 1`, the last tick of Firing (tick `t` if both are 0). A new sequence starts at most once per
//! tick, in the tick after the last one's Reloading ends, so a cycle takes Aim + Firing + Cooldown + Reload ticks.
//!
//! (M4-O, plan decision T48) A DoublyDisjointed attack (`systems/combat.md > DoublyDisjointed`) aims at an object or at
//! a location ([`AttackState::location`]), and locks the location at the end of Aiming: where its target stands then
//! ("the location the target was at at the end of the Aiming phase"), or the location aimed at. At the end of its
//! Firing it launches a projectile there (`super::projectiles`), which lands where it was locked, whatever the target
//! did since. A location stays engaged after the launch, so its sequences follow one another as an attack on a target
//! that never dies does: an Attack Ground keeps firing until another order (design change 0293, answering Q0083
//! point 3; `orders::attack_ground`).
//!
//! (M5-O3) A TailDisjointed attack (`systems/combat.md > TailDisjointed`: the Cults' Gunner's, design change 0304)
//! aims, locks and stays engaged at a location the same way, with no projectile: "The effect applies to whatever units
//! are at the target location at the end of the Firing phase" ([`strike`]). A target that has left the spot by then
//! is missed ("Targets can dodge by moving out of the locked location"), and whatever stands there is hit in its
//! place, whoever owns it.
//!
//! (M5-K) A HeadDisjointed attack (`systems/combat.md > HeadDisjointed`: the Rocketman's locked missile,
//! `factions/gdo/units/rocketman.md > Target Lock`) aims at its target as a FullyConnected one does, and at the end of
//! its Firing launches a projectile that homes in on it (`super::projectiles::Homing`), instead of hitting it there and
//! then: "The unit enters Cooldown and Reloading while the projectile is in flight".
//!
//! (M5-N11) A suppressed unit holds its fire (`crate::suppress`; `factions/cults/units/prayer_mobile.md > Abilities`:
//! "Affected units **temporarily can't attack**"): its shooter starts no sequence, and an aim under way is cancelled,
//! as a new command cancels one, while a Firing, a Cooldown and a Reloading under way run on to their ends.
//!
//! (M6-GD) A FullyConnected area attack (the operator's drone's explosion, `factions/gdo/units/drone_operator.md >
//! Launching and piloting`: "It takes normal Attack orders and attacks like any melee unit") aims at its target as a
//! melee attack does, and at the end of its Firing blasts the circle round its attacker (`effects::strike`, by
//! `super::area`'s rule: every object of its TargetDomain in the circle, whoever owns it), whatever became of its
//! target. A tethered unit's attack spends it then ("using its attack destroys it"): it leaves with the tick's dead.
//!
//! (M6-GR) A consumer structure's tick at low Power is a share of one (`super::power`, design change 0423): its phase
//! takes a tick only once the shares banked make one.

use glam::Vec2;

use super::damage::{Hit, Origins};
use super::power;
use super::projectiles::Projectile;
use super::targeting::{TargetView, Targets, domain_allows, reaches, reaches_point};
use super::turret::{self, Source, TurretState};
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
/// and the projectiles launched, for the store (plan decision T48); (M5-N4b) where each attack with hits leaves from,
/// while there is a cloud (`super::damage::Origins`); (M6-GD) the units their attack spent, in the order they attacked.
pub(super) struct Volley {
    pub tick: Tick,
    pub hits: Vec<Hit>,
    pub origins: Origins,
    pub launched: Vec<Projectile>,
    /// (M6-GD) The units whose attack was their end ([`Shooter::spent_by_attack`]): the drones that exploded, which
    /// leave with the tick's dead (`super::step`).
    pub spent: Vec<ObjectId>,
    /// (M6-GH1) The aircraft that fired a round of their ammo ([`Shooter::spends_rounds`]), once per shot, in the order
    /// they fired: `super::step` spends them (`crate::aircraft::spend`).
    pub rounds: Vec<ObjectId>,
    /// The surges fired ([`Shooter::surge`]), each with the charge it used, in the order they fired: `super::step`
    /// spends them from their pools (`crate::surge::spend`).
    pub surges: Vec<(ObjectId, u32)>,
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
    /// (G) What is left of its TurnRate this tick (`systems/combat.md > LocomotionOrientationConstraints`), radians:
    /// one budget per tick, of which phase 5d may have spent some (`movement::Turns`). `f32::INFINITY` for the
    /// movement models whose turn rate depends on speed, and for a structure.
    turn_left: f32,
    /// Where its attack comes from: its base, its turret (`UnitDef::has_turret`, its TurretAttributes; design change
    /// 0154), or a structure's, which fires in any direction ([`Source`]).
    source: Source,
    /// Its owner's vision as of the end of the last tick; `None` for a unit without an owner, which sees nothing.
    sight: Option<&'a PlayerVision>,
    /// (M5-N2) It is a unit firing from inside a building (`super::occupants`): its shots leave from the footprint's
    /// edge ([`Shooter::muzzle`]).
    inside: bool,
    /// (M5-N11) It holds its fire, suppressed (`crate::suppress::holds_fire`): it starts no sequence ([`run`]).
    holds_fire: bool,
    /// (M6-GD) Its attack is its end, "a melee-range attack that it can use only once" (`UnitDef::tether`: the
    /// operator's drone, `crate::tether`): the end of its Firing spends it ([`Volley::spent`]).
    spent_by_attack: bool,
    /// (M6-GH1) Each shot it fires or launches spends a round of its ammo ([`Volley::rounds`]): an aircraft that rearms
    /// at an Airfield (`Object::aircraft`, `crate::aircraft`).
    spends_rounds: bool,
    /// (M6-GR) Its share of each tick, in `RATIO_ONE`s (`super::power`): a whole one but for a consumer's weapon at low
    /// Power.
    pub(super) speed: u32,
    /// The surge its attack would fire now, for an attack with surges (`AttackAttrs::surge`, `crate::surge`): what it
    /// uses of its energy pool and deals.
    surge: Option<Surge>,
    /// An armed Prism relaying units, each with the charge its share of a surge uses (`crate::relay::Feed`): each
    /// surge it fires spends theirs ([`Volley::surges`]). Empty for every other shooter.
    feeds: &'a [(ObjectId, u32)],
}

impl<'a> Shooter<'a> {
    /// The object `o`, attacking with `attrs` (`super::weapon`), its owner's vision `sight`, after phase 5d turned it
    /// by `turned` this tick (plan decision T49: the attack and the object, a unit's or a structure's), holding its fire
    /// while it is suppressed (`crate::suppress`).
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
            // (M5-H1) Where it counts as being (`Object::map_pos`): a Glider past the map's edge fires from the
            // nearest edge tile, as it is attacked there.
            pos: o.map_pos(map),
            // A unit's silhouette where it stands, a structure's footprint (`Shape::of`).
            shape: Shape::on_map(o, map),
            elevation: Elevation::of_object(map, o),
            map,
            attrs,
            turn_left: unit.map_or(f32::INFINITY, |unit| movement::turn_rate(&unit.movement) - turned),
            source: Source::of(unit),
            sight,
            inside: false,
            holds_fire: suppress::holds_fire(o),
            spent_by_attack: unit.is_some_and(|unit| unit.tether.is_some()),
            spends_rounds: o.aircraft.is_some(),
            speed: RATIO_ONE,
            surge: attrs.surge.map(|def| surge::next(o, &def)),
            feeds: &[],
        }
    }

    /// (M5-N2) Unit `id`, held inside `building`, firing from it with `attrs` (`super::occupants`, plan decision T72:
    /// "Its `Shooter` is built from the Garrison: its footprint shape, elevation, owner and vision"): `building`'s
    /// footprint and elevation, its owner and its owner's vision `sight`, firing in any direction as a structure does.
    /// Its hits and its events name the unit.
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
        }
    }

    /// (M6-GH1) The shot it fired or launched spends a round of its ammo, if it has ammo ([`Shooter::spends_rounds`]).
    fn spend_round(&self, volley: &mut Volley) {
        if self.spends_rounds {
            volley.rounds.push(self.id);
        }
    }

    /// The damage of its single-target hit: its surge's ([`Shooter::surge`]), else its attack's Damage.
    pub(super) fn damage(&self) -> f32 {
        self.surge.map_or(self.attrs.damage, |surge| surge.damage)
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

    /// The target its beam stays on once a surge's reload is over (`crate::surge`: the next surge without a new aim):
    /// for an attack with surges, the object it aims at, while it could begin an aim at it and faces it.
    fn beam_on(&self, state: &AttackState, facing: f32, targets: &Targets) -> Option<ObjectId> {
        self.surge?;
        let target = self.aimed(state)?;
        let t = targets.get(target)?;
        (self.can_target(t)
            && self.sees(t)
            && self.reaches(t)
            && self.in_arc(facing, t.pos)
            && self.faces(facing, state.turret, t.pos))
        .then_some(target)
    }

    /// (M5-N11) The same shooter, holding its fire if `holds`: a unit inside a building that is suppressed
    /// (`crate::suppress::holds_fire`, `super::occupants`).
    pub(super) fn holding_fire(self, holds: bool) -> Self {
        Self {
            holds_fire: holds,
            ..self
        }
    }

    /// Where its shot at the point `at` leaves from: its centre (`Shooter::pos`), the Laser Turret's too; (M5-N2) for a
    /// unit firing from inside a building, the point of the footprint's edge nearest `at` (plan decision T72: "shots
    /// start from the footprint's edge nearest the target"). Its drawn path starts there (`SimEvent::Attacked::from`),
    /// a projectile's flight too, and the side of a target with directional armour it hits is the one facing it.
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

    /// The gap between its shape and `t`'s (`systems/combat.md > Range Measurement`).
    pub(super) fn gap(&self, t: &TargetView) -> f32 {
        self.shape.gap(&t.shape)
    }

    /// Whether its attack can target `t` at all: not itself, and in a domain its TargetDomain allows
    /// (`systems/combat.md > ValidTarget` 3).
    pub(super) fn can_target(&self, t: &TargetView) -> bool {
        t.id != self.id && domain_allows(self.attrs.target_domain, t.domain)
    }

    /// (M4-O, M5-O3) Whether its attack locks a location at the end of Aiming, where its effect lands, and may aim at
    /// a location: a DoublyDisjointed one, which launches a projectile there, and a TailDisjointed one, which strikes
    /// there at the end of Firing (module docs). They are the attacks that can target the ground
    /// (`super::can_target_ground`).
    fn locks(&self) -> bool {
        matches!(
            self.attrs.attack_type,
            AttackType::DoublyDisjointed | AttackType::TailDisjointed
        )
    }

    /// (M5-K) Whether its attack launches a projectile that homes in on its target at the end of its Firing, a
    /// HeadDisjointed one (module docs), instead of hitting it there and then.
    fn homes(&self) -> bool {
        matches!(self.attrs.attack_type, AttackType::HeadDisjointed)
    }

    /// (M6-GD) Whether its attack bursts round it at the end of its Firing (module docs): a FullyConnected area attack,
    /// the operator's drone's explosion, a blast centred on the attacker (plan decision T91: "a melee area hit, centred
    /// on the drone").
    fn bursts(&self) -> bool {
        matches!(self.attrs.attack_type, AttackType::FullyConnected(_))
            && matches!(self.attrs.target_type, TargetType::AoE { .. })
    }

    /// `systems/combat.md > ValidTarget` 2: whether its owner sees `t` (`PlayerVision::object_box_state`: `t` isn't
    /// hidden from the owner, plan decision T32, and a tile it covers is Visible, or it is revealed to the owner).
    /// Phase 5e reads the vision phase 5f left at the end of the last tick (`docs/movement.md > 4`).
    pub(super) fn sees(&self, t: &TargetView) -> bool {
        let (lo, hi) = t.shape.bounds();
        self.sight.is_some_and(|v| v.sees_object_box(t.id, lo, hi, t.hiding))
    }

    /// Whether `t` is within its Range and beyond its MinRange from where it stands.
    pub(super) fn reaches(&self, t: &TargetView) -> bool {
        reaches(self.attrs, &self.shape, self.elevation, &t.shape, t.elevation)
    }

    /// (M4-O) Whether the location `at` is within its Range and beyond its MinRange from where it stands
    /// (`systems/combat.md > Range Measurement`: "measured from the attacker's shape to the target point").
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

    /// Whether a unit facing `facing` faces the point `at`, its target's centre or a location
    /// (`Combat::facing_tolerance`): (M5-U1) its turret in `turret` does, on that base (`super::turret::aim_facing`); a
    /// structure always does.
    fn faces(&self, facing: f32, turret: Option<TurretState>, at: Vec2) -> bool {
        let aim = match self.source {
            Source::Base => facing,
            Source::Turret(_) => turret::aim_facing(turret, facing),
            Source::Structure => return true,
        };
        self.bearing(at)
            .is_none_or(|wanted| math::wrap_angle(wanted - aim).abs() <= rules().tuning.combat.facing_tolerance)
    }

    /// (M5-U1) Whether the point `at` is within its turret's arc, on its base facing `facing` (`super::turret::in_arc`);
    /// always for an attack from its base or a structure's.
    fn in_arc(&self, facing: f32, at: Vec2) -> bool {
        match self.source {
            Source::Turret(attrs) => turret::in_arc(&attrs, facing, self.pos, at),
            Source::Base | Source::Structure => true,
        }
    }

    /// (M5-U1) The object its sequence aims at: its turret's LockedTarget (`super::turret`), else what its behaviour
    /// engages.
    fn aimed(&self, state: &AttackState) -> Option<ObjectId> {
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
        // TODO(movement models): only TurnRateMovement (every M1 unit) has a fixed rate; the others turn at once.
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
/// run their course. `facing` is the unit's; hits and projectiles go to `volley`. (M5-N11) A shooter that holds its
/// fire (`crate::suppress`) starts none, and cancels an aim under way.
pub(super) fn run(
    state: &mut AttackState,
    facing: &mut f32,
    shooter: &Shooter,
    targets: &Targets,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) {
    // A target this unit can't attack at all (gone, itself, or in a domain its attack can't reach) is dropped, and
    // the order that engaged it completes (`orders::update`). One its owner doesn't see stays engaged here: what
    // to do about it is the behaviour's (`orders::engage`: an Attack completes, design change 0200).
    if let Some(target) = state.target
        && !targets.get(target).is_some_and(|t| shooter.can_target(t))
    {
        state.engage(None);
    }
    // (M4-O) So is a location, for an attack that doesn't aim at one (module docs): the gate gives an Attack Ground
    // only to attacks that can target the ground, but a weapon may change under an order.
    if state.location.is_some() && !shooter.locks() {
        state.engage(None);
    }
    // (M5-U1) A turret turns first, by its own TurnRate (`super::turret::step`); the base turned in phase 5d.
    if let Source::Turret(attrs) = &shooter.source {
        turret::step(state, attrs, *facing, shooter, targets);
    }
    // (M5-N11) A unit that holds its fire, suppressed, starts no sequence, and an aim under way is cancelled; a shot, a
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
                .is_some_and(|t| shooter.sees(t) && shooter.reaches(t) && shooter.in_arc(*facing, t.pos))
        {
            state.phase = Some(AttackPhase::Aiming { target });
            state.elapsed = 0;
        } else if let Some(at) = state.location
            && shooter.reaches_point(at)
            && shooter.in_arc(*facing, at)
        {
            state.phase = Some(AttackPhase::AimingAt { at });
            state.elapsed = 0;
        }
    }
    let mut tick_left = true;
    while let Some(phase) = state.phase {
        let aimed_at = match phase {
            // `systems/combat.md > Aiming`: the target must stay valid throughout (`systems/combat.md > ValidTarget`:
            // seen by the owner too) and in range, or the sequence is cancelled; the unit keeps turning to face it. A
            // different command already cancelled it (`AttackState::engage`).
            AttackPhase::Aiming { target } => {
                let valid = targets.get(target).filter(|t| {
                    shooter.aimed(state) == Some(target)
                        && shooter.can_target(t)
                        && shooter.sees(t)
                        && shooter.reaches(t)
                        && shooter.in_arc(*facing, t.pos)
                });
                let Some(t) = valid else {
                    state.cancel();
                    break;
                };
                Some(t.pos)
            }
            // (M4-O) The same at a location: still the one engaged, and in range
            // (`systems/controls/command_behaviors.md > AttackingLocation`: "range/arc check against location").
            AttackPhase::AimingAt { at } => {
                if state.location != Some(at) || !shooter.reaches_point(at) || !shooter.in_arc(*facing, at) {
                    state.cancel();
                    break;
                }
                Some(at)
            }
            AttackPhase::Firing { .. }
            | AttackPhase::FiringAt { .. }
            | AttackPhase::Cooldown
            | AttackPhase::Reloading => None,
        };
        // Aiming also lasts until the unit faces its target (a placeholder reading: the design gives Aiming a
        // duration and a turn, and doesn't say which wins).
        let over = state.elapsed >= duration(shooter.attrs, phase)
            && aimed_at.is_none_or(|at| shooter.faces(*facing, state.turret, at));
        if over {
            state.phase = end(phase, aimed_at, shooter, targets, volley, events);
            // A surge's beam stays on its target: the next surge follows the reload without a new aim (`crate::surge`).
            if phase == AttackPhase::Reloading
                && let Some(target) = shooter.beam_on(state, *facing, targets)
            {
                state.phase = Some(AttackPhase::Firing { target: Some(target) });
            }
            state.elapsed = 0;
            continue;
        }
        // (M6-GR) At low Power, only once the shares banked make a tick (`super::power`).
        if !tick_left || !power::spend(&mut state.power_carry, shooter.speed) {
            break;
        }
        if let Some(at) = aimed_at {
            shooter.turn_toward(facing, at);
        }
        state.elapsed = state.elapsed.saturating_add(1);
        tick_left = false;
    }
    // (M6-GR) A sequence over keeps no share of a tick: the next starts with none.
    if state.phase.is_none() {
        state.power_carry = 0;
    }
}

/// `phase` has run its course: its effect, and the phase that follows (`None` after Reloading: the sequence is
/// over). `aimed_at`: where an Aiming phase was aimed, its target's centre or its location.
fn end(
    phase: AttackPhase,
    aimed_at: Option<Vec2>,
    shooter: &Shooter,
    targets: &Targets,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) -> Option<AttackPhase> {
    match phase {
        AttackPhase::Aiming { target } => match aimed_at {
            // (M4-O) The location is locked where the target stands now (module docs).
            Some(at) if shooter.locks() => Some(AttackPhase::FiringAt {
                at,
                target: Some(target),
            }),
            _ => Some(AttackPhase::Firing { target: Some(target) }),
        },
        AttackPhase::AimingAt { at } => Some(AttackPhase::FiringAt { at, target: None }),
        AttackPhase::Firing { target } => {
            if shooter.bursts() {
                // (M6-GD) Round the attacker, whatever became of its target: the blast needs none.
                volley.origins.mark(volley.hits.len(), shooter.pos);
                strike(shooter, shooter.pos, target, targets, &mut volley.hits, events);
            } else if let Some(t) = target.and_then(|id| targets.get(id)) {
                if shooter.homes() {
                    launch(shooter, t.pos, Some(t), volley, events);
                } else {
                    volley.origins.mark(volley.hits.len(), shooter.muzzle(t.pos));
                    fire(shooter, t, &mut volley.hits, events);
                    shooter.spend_surge(volley);
                }
                // (M6-GH1) A round of its ammo, fired.
                shooter.spend_round(volley);
            }
            // (M6-GD) "using its attack destroys it".
            if shooter.spent_by_attack {
                volley.spent.push(shooter.id);
            }
            Some(AttackPhase::Cooldown)
        }
        AttackPhase::FiringAt { at, target } => {
            match shooter.attrs.attack_type {
                AttackType::TailDisjointed => {
                    volley.origins.mark(volley.hits.len(), shooter.muzzle(at));
                    strike(shooter, at, target, targets, &mut volley.hits, events);
                }
                _ => {
                    let aimed = target.and_then(|id| targets.get(id));
                    launch(shooter, at, aimed, volley, events)
                }
            }
            // (M6-GH1) A round of its ammo, launched at the locked location (the Hornet's missile).
            shooter.spend_round(volley);
            Some(AttackPhase::Cooldown)
        }
        AttackPhase::Cooldown => Some(AttackPhase::Reloading),
        AttackPhase::Reloading => None,
    }
}

#[cfg(test)]
mod tests;
