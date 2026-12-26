//! What an attack can target, and from how far — `systems/combat.md > ValidTarget`, `systems/combat.md >
//! AttackAttributes` and `core/vision.md > ElevationModifier`.

use std::collections::BTreeMap;

use glam::Vec2;

use super::damage::pre_armor_multiplier;
use crate::augmentation::Research;
use crate::defs::{AttackAttrs, AttackType, Domain, FullyConnectedSubtype, ObjectKind, TargetDomain};
use crate::elevation::{self, Elevation};
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::popup;
use crate::shape::Shape;
use crate::toggle;
use crate::units::gu;
use crate::vision::{Hiding, Vision};

/// The corners of the box around `o`'s shape ([`Shape::of`]): the tiles it covers are those vision looks at.
pub fn object_box(o: &Object) -> (Vec2, Vec2) {
    Shape::of(o).bounds()
}

/// The domain an object is targeted in: its type's ([`kind_domain`]), but Ground for an aircraft down on an Airfield's
/// slot and for a DrillUnit that has started surfacing (`crate::underground::reserves`,
/// `systems/units.md > UnitCollision > Underground Collision`). Every reader of an object's domain asks it: the scans
/// and ValidTarget ([`can_attack_now`], `orders::world`), the blasts and the projectiles (`super::Targets`), the gate's
/// `Reject::CannotHit` (`Sim::known_domain`) and the right-click (`orders::resolution`). Collision and separation go by
/// the type's domain (`UnitDef::domain`): a landed aircraft stays on the air layer (`movement::air`).
pub fn object_domain(o: &Object) -> Domain {
    if crate::landing::down(o) {
        return Domain::Ground;
    }
    // (`crate::paradrop`) A falling unit (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft
    // carrier)`).
    if crate::paradrop::falling(o) {
        return Domain::Air;
    }
    if crate::underground::reserves(o) {
        return Domain::Ground;
    }
    kind_domain(o.kind)
}

/// The domain an object of type `kind` is targeted in, as its type has it: a unit's domain (`systems/units.md >
/// UnitBase > Domain`), its type's own over its base's (`UnitDef::domain`,: the Subterranean Transport's above-ground
/// type, a DrillUnit, is Ground); structures stand on the ground. An object's own is [`object_domain`]; a remembered
/// one's is its recorded type's (`Sim::known_domain`).
pub fn kind_domain(kind: ObjectKind) -> Domain {
    kind.def().unit.as_ref().map_or(Domain::Ground, |unit| unit.domain())
}

/// Whether a weapon of TargetDomain `attack` (`None`: no weapon) can hit a target in the domain `target`
/// ([`domain_allows`]), the target's domain as the attacker's owner knows it: [`object_domain`]'s of an object it sees,
/// Ground for a structure it remembers (`Sim::known_domain`, `orders::resolution::Aimed::domain`). The one check of a
/// unit whose weapon can't hit the target's domain, which is treated like one that can't attack
/// (`systems/controls/interface.md > CommandPanel`): the gate's, which leaves such a unit out of an Attack and refuses
/// one none of its units can carry out (`Reject::CannotHit`), the right-click's (`orders::resolution`), and the
/// client's targeting click, which sends such a unit after the target instead and finds an Attack none of the selection
/// can carry out an invalid target. An object targeted in another domain than its base's (a landed aircraft's) is
/// [`object_domain`]'s to say.
pub fn can_hit(attack: Option<TargetDomain>, target: Domain) -> bool {
    attack.is_some_and(|attack| domain_allows(attack, target))
}

