//! The Relay: `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`, and the armed Prism of
//! `factions/syndicate/units/prism.md`. Shaped by the defs: a unit whose type has the relaying part
//! (`UnitDef::relaying`, [`RelayingDef`]: the deployed Laser Battery's) relays through its owner's units whose type has
//! the relay part (`UnitDef::relay`, [`RelayDef`]: the Prism's). Nothing here names a type.
//!
//! - **The order** (`OrderKind::Relay`, `orders::relay`): the gate gives it to the units with the relaying part
//!   ([`check`]) if its target is reachable from every one of them ([`reachable`]): from a Prism within the unit's
//!   reach, then from Prism to Prism, each link within link range (a breadth-first search). Otherwise it is
//!   [`Reject::RelayUnreachable`]. A unit with no Prism within its reach reaches none, and no relay targets are
//!   highlighted.
//! - **The search sees** the owner's Prisms not in stasis (`factions/syndicate/units/laser_battery.md > Relay
//!   (ability, deployed only) > A Prism in stasis`): a Prism in stasis is no link, no target and not reachable.
//! - **The chain** ([`step`], each tick right before phase 5e, from the positions 5d left): each relaying unit locks
//!   onto its nearest Prism that the target can be reached from, and its beam follows the search's shortest path from
//!   there to the target ([`Relay::Lock`]). The lock is kept while it holds ([`holds`]): its first Prism within the
//!   unit's reach, each next linked to the one before, each still there, its owner's and not in stasis, its last the
//!   order's target; a shorter path found meanwhile, or a Prism's stasis ending, changes nothing. When it breaks (a
//!   Prism on it destroyed or put in stasis, a link out of range, or a Relay to another target) the unit re-locks as
//!   above, onto another path if one is left (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed
//!   only) > Chain breaks`). With none left, the target among them, the order ends and the unit goes back to its
//!   deployed behaviour, each unit on its own; nothing resumes after.
//! - **The armed Prism** ([`Relay::Armed`]): the target of at least one chain. It attacks with its relay part's attack
//!   ([`armed_weapon`], through `combat::weapons`), anything its owner sees within its Range, ground or air. It picks
//!   its targets as a structure does (`combat::structures::pick`), except while an Attack order directs it
//!   ([`picks_own`]: a specific target given to it). Each of its surges deals the sum of its relaying units' own
//!   surges, each worked out from that unit's own charge, Amplify's mark included, and its base damage with its
//!   owner's research ([`Feed`], `crate::surge::next`). Each unit's share is spent from its own pool
//!   (`crate::surge::spend`, `combat::step`).
//! - **Locked in** ([`locked_in`]): a relaying unit makes no attack of its own (its weapon is held, `orders::run`,
//!   `combat::step`). It takes no order but a Stop, which ends the relay, or another Relay ([`allows`],
//!   [`Reject::Relaying`]). It takes Amplify only while the Prism it relays to has an active target ([`check_amplify`],
//!   [`Reject::NoRelayTarget`]).
//! - **Ranges**: a relaying unit's reach is its weapon's Range with its owner's research (`combat::cycling_weapon`;
//!   research raising the Range raises the reach), measured from its centre as that weapon's is (`systems/combat.md >
//!   Range Measurement`), a Prism exempt from the ElevationModifier as it flies; it takes the nearest Prism, measured
//!   so, that leads to the target. Prism to Prism is centre to centre, within both link ranges with their owner's
//!   research (`tech_effects::link`: Precision Collimators, `factions/syndicate/structures/optics_lab.md > Research`,
//!   from its completion). `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > The relay`.
//! - **Cost**: [`step`] passes once over the objects. The search runs only for a group (an owner and a target) with a
//!   unit whose lock doesn't hold, once per group.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::augmentation::Research;
use crate::combat::AttackState;
use crate::defs::{AttackAttrs, ObjectKind, RelayDef, RelayingDef};
use crate::elevation::Elevation;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::orders::OrderKind;
use crate::shape::Shape;
use crate::sim::Reject;
use crate::surge;
use crate::units::gu;

/// An object's part in a relay (`Object::relay`), checked each tick ([`step`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Relay {
    /// A relaying unit's lock: the Prisms its beam goes through, the one it locked onto first, the target last.
    Lock(Vec<ObjectId>),
    /// An armed Prism: the units relaying to it, in id order.
    Armed(Vec<ObjectId>),
}

