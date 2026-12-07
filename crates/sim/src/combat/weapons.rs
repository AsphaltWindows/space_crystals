//! The weapons a unit holds now ([`Weapons`]), and the accessors that pick one by what they are asked about: the
//! weapon for a target ([`Weapons::for_target`]), the one that can target the ground ([`Weapons::ground`]), the one
//! whose attack cycle runs ([`Weapons::cycling`]), and the domains they threaten together ([`Weapons::threat`]).
//! `systems/mechanics/multiple_weapons.md`: a unit has one or two weapons whose TargetDomains don't overlap
//! (`ruleset/check.rs`), its form's type's `UnitDef::attack` and `UnitDef::second_attack`. One attack sequence runs at
//! a time, with the weapon in the slot `AttackState::weapon` ([`Weapons::cycling`]); the sequence's target picks the
//! slot ([`Weapons::slot_for_target`], [`Weapons::ground_slot`]), and `combat::take_weapon` changes it.
//!
//! A view is a small `Copy` value of references, built for each read ([`super::weapons`]): no allocation. Its
//! weapons are by reference to their defs, or to the copies their Augmentations and buffs make, held by the caller in
//! [`WeaponSlots`].

use crate::defs::{AttackAttrs, Domain, TargetDomain};

use super::targeting::{can_target_ground, domain_allows};

/// The weapons in hand, as [`super::weapons`] makes them (with research and buffs applied), or as their form's type
/// has them ([`super::weapons_in_hand`]). Empty for an object without an attack ([`Weapons::NONE`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weapons<'a> {
    first: Option<&'a AttackAttrs>,
    /// `UnitDef::second_attack`: `None` for a unit with one weapon.
    second: Option<&'a AttackAttrs>,
    /// The slot whose attack cycle runs (`AttackState::weapon`), 0 for the first.
    hand: u8,
}

/// The copies [`super::weapons`] makes of the weapons its Augmentations or buffs change, each from its own; the view
/// borrows them.
#[derive(Debug, Default)]
pub struct WeaponSlots {
    first: Option<AttackAttrs>,
    second: Option<AttackAttrs>,
}

impl WeaponSlots {
    /// The slots of the first and the second weapon.
    pub(super) fn both(&mut self) -> (&mut Option<AttackAttrs>, &mut Option<AttackAttrs>) {
        (&mut self.first, &mut self.second)
    }
}

/// The domains a unit's weapons can hit together (`systems/combat.md > ValidTarget` 3): the union of what each
/// TargetDomain allows (`domain_allows`), so an Air weapon and a Ground one hit Air and Ground targets but not
/// Underground ones, as neither does alone. What the scans rank a threatening target by, and what a right-click
/// resolves an Attack by (`orders::Abilities::attack`). Empty without a weapon ([`Threat::NONE`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Threat(u8);

impl Threat {
    /// No domain: an object that attacks nothing.
    pub const NONE: Self = Threat(0);

    /// The bit of a target in `domain`.
    const fn bit(domain: Domain) -> u8 {
        match domain {
            Domain::Ground => 1,
            Domain::Air => 2,
            Domain::Underground => 4,
        }
    }

    /// The domains one weapon of TargetDomain `attack` hits (`domain_allows`).
    pub const fn of(attack: TargetDomain) -> Self {
        Threat(match attack {
            TargetDomain::Ground => Self::bit(Domain::Ground),
            TargetDomain::Air => Self::bit(Domain::Air),
            TargetDomain::Universal => {
                Self::bit(Domain::Ground) | Self::bit(Domain::Air) | Self::bit(Domain::Underground)
            }
        })
    }

    /// The domains either hits.
    #[must_use]
    pub const fn with(self, other: Threat) -> Self {
        Threat(self.0 | other.0)
    }

    /// Whether it hits a target in `domain`.
    #[inline]
    pub const fn hits(self, domain: Domain) -> bool {
        self.0 & Self::bit(domain) != 0
    }

    /// Whether the two share a domain: Universal shares every one.
    pub const fn overlaps(self, other: Threat) -> bool {
        self.0 & other.0 != 0
    }

    /// Whether it hits nothing.
    pub const fn is_none(self) -> bool {
        self.0 == 0
    }
}

impl<'a> Weapons<'a> {
    /// No weapon: an object without an attack, or a unit that may not attack now (`orders::world::Unit::weapons`).
    pub const NONE: Self = Self {
        first: None,
        second: None,
        hand: 0,
    };