/// `systems/combat.md > ValidTarget` 3, `systems/combat.md > SingleTargetDamage`: Ground attacks target Ground units
/// and surfaced Underground ones, Air attacks Air units, and Universal attacks any unit.
pub fn domain_allows(attack: TargetDomain, target: Domain) -> bool {
    match (attack, target) {
        (TargetDomain::Universal, _) | (TargetDomain::Ground, Domain::Ground) | (TargetDomain::Air, Domain::Air) => {
            true
        }
        // A surfaced Underground unit (`systems/units.md > DrillUnit`, its above-ground mode) is a Ground target by its
        // type's own Domain (`UnitDef::domain`,: the surfaced Subterranean Transport), and one surfacing by
        // `object_domain`'s, so an Underground one is below ground, and no single-target attack targets it.
        (TargetDomain::Ground, Domain::Underground) => false,
        (TargetDomain::Ground, Domain::Air) | (TargetDomain::Air, Domain::Ground | Domain::Underground) => false,
    }
}

/// `systems/combat.md > AttackType > CanTargetGround`: true for TailDisjointed and DoublyDisjointed attacks, which may
/// target a location (`systems/combat.md > AttackTarget`, `systems/combat.md > LocationTarget`). Only units whose
/// attack can are given an Attack Ground (`systems/controls/commands.md > AttackGround`; the gate, and the client's
/// panel).
pub fn can_target_ground(attack_type: AttackType) -> bool {
    match attack_type {
        AttackType::TailDisjointed | AttackType::DoublyDisjointed => true,
        AttackType::FullyConnected(_) | AttackType::HeadDisjointed => false,
    }
}

/// Whether a unit of type `kind` takes Attack orders (`systems/controls/commands.md > Attack`): a unit with a weapon to
/// attack with (`UnitDef::attack`, which no Augmentation adds), unless its Riot Shield is up
/// (`toggle::takes_attack_orders` the Peacekeeper (Shielded)). A unit without a weapon, the Disciple (
/// `factions/cults/units/disciple.md > Placeholder stats`), ignores an Attack as a unit whose attack can't target the
/// ground ignores an Attack Ground ([`can_target_ground`]). The gate (`Sim::validate`), the default command
/// (`orders::resolution::Abilities`) and the client's panel and right-click ask it.
pub fn takes_attack_orders(kind: ObjectKind) -> bool {
    let armed = kind.def().unit.as_ref().is_some_and(|unit| unit.attack.is_some());
    armed && toggle::takes_attack_orders(kind)
}

/// The farthest an attack reaches, space units: its Range with the ElevationModifier from `source` against
/// `target` (`core/vision.md > ElevationModifier`), which melee attacks don't take (`systems/combat.md >
/// FullyConnected > Melee`).
pub fn max_range(attrs: &AttackAttrs, source: Elevation, target: Elevation) -> f32 {
    let range = match attrs.attack_type {
        AttackType::FullyConnected(FullyConnectedSubtype::Melee) => attrs.range,
        AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        | AttackType::HeadDisjointed
        | AttackType::TailDisjointed
        | AttackType::DoublyDisjointed => elevation::attack_range(attrs.range, source, target),
    };
    gu(range)
}

/// Whether a target `distance` space units away ([`range_distance`]) is within the attack's Range and beyond its
/// MinRange (`systems/controls/command_behaviors.md > AttackingObject` 2). The ElevationModifier changes the Range
/// only. Both bounds are inclusive: a placeholder reading, the design doesn't say.
pub fn within_range(attrs: &AttackAttrs, distance: f32, source: Elevation, target: Elevation) -> bool {
    !inside_min_range(attrs, distance) && distance <= max_range(attrs, source, target)
}

/// Whether a target `distance` space units away ([`range_distance`]) is inside the attack's MinRange, too
/// close to hit. A target exactly at MinRange isn't: [`within_range`] takes both bounds.
pub fn inside_min_range(attrs: &AttackAttrs, distance: f32) -> bool {
    distance < gu(attrs.min_range)
}