impl StateHash for Relay {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Relay::Lock(chain) => {
                h.tag(0);
                chain.hash(h);
            }
            Relay::Armed(units) => {
                h.tag(1);
                units.hash(h);
            }
        }
    }
}

/// The relaying part of `kind`'s type, if it has one.
pub fn relaying_of(kind: ObjectKind) -> Option<&'static RelayingDef> {
    kind.def().unit.as_ref()?.relaying.as_ref()
}

/// The relay part of `kind`'s type, if it has one: a Prism's.
pub fn relay_of(kind: ObjectKind) -> Option<&'static RelayDef> {
    kind.def().unit.as_ref()?.relay.as_ref()
}

/// Whether `o` is a relaying unit, locked in (module docs).
pub fn locked_in(o: &Object) -> bool {
    matches!(o.relay, Some(Relay::Lock(_)))
}

/// Whether `o` is an armed Prism (module docs).
pub fn armed(o: &Object) -> bool {
    matches!(o.relay, Some(Relay::Armed(_)))
}

/// The objects `o`'s relay names: a relaying unit's chain, an armed Prism's units.
pub fn references(o: &Object) -> &[ObjectId] {
    match &o.relay {
        Some(Relay::Lock(ids) | Relay::Armed(ids)) => ids,
        None => &[],
    }
}

/// The attack of `o` while it is an armed Prism: its relay part's (`combat::weapons`).
pub(crate) fn armed_weapon(o: &Object) -> Option<&'static AttackAttrs> {
    if !armed(o) {
        return None;
    }
    relay_of(o.kind).map(|relay| &relay.attack)
}

/// Whether a relaying unit takes an order of `kind`: a Stop, which ends the relay, or another Relay
/// (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`).
pub fn allows(kind: OrderKind) -> bool {
    matches!(kind, OrderKind::Stop | OrderKind::Relay { .. })
}

/// Whether `o` is an armed Prism that picks its own targets: one that no Attack order directs.
pub(crate) fn picks_own(o: &Object) -> bool {
    let directed = (o.orders.as_ref().and_then(|orders| orders.current.as_ref()))
        .is_some_and(|active| matches!(active.order.kind, OrderKind::Attack(_)));
    armed(o) && !directed
}

/// Whether `o` has an active target: what it engages (`AttackState::target`).
fn has_target(o: &Object) -> bool {
    o.attack.as_ref().is_some_and(|attack| attack.target.is_some())
}

/// A Prism of the player's, as the search sees it.
struct Node {
    id: ObjectId,
    pos: Vec2,
    /// Its shape, which a relaying unit's reach is measured to, from the unit's centre.
    shape: Shape,
    /// Its link range with its owner's research (`crate::tech_effects::link`), space units.
    link: f32,
}

/// `o` as a Prism of `owner`'s that the search sees: one of its, not in stasis (module docs).
fn node(o: &Object, owner: PlayerId, research: Research) -> Option<Node> {
    if o.owner != Some(owner) || crate::stasis::holds(o) {
        return None;
    }
    let relay = relay_of(o.kind)?;
    Some(Node {
        id: o.id,
        pos: o.pos,
        shape: Shape::of(o),
        link: gu(relay.link_range + crate::tech_effects::link(research, Some(owner), o.kind)),
    })
}

/// The Prisms of `owner` that the search sees, in id order.
fn prisms(objects: &BTreeMap<ObjectId, Object>, owner: PlayerId, research: Research) -> Vec<Node> {
    objects.values().filter_map(|o| node(o, owner, research)).collect()
}

/// Whether Prisms `a` and `b` are linked: each within the other's link range.
fn linked(a: &Node, b: &Node) -> bool {
    a.pos.distance(b.pos) <= a.link.min(b.link)
}