    /// A view of one weapon, or of none.
    pub fn one(weapon: Option<&'a AttackAttrs>) -> Self {
        Self::two(weapon, None)
    }

    /// A view of a first weapon and a second (none without a first), the first in hand.
    pub fn two(first: Option<&'a AttackAttrs>, second: Option<&'a AttackAttrs>) -> Self {
        Self {
            first,
            second: second.filter(|_| first.is_some()),
            hand: 0,
        }
    }

    /// The same weapons with the one in `slot` in hand (`AttackState::weapon`).
    #[must_use]
    #[inline]
    pub fn in_hand(self, slot: u8) -> Self {
        Self { hand: slot, ..self }
    }

    /// The slot in hand (`AttackState::weapon`).
    #[inline]
    pub fn hand(self) -> u8 {
        self.hand
    }

    /// The weapon in `slot`, 0 for the first.
    #[inline]
    pub fn slot(self, slot: u8) -> Option<&'a AttackAttrs> {
        match slot {
            0 => self.first,
            1 => self.second,
            _ => None,
        }
    }

    /// Whether it holds two weapons, so that the target picks the one in hand.
    #[inline]
    pub fn two_held(self) -> bool {
        self.second.is_some()
    }

    /// Whether it holds any weapon.
    #[inline]
    pub fn armed(self) -> bool {
        self.first.is_some()
    }

    /// The weapon whose attack cycle runs (`AttackState`'s phases, its reload): the one in hand
    /// (`AttackState::weapon`).
    #[inline]
    pub fn cycling(self) -> Option<&'a AttackAttrs> {
        self.slot(self.hand)
    }

    /// The weapon whose Range reaches farthest (the first on a tie): what a scan for targets measures its reach by
    /// before it knows the candidate ([`Weapons::for_target`] then gives each one's).
    #[inline]
    pub fn farthest(self) -> Option<&'a AttackAttrs> {
        match (self.first, self.second) {
            (Some(first), Some(second)) if second.range > first.range => Some(second),
            (first, _) => first,
        }
    }

    /// The weapon for a target of domain `target`: the one whose TargetDomain takes it (`domain_allows`), else the
    /// first, whose checks then refuse the target (`orders::World::valid_target`), as a unit with one weapon does.
    #[inline]
    pub fn for_target(self, target: Domain) -> Option<&'a AttackAttrs> {
        self.slot(self.slot_for_target(target))
    }

    /// The slot of [`Weapons::for_target`].
    #[inline]
    pub fn slot_for_target(self, target: Domain) -> u8 {
        match self.second {
            Some(second)
                if !self.first.is_some_and(|w| domain_allows(w.target_domain, target))
                    && domain_allows(second.target_domain, target) =>
            {
                1
            }
            _ => 0,
        }
    }

    /// The weapon an Attack Ground fires (`systems/mechanics/multiple_weapons.md`): the one that can target the
    /// ground (`can_target_ground`), else the first, which the order's gate refuses ([`Weapons::targets_ground`]).
    #[inline]
    pub fn ground(self) -> Option<&'a AttackAttrs> {
        self.slot(self.ground_slot())
    }

    /// The slot of [`Weapons::ground`].
    #[inline]
    pub fn ground_slot(self) -> u8 {
        match self.second {
            Some(second)
                if !self.first.is_some_and(|w| can_target_ground(w.attack_type))
                    && can_target_ground(second.attack_type) =>
            {
                1
            }
            _ => 0,
        }
    }

    /// Whether one of its weapons can hit a target of domain `target` (`systems/combat.md > ValidTarget` 3).
    #[inline]
    pub fn can_hit(self, target: Domain) -> bool {
        self.iter().any(|w| domain_allows(w.target_domain, target))
    }

    /// Whether one of its weapons can target the ground (`can_target_ground`): it takes an Attack Ground.
    #[inline]
    pub fn targets_ground(self) -> bool {
        self.iter().any(|w| can_target_ground(w.attack_type))
    }

    /// The domains its weapons threaten together ([`Threat`]): empty without a weapon.
    #[inline]
    pub fn threat(self) -> Threat {
        self.iter()
            .fold(Threat::NONE, |threat, w| threat.with(Threat::of(w.target_domain)))
    }

    /// Each weapon it holds, in order.
    #[inline]
    pub fn iter(self) -> impl Iterator<Item = &'a AttackAttrs> {
        self.first.into_iter().chain(self.second)
    }
}

#[cfg(test)]
mod tests;