/// `systems/combat.md > Range Measurement`: how far the shape `target` is from the shape `attacker` for an attack with
/// `attrs`, space units, the distance its Range and MinRange are taken over: along the line from the attacker's centre
/// to the target's centre, to where it first meets the target's shape ([`Shape::line_range_to`]), the line a unit
/// aiming at the centre fires along ([`fire_distance`]). A melee attack's reach starts at the attacker's edge on that
/// line, its radius for a round attacker. Every check of an attack's Range measures so: firing, the approach and
/// auto-targeting. The ranges the design measures like a weapon's but no attack has (a cast's, a leash, a relay) and
/// sight take the nearest point ([`Shape::range_to`]).
pub fn range_distance(attrs: &AttackAttrs, attacker: &Shape, target: &Shape) -> f32 {
    let line = attacker.line_range_to(target);
    match attrs.attack_type {
        AttackType::FullyConnected(FullyConnectedSubtype::Melee) => {
            (line - attacker.extent_toward(target.centre())).max(0.0)
        }
        AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        | AttackType::HeadDisjointed
        | AttackType::TailDisjointed
        | AttackType::DoublyDisjointed => line,
    }
}

/// `systems/combat.md > Range Measurement`, Firing: how far along the attacker's line of fire, from its centre in the
/// direction `aim` (radians), it first meets `target`'s shape, space units, as [`range_distance`] measures (a melee
/// attack from the attacker's edge on that line); `None` if the line misses it.
pub fn fire_distance(attrs: &AttackAttrs, attacker: &Shape, aim: f32, target: &Shape) -> Option<f32> {
    let dir = crate::math::facing_vector(aim);
    let met = target.ray_entry(attacker.centre(), dir)?;
    Some(match attrs.attack_type {
        AttackType::FullyConnected(FullyConnectedSubtype::Melee) => {
            (met - attacker.extent_toward(attacker.centre() + dir)).max(0.0)
        }
        AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        | AttackType::HeadDisjointed
        | AttackType::TailDisjointed
        | AttackType::DoublyDisjointed => met,
    })
}

/// `systems/combat.md > Range Measurement`, Firing: whether the line of fire of an attack with `attrs` from the shape
/// `attacker` in the direction `aim` (radians) meets `target`'s shape within Range and beyond MinRange
/// ([`fire_distance`]), with the ElevationModifier between `source` and `target_elevation`: the permission to fire.
/// Aimed at the target's centre, to within [`CENTRED`], its line is the one [`reaches`] measures, and [`reaches`]
/// decides, so that a unit the approach stopped in Range and that aims at the centre may fire, to the last float step.
pub fn fires_along(
    attrs: &AttackAttrs,
    attacker: &Shape,
    source: Elevation,
    aim: f32,
    target: &Shape,
    target_elevation: Elevation,
) -> bool {
    let toward = target.centre() - attacker.centre();
    if toward != Vec2::ZERO && crate::math::wrap_angle(crate::math::vector_angle(toward) - aim).abs() <= CENTRED {
        return reaches(attrs, attacker, source, target, target_elevation);
    }
    fire_distance(attrs, attacker, aim, target)
        .is_some_and(|distance| within_range(attrs, distance, source, target_elevation))
}

/// How near an aim is to the line to its target's centre to count as on it ([`fires_along`]), radians: the rounding of
/// a facing turned onto that line, a hull's and a turret's added; 0.005 su off the line 512 su away.
pub const CENTRED: f32 = 1e-5;

/// `systems/combat.md > AttackAttributes > Range Measurement`: whether an attack with `attrs`
/// reaches from the shape `attacker` to the shape `target`: their distance ([`range_distance`]) is within Range and
/// beyond MinRange, with the ElevationModifier between `source` and `target_elevation`. The one range check: the attack
/// phases, [`can_attack_now`] and the behaviours all ask it.
pub fn reaches(
    attrs: &AttackAttrs,
    attacker: &Shape,
    source: Elevation,
    target: &Shape,
    target_elevation: Elevation,
) -> bool {
    within_range(attrs, range_distance(attrs, attacker, target), source, target_elevation)
}