/// The breadth-first search through `nodes` from those marked in `from`: every Prism reached, and for each the one it
/// was reached from (itself for a start).
fn search(nodes: &[Node], from: impl Iterator<Item = usize>) -> Vec<Option<usize>> {
    let mut parent = vec![None; nodes.len()];
    let mut queue = std::collections::VecDeque::new();
    for i in from {
        if parent[i].is_none() {
            parent[i] = Some(i);
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        for j in 0..nodes.len() {
            if parent[j].is_none() && linked(&nodes[i], &nodes[j]) {
                parent[j] = Some(i);
                queue.push_back(j);
            }
        }
    }
    parent
}

/// A relaying unit's reach (module docs): its weapon's Range with its owner's research, from its shape.
struct Reach {
    shape: Shape,
    attrs: AttackAttrs,
}

impl Reach {
    /// `o`'s, if its type relays and it holds a weapon.
    fn of(o: &Object, research: Research) -> Option<Reach> {
        relaying_of(o.kind)?;
        Some(Reach {
            shape: Shape::of(o),
            attrs: crate::combat::cycling_weapon(o, research)?,
        })
    }

    /// How far `node` is from the unit, space units: from its centre to the node's nearest point (`Shape::range_to`),
    /// as a range the design measures like a weapon's but no attack has (`systems/combat.md > Range Measurement`).
    fn distance(&self, node: &Node) -> f32 {
        self.shape.range_to(&node.shape)
    }

    /// Whether `node` is within it, as its weapon's Range is measured (`systems/combat.md > Range Measurement`): a
    /// Prism flies, exempt from the ElevationModifier (`crate::elevation`).
    fn reaches(&self, node: &Node) -> bool {
        let exempt = Elevation::Exempt;
        crate::combat::targeting::within_range(&self.attrs, self.distance(node), exempt, exempt)
    }
}

/// Whether the relaying unit `o` reaches `prism`, a Prism of its owner's that the search sees, as the search's first
/// link (module docs). What the relay invariant checks a lock's first Prism by.
pub(crate) fn reaches(o: &Object, prism: &Object, research: Research) -> bool {
    let (Some(owner), Some(reach)) = (o.owner, Reach::of(o, research)) else {
        return false;
    };
    node(prism, owner, research).is_some_and(|node| reach.reaches(&node))
}

/// Whether Prisms `a` and `b`, both of `a`'s owner's and seen by the search, are linked with that owner's research
/// (module docs). What the relay invariant checks a lock's next links by.
pub(crate) fn links(a: &Object, b: &Object, research: Research) -> bool {
    let Some(owner) = a.owner else {
        return false;
    };
    match (node(a, owner, research), node(b, owner, research)) {
        (Some(a), Some(b)) => linked(&a, &b),
        _ => false,
    }
}

/// The Prisms within `reach`, none without one.
fn within_reach<'a>(reach: &'a Option<Reach>, nodes: &'a [Node]) -> impl Iterator<Item = usize> + 'a {
    (0..nodes.len()).filter(move |&i| reach.as_ref().is_some_and(|reach| reach.reaches(&nodes[i])))
}

/// Whether the relaying unit `o`'s lock `chain` still holds toward `target` (module docs): its first Prism within
/// `o`'s reach, each next linked to the one before, each a Prism of `owner`'s that the search sees, its last `target`.
fn holds(
    objects: &BTreeMap<ObjectId, Object>,
    o: &Object,
    owner: PlayerId,
    target: ObjectId,
    chain: &[ObjectId],
    research: Research,
) -> bool {
    if chain.last() != Some(&target) {
        return false;
    }
    let mut before: Option<Node> = None;
    for id in chain {
        let Some(node) = objects.get(id).and_then(|prism| node(prism, owner, research)) else {
            return false;
        };
        let held = match &before {
            None => Reach::of(o, research).is_some_and(|reach| reach.reaches(&node)),
            Some(before) => linked(before, &node),
        };
        if !held {
            return false;
        }
        before = Some(node);
    }
    true
}

/// The Prisms of `owner`'s that `units` can relay to, in id order: those reachable from every one of them (module
/// docs), none if one of them can't relay. What the client highlights for the Relay command.
pub(crate) fn reachable(
    objects: &BTreeMap<ObjectId, Object>,
    owner: PlayerId,
    units: &[ObjectId],
    research: Research,
) -> Vec<ObjectId> {
    let nodes = prisms(objects, owner, research);
    let mut all = vec![!units.is_empty(); nodes.len()];
    for id in units {
        let Some(o) = objects.get(id).filter(|o| relaying_of(o.kind).is_some()) else {
            return Vec::new();
        };
        let reached = search(&nodes, within_reach(&Reach::of(o, research), &nodes));
        for (keep, reached) in all.iter_mut().zip(reached) {
            *keep &= reached.is_some();
        }
    }
    (nodes.iter().zip(all))
        .filter(|(_, keep)| *keep)
        .map(|(node, _)| node.id)
        .collect()
}

/// The gate's Relay to `prism` (`Sim::check_order`): the units of `units` whose type relays take it
/// ([`Reject::LacksAbility`] if none does), if `prism` is reachable from every one of them
/// ([`Reject::RelayUnreachable`]).
pub(crate) fn check(
    objects: &BTreeMap<ObjectId, Object>,
    player: PlayerId,
    units: Vec<ObjectId>,
    prism: ObjectId,
    research: Research,
) -> Result<Vec<ObjectId>, Reject> {
    let relaying: Vec<ObjectId> = (units.into_iter())
        .filter(|id| objects.get(id).is_some_and(|o| relaying_of(o.kind).is_some()))
        .collect();
    if relaying.is_empty() {
        return Err(Reject::LacksAbility);
    }
    if reachable(objects, player, &relaying, research)
        .binary_search(&prism)
        .is_err()
    {
        return Err(Reject::RelayUnreachable(prism));
    }
    Ok(relaying)
}

/// The gate's Amplify (`Sim::check_ability`): of `units`, which have it, a relaying unit takes it only while the Prism
/// it relays to has an active target; the others always. [`Reject::NoRelayTarget`] if none takes it.
pub(crate) fn check_amplify(
    objects: &BTreeMap<ObjectId, Object>,
    units: Vec<ObjectId>,
) -> Result<Vec<ObjectId>, Reject> {
    let takes = |o: &Object| match &o.relay {
        Some(Relay::Lock(chain)) => (chain.last()).and_then(|id| objects.get(id)).is_some_and(has_target),
        _ => true,
    };
    let units: Vec<ObjectId> = (units.into_iter())
        .filter(|id| objects.get(id).is_some_and(takes))
        .collect();
    match units.is_empty() {
        true => Err(Reject::NoRelayTarget),
        false => Ok(units),
    }
}

/// An armed Prism's next surge ([`step`], `combat::step`): the sum of its relaying units' surges.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Feed {
    pub prism: ObjectId,
    pub damage: f32,
    /// Each relaying unit with what its own surge uses of its charge (`crate::surge::used`).
    pub used: Vec<(ObjectId, u32)>,
}

