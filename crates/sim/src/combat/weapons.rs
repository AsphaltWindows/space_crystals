//! The weapons a unit holds now ([`Weapons`]), and the accessors that pick one by what they are asked about: the
//! weapon for a target ([`Weapons::for_target`]), the one that can target the ground ([`Weapons::ground`]), the one
//! whose attack cycle runs ([`Weapons::cycling`]), and the domains they threaten together ([`Weapons::threat`]).
//! `systems/mechanics/multiple_weapons.md`: a unit has one or two weapons whose TargetDomains don't overlap. Every
//! unit holds one today, its form's (`super::weapons_in_hand`), so each accessor answers with it; a second weapon
//! plugs in as [`Weapons::second`], and each accessor's choice between the two is written out already.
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
    /// Always `None`: no unit holds a second weapon yet (module docs).
    second: Option<&'a AttackAttrs>,
}

/// The copies [`super::weapons`] makes of a weapon its Augmentations or buffs change, one per weapon; the view borrows
/// them.
#[derive(Debug, Default)]
pub struct WeaponSlots {
    first: Option<AttackAttrs>,
}

impl WeaponSlots {
    /// The slot of the first weapon.
    pub(super) fn first(&mut self) -> &mut Option<AttackAttrs> {
        &mut self.first
    }
}

impl<'a> Weapons<'a> {
    /// No weapon: an object without an attack, or a unit that may not attack now (`orders::world::Unit::weapons`).
    pub const NONE: Self = Self {
        first: None,
        second: None,
    };

    /// A view of one weapon, or of none.
    pub fn one(weapon: Option<&'a AttackAttrs>) -> Self {
        Self {
            first: weapon,
            second: None,
        }
    }

    /// Whether it holds any weapon.
    #[inline]
    pub fn armed(self) -> bool {
        self.first.is_some()
    }

    /// The weapon whose attack cycle runs (`AttackState`'s phases, its reload): the first, the only one today.
    #[inline]
    pub fn cycling(self) -> Option<&'a AttackAttrs> {
        self.first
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
        match self.second {
            Some(second) if !self.first.is_some_and(|w| domain_allows(w.target_domain, target)) => Some(second)
                .filter(|w| domain_allows(w.target_domain, target))
                .or(self.first),
            _ => self.first,
        }
    }

    /// The weapon an Attack Ground fires (`systems/mechanics/multiple_weapons.md`): the one that can target the
    /// ground (`can_target_ground`), else the first, which the order's gate refuses ([`Weapons::targets_ground`]).
    #[inline]
    pub fn ground(self) -> Option<&'a AttackAttrs> {
        match self.second {
            Some(second) if !self.first.is_some_and(|w| can_target_ground(w.attack_type)) => {
                Some(second).filter(|w| can_target_ground(w.attack_type)).or(self.first)
            }
            _ => self.first,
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

    /// The domains its weapons threaten together: the union of their TargetDomains (two that don't overlap make
    /// Universal). `None` without a weapon.
    #[inline]
    pub fn threat(self) -> Option<TargetDomain> {
        let first = self.first?.target_domain;
        Some(match self.second.map(|w| w.target_domain) {
            Some(second) if second != first => TargetDomain::Universal,
            _ => first,
        })
    }

    /// Each weapon it holds, in order.
    #[inline]
    pub fn iter(self) -> impl Iterator<Item = &'a AttackAttrs> {
        self.first.into_iter().chain(self.second)
    }
}

#[cfg(test)]
mod tests;