/// `systems/combat.md > Range Measurement`, ground-location targets: whether the attack reaches from the shape
/// `attacker` to `point`, measured from the attacker's centre, with the ElevationModifier between `source` and the
/// ground there.
pub fn reaches_point(attrs: &AttackAttrs, attacker: &Shape, source: Elevation, point: Vec2, ground: Elevation) -> bool {
    within_range(attrs, attacker.centre().distance(point), source, ground)
}

/// Whether `attacker` could attack `target` where both stand now: it has an attack and may use it (its Riot Shield
/// isn't up, `toggle::allows_attack`; a structure is complete, `Object::is_operational`), `target` is destructible
/// and not `attacker` itself, the attacker's owner sees it in `vision` (`systems/combat.md > ValidTarget` 2; a unit
/// without an owner sees nothing), the attack's TargetDomain allows it, and it is within Range and beyond MinRange. The
/// attack is the weapon in hand for the target ([`super::Weapons::for_target`]), whose domain and ranges its
/// Augmentations leave as they are (`super::weapons_in_hand`). Facing is not required: Aiming turns the unit
/// (`systems/combat.md > Aiming`). The behaviours ask the same of their snapshot, part by part
/// (`orders::engage::close_in`: a unit stops its approach once this holds); this is the check on the objects
/// themselves, for tests and tools.
pub fn can_attack_now(map: &Map, vision: &Vision, attacker: &Object, target: &Object) -> bool {
    let Some(attrs) = super::weapons_in_hand(attacker).for_target(object_domain(target)) else {
        return false;
    };
    toggle::allows_attack(attacker)
        && attacker.is_operational()
        && popup::may_fire(attacker)
        && target.id != attacker.id
        && target.hp.is_some()
        && attacker.owner.is_some_and(|owner| vision.sees(owner, target))
        && domain_allows(attrs.target_domain, object_domain(target))
        && reaches(
            attrs,
            &Shape::on_map(attacker, map),
            Elevation::of_object(map, attacker),
            &Shape::on_map(target, map),
            Elevation::of_object(map, target),
        )
}

/// A destructible object as every attacker sees it this tick.
#[derive(Clone, Debug)]
pub(super) struct TargetView {
    pub id: ObjectId,
    /// Its owner: a structure's own pick takes only its enemies (`super::structures`).
    pub owner: Option<PlayerId>,
    /// The domain its own attack threatens (`super::threat`), for a structure's own pick: threatening targets
    /// first (`systems/controls/behaviors.md > BaseAutoTargeting > Target Selection Priority`). A building's
    /// units inside add theirs ([`Targets::with_occupants`]).
    pub threat: super::Threat,
    pub pos: Vec2,
    pub facing: f32,
    pub shape: Shape,
    pub domain: Domain,
    pub elevation: Elevation,
    /// `systems/combat.md > DamageModifierOrder` 1: the product of its pre-armor multipliers where it stands.
    pub pre_armor: f32,
    /// `systems/units.md > Unit > PointArmor`, and a structure's own PointArmor, as research raises it
    /// (`Object::armor_with`): single-target hits meet it, and area damage in proportion to the area hit
    /// (`systems/combat.md > AoEDamage`, `super::area`).
    pub point_armor: f32,
    /// Its area, su², from which its FullArmor follows (`systems/units.md > FullArmor`, `defs::ObjectDef::area`).
    pub area: f32,
    /// `systems/units.md > UnitBase > DirectionalArmor`.
    pub directional_armor: bool,
    /// Whom it is hidden from (`vision::hidden`): no attacker whose owner it is hidden from sees it, so none targets
    /// it (`systems/combat.md > ValidTarget` 2). The hits on the list land all the same.
    pub hiding: Hiding,
}

/// Every destructible object, in id order: phase 5e's snapshot, taken before any unit acts, so that every attacker
/// sees the same tick (positions after movement, HP before this tick's hits), each object's armour at its owner's
/// research.
pub(super) struct Targets(Vec<TargetView>);