/// The current order of `o`, if it has one.
fn current(o: &Object) -> Option<OrderKind> {
    Some(o.orders.as_ref()?.current.as_ref()?.order.kind)
}

/// The relay step, right before phase 5e (module docs): every relaying unit's chain from the positions 5d left, its
/// lock or, broken, the end of its order; every armed Prism, which gets an attack state as it is armed and loses it
/// as it is disarmed (a type with no attack of its own); and their surges, for 5e, in the armed Prisms' id order.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, first_new: ObjectId, research: Research) -> Vec<Feed> {
    let mut relays: Vec<(PlayerId, ObjectId, ObjectId)> = Vec::new();
    let mut before: Vec<ObjectId> = Vec::new();
    for (&id, o) in objects.range(..first_new) {
        if o.relay.is_some() {
            before.push(id);
        }
        // One in stasis or disabled relays nothing, its order kept for afterwards (`crate::acts::held`).
        if let (Some(owner), Some(OrderKind::Relay { prism })) = (o.owner, current(o))
            && !crate::acts::held(o)
        {
            relays.push((owner, prism, id));
        }
    }
    if relays.is_empty() && before.is_empty() {
        return Vec::new();
    }
    relays.sort_unstable();
    let mut now: BTreeMap<ObjectId, Relay> = BTreeMap::new();
    let mut broken = Vec::new();
    let mut nodes: Option<(PlayerId, Vec<Node>)> = None;
    for group in relays.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        let (owner, target) = (group[0].0, group[0].1);
        // The search from the target, run once one of the group's units has no lock that holds.
        let mut toward: Option<Vec<Option<usize>>> = None;
        for &(.., unit) in group {
            let o = &objects[&unit];
            let mut arm = |lock: Vec<ObjectId>| {
                match now.entry(target).or_insert_with(|| Relay::Armed(Vec::new())) {
                    Relay::Armed(units) => units.push(unit),
                    Relay::Lock(_) => {}
                }
                now.insert(unit, Relay::Lock(lock));
            };
            if let Some(Relay::Lock(chain)) = &o.relay
                && holds(objects, o, owner, target, chain, research)
            {
                arm(chain.clone());
                continue;
            }
            if nodes.as_ref().is_none_or(|(of, _)| *of != owner) {
                nodes = Some((owner, prisms(objects, owner, research)));
            }
            let Some((_, nodes)) = &nodes else {
                continue;
            };
            let toward = toward.get_or_insert_with(|| match nodes.iter().position(|node| node.id == target) {
                Some(t) => search(nodes, std::iter::once(t)),
                None => vec![None; nodes.len()],
            });
            let reach = Reach::of(o, research);
            let gap = |i: usize| reach.as_ref().map_or(f32::INFINITY, |reach| reach.distance(&nodes[i]));
            let nearest = within_reach(&reach, nodes)
                .filter(|&i| toward[i].is_some())
                .min_by(|&i, &j| gap(i).total_cmp(&gap(j)));
            let Some(mut i) = nearest else {
                broken.push(unit);
                continue;
            };
            let mut chain = vec![nodes[i].id];
            while let Some(next) = toward[i].filter(|&next| next != i) {
                chain.push(nodes[next].id);
                i = next;
            }
            arm(chain);
        }
    }
    for id in before.into_iter().filter(|id| !now.contains_key(id)) {
        if let Some(o) = objects.get_mut(&id) {
            if armed(o) && o.def().unit.is_some() && !crate::combat::weapons_of(o.kind).armed() {
                o.attack = None;
            }
            o.relay = None;
        }
    }
    for unit in broken {
        if let Some(orders) = objects.get_mut(&unit).and_then(|o| o.orders.as_mut()) {
            orders.current = None;
        }
    }
    let mut feeds = Vec::new();
    for (id, relay) in now {
        if let Relay::Armed(units) = &relay {
            let mut feed = Feed {
                prism: id,
                damage: 0.0,
                used: Vec::new(),
            };
            for unit in units {
                let o = &objects[unit];
                if let Some(def) = surge::of_kind(o.kind) {
                    // Its base damage with its owner's research, as its own surge's (`crate::combat::weapons`).
                    let base = crate::combat::cycling_weapon(o, research).map_or(0.0, |attrs| attrs.damage);
                    let surge = surge::next(o, &def, base);
                    feed.damage += surge.damage;
                    feed.used.push((*unit, surge.used));
                }
            }
            feeds.push(feed);
        }
        if let Some(o) = objects.get_mut(&id) {
            if matches!(relay, Relay::Armed(_)) && o.attack.is_none() {
                o.attack = Some(AttackState::default());
            }
            o.relay = Some(relay);
        }
    }
    feeds
}

/// The removal path (`Sim::remove_objects`): a lock through an object that is gone is dropped, the next [`step`]
/// finding the chain again or ending the order, and an armed Prism forgets the units that are gone.
pub(crate) fn forget(o: &mut Object, is_gone: &impl Fn(ObjectId) -> bool) {
    match &mut o.relay {
        Some(Relay::Lock(chain)) if chain.iter().any(|&id| is_gone(id)) => o.relay = None,
        Some(Relay::Armed(units)) => units.retain(|&id| !is_gone(id)),
        _ => {}
    }
}

/// `Object::relay` as a capability (`crate::sim::capabilities`): none on a new object.
pub(crate) struct RelayCapability;

impl cap::Capability for RelayCapability {
    fn tags(&self) -> &'static [u8] {
        &[32]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 32, &o.relay);
    }

    /// Its relay ends: the relay step finds it again from its orders, which a change of kind ends.
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, _change: &cap::KindChange) {
        o.relay = None;
    }

    /// A relay through an object that is gone.
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        self::forget(o, &|id| gone.is(id));
    }

    fn invariant(&self, sim: &cap::Sim, checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::relays::relays(sim, checks.dropped)
    }
}

#[cfg(test)]
mod tests;