impl Targets {
    pub(super) fn snapshot(
        map: &Map,
        objects: &BTreeMap<ObjectId, Object>,
        vision: &Vision,
        research: Research,
    ) -> Self {
        let views = objects
            .values()
            .filter(|o| o.hp.is_some())
            .map(|o| {
                let unit = o.def().unit.as_ref();
                // Its armour now: raised by its owner's research, a lowered pop-up turret's underground one
                // (`Object::armor_with`).
                let armor = o.armor_with(research);
                TargetView {
                    id: o.id,
                    owner: o.owner,
                    threat: super::threat(o),
                    // Where it counts as being: a Glider past the map's edge (`Object::map_pos`).
                    pos: o.map_pos(map),
                    facing: o.facing,
                    shape: Shape::on_map(o, map),
                    domain: object_domain(o),
                    elevation: Elevation::of_object(map, o),
                    pre_armor: pre_armor_multiplier(map, o, research),
                    point_armor: armor.point,
                    area: o.def().area(),
                    directional_armor: unit.is_some_and(|u| u.base_def().directional_armor),
                    hiding: Hiding::of(o, vision),
                }
            })
            .collect();
        Self(views)
    }

    /// The snapshot with what the units inside the buildings threaten: a building that fires through its occupants is a
    /// threatening target to a structure's own pick, its occupants' among them, while one of them could attack the
    /// ground (`super::structures::pick`).
    pub(super) fn with_occupants(mut self, inside: &super::Threats) -> Self {
        inside.add_to(&mut self.0, |t| t.id, |t| &mut t.threat);
        self
    }

    pub(super) fn get(&self, id: ObjectId) -> Option<&TargetView> {
        let i = self.0.binary_search_by_key(&id, |t| t.id).ok()?;
        self.0.get(i)
    }

    /// Every destructible object, in id order: what an area attack may hit (`super::area`).
    pub(super) fn all(&self) -> &[TargetView] {
        &self.0
    }

    /// What a single-target shot whose effect lands at the spot `at` hits: an object whose shape covers the point
    /// (`Shape::distance_to` is 0 inside it and on its edge), a unit's Silhouette or a structure's footprint, that the
    /// attack may hit (`hits`: its TargetDomain allows it, and it isn't the shooter), whoever owns it. None: it misses.
    /// A TailDisjointed strike's, and a single-target DoublyDisjointed projectile's as it lands (`super::projectiles`;
    /// `systems/combat.md > DoublyDisjointed`, in the same words). Of several, the one it was aimed at, `aimed`, while
    /// it covers the spot, so that a target that stands still is always hit; else the first in id order.
    pub(super) fn at_the_spot(
        &self,
        at: Vec2,
        aimed: Option<ObjectId>,
        hits: impl Fn(&TargetView) -> bool,
    ) -> Option<&TargetView> {
        let covers = |t: &&TargetView| hits(t) && t.shape.distance_to(at) == 0.0;
        let aimed = aimed.and_then(|id| self.get(id)).filter(covers);
        aimed.or_else(|| self.0.iter().find(covers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An attack's reach starts at the attacker's centre and ends at the target's shape, a ground location's at its
    /// point (`systems/combat.md > Range Measurement`): a Peacekeeper (a circle 27 su across) reaches a Guard (41 su
    /// across) whose near edge is 3 grid units (its Range) from its centre, 13.5 su (its radius) short of what the gap
    /// between their edges once gave.
    #[test]
    fn range_is_from_the_attackers_centre_to_the_targets_edge() {
        use crate::defs::ObjectKind;
        let attrs = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap().attack.unwrap();
        let level = Elevation::Level(0);
        let pk = Shape::silhouette(ObjectKind::Peacekeeper, Vec2::new(100.0, 100.0), 0.0);
        let guard = |d: f32| Shape::silhouette(ObjectKind::Guard, Vec2::new(100.0 + d + 20.5, 100.0), 0.0);
        assert!(reaches(&attrs, &pk, level, &guard(gu(3.0)), level));
        assert!(!reaches(&attrs, &pk, level, &guard(gu(3.0) + 1.0), level));
        assert!(reaches(&attrs, &pk, Elevation::Level(1), &guard(gu(4.0)), level));
        let ground = |d: f32| Vec2::new(100.0 + d, 100.0);
        assert!(reaches_point(&attrs, &pk, level, ground(gu(3.0)), level));
        assert!(!reaches_point(&attrs, &pk, level, ground(gu(3.0) + 1.0), level));
        let mut ranged = attrs;
        ranged.min_range = 1.0;
        assert!(!reaches(&ranged, &pk, level, &guard(gu(1.0) - 1.0), level));
        assert!(reaches(&ranged, &pk, level, &guard(gu(1.0)), level));
    }

    /// `systems/combat.md > Range Measurement`, Firing, melee: a Recruit's reach (its radius and 8 su from its centre)
    /// runs along the line to the target's centre, or along its line of fire. Beside the end of a 128 x 64 su
    /// rectangle, level with its top face, the line to its centre meets its end farther off than its nearest corner:
    /// the reach takes the line, not the gap between the edges.
    #[test]
    fn a_melee_reach_runs_along_the_line_from_the_attackers_centre() {
        use crate::defs::ObjectKind;
        let attrs = ObjectKind::Recruit.def().unit.as_ref().unwrap().attack.unwrap();
        let level = Elevation::Level(0);
        let block = Shape::rect(Vec2::new(500.0, 500.0), Vec2::new(64.0, 32.0));
        let radius = ObjectKind::Recruit.def().half_extents().unwrap().x;
        let reach = radius + max_range(&attrs, level, level);
        // Level with its top face (y 468), `d` off its west end (x 436): its nearest corner is `d` off, and the line
        // to its centre (500, 500), rising 32 in 64 + `d`, enters the end at `d` times sqrt(1 + (32 / (64 + d))²).
        let recruit = |d: f32| Shape::circle(Vec2::new(436.0 - d, 468.0), radius);
        let along = |d: f32| recruit(d).line_range_to(&block);
        for d in [6.0, 12.0] {
            let me = recruit(d);
            assert!((me.range_to(&block) - d).abs() < 1e-3, "{d}: its nearest corner");
            assert!(along(d) > d + 0.01, "{d}: the line enters farther off: {}", along(d));
            assert!(
                (range_distance(&attrs, &me, &block) - (along(d) - radius).max(0.0)).abs() < 1e-3,
                "{d}"
            );
            assert_eq!(reaches(&attrs, &me, level, &block, level), along(d) <= reach, "{d}");
        }
        // A corner `reach` su off reaches by the gap, not by the line.
        let at_reach = recruit(reach);
        assert!(at_reach.gap(&block) <= reach - radius + 1e-3);
        assert!(
            !reaches(&attrs, &at_reach, level, &block, level),
            "out of reach along the line"
        );
        // Along a line of fire straight at its end it reaches as far as along the line to its centre head on.
        let head_on = Shape::circle(Vec2::new(436.0 - reach + 0.5, 500.0), radius);
        assert!(reaches(&attrs, &head_on, level, &block, level));
        assert!(
            fires_along(&attrs, &head_on, level, 0.0, &block, level),
            "east, at its end"
        );
        assert!(
            !fires_along(&attrs, &head_on, level, crate::math::PI / 2.0, &block, level),
            "off it"
        );
    }

    /// `systems/combat.md > Range Measurement`: the reach of a long vehicle doesn't depend on its heading. A Demolisher
    /// (80 x 56 su, Range 8 grid units) reaches a Peacekeeper ahead whose near edge is 512 su from its centre, and not
    /// one 1 su further, the same after it turns 90 degrees in place: its own length adds nothing.
    #[test]
    fn a_long_vehicle_reaches_as_far_whichever_way_it_faces() {
        use crate::defs::ObjectKind;
        let attrs = ObjectKind::Demolisher.def().unit.as_ref().unwrap().attack.unwrap();
        let level = Elevation::Level(0);
        let at = Vec2::new(1000.0, 1000.0);
        let target = |d: f32| Shape::silhouette(ObjectKind::Peacekeeper, at + Vec2::new(d + 13.5, 0.0), 0.0);
        for facing in [0.0, std::f32::consts::FRAC_PI_2] {
            let demolisher = Shape::silhouette(ObjectKind::Demolisher, at, facing);
            assert!(
                reaches(&attrs, &demolisher, level, &target(gu(8.0)), level),
                "facing {facing}"
            );
            assert!(
                !reaches(&attrs, &demolisher, level, &target(gu(8.0) + 1.0), level),
                "facing {facing}"
            );
        }
    }

    /// `systems/combat.md > Range Measurement`: MinRange and a ground location are measured from the attacker's centre
    /// too, whichever way it faces. A deployed Artillery Rig (64 x 48 su, Range 12 and MinRange 3 grid units) reaches a
    /// Peacekeeper whose near edge is 192 su from its centre and not one 1 su nearer, and the ground 768 su off and not
    /// 1 su further.
    #[test]
    fn min_range_and_a_ground_location_are_from_the_centre() {
        use crate::defs::ObjectKind;
        let attrs = ObjectKind::ArtilleryRigDeployed
            .def()
            .unit
            .as_ref()
            .unwrap()
            .attack
            .unwrap();
        let level = Elevation::Level(0);
        let at = Vec2::new(1000.0, 1000.0);
        let target = |d: f32| Shape::silhouette(ObjectKind::Peacekeeper, at + Vec2::new(d + 13.5, 0.0), 0.0);
        let ground = |d: f32| at + Vec2::new(d, 0.0);
        for facing in [0.0, std::f32::consts::FRAC_PI_2] {
            let rig = Shape::silhouette(ObjectKind::ArtilleryRigDeployed, at, facing);
            assert!(reaches(&attrs, &rig, level, &target(gu(3.0)), level), "facing {facing}");
            assert!(
                !reaches(&attrs, &rig, level, &target(gu(3.0) - 1.0), level),
                "facing {facing}"
            );
            assert!(
                reaches_point(&attrs, &rig, level, ground(gu(12.0)), level),
                "facing {facing}"
            );
            assert!(
                !reaches_point(&attrs, &rig, level, ground(gu(12.0) + 1.0), level),
                "facing {facing}"
            );
        }
    }

    /// `systems/combat.md > AttackType`.
    #[test]
    fn only_the_attacks_that_can_miss_can_target_the_ground() {
        assert!(!can_target_ground(AttackType::FullyConnected(
            FullyConnectedSubtype::Ranged
        )));
        assert!(!can_target_ground(AttackType::FullyConnected(
            FullyConnectedSubtype::Melee
        )));
        assert!(!can_target_ground(AttackType::HeadDisjointed));
        assert!(can_target_ground(AttackType::TailDisjointed));
        assert!(can_target_ground(AttackType::DoublyDisjointed));
    }

    #[test]
    fn target_domains() {
        use Domain::{Air, Ground, Underground};
        let allowed = |attack| {
            [Ground, Air, Underground]
                .into_iter()
                .filter(|&d| domain_allows(attack, d))
                .collect::<Vec<_>>()
        };
        assert_eq!(allowed(TargetDomain::Ground), [Ground]);
        assert_eq!(allowed(TargetDomain::Air), [Air]);
        assert_eq!(allowed(TargetDomain::Universal), [Ground, Air, Underground]);
    }
}
