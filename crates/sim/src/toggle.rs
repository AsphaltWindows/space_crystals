//! A mode toggle (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`): a unit with two forms, a type
//! each, that a press switches between, implemented once from its def ([`ModeToggleDef`]): the Peacekeeper's Riot
//! Shield (`crate::riot_shield`, [`MidSwitch::Reverse`]) and the Legionnaires' Weapon Conversion (`crate::conversion`,
//! [`MidSwitch::FinishThenBack`]).
//!
//! - **The press** ([`pressed`]; `factions/colonists/units/weapon_conversion.md > A toggle sets a target form`,
//!   `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`): the unit switches its type at the press to
//!   the form the press asks for, the other one for a Convert ([`ToggleCommand::Flip`]), the one a Raise or a Lower
//!   Shield names ([`ToggleCommand::PerForm`]). A press for the type the unit has already changes nothing. Its type is
//!   the form it works toward, and its [`ModeToggle`] (`Object::mode_toggle`) the form it is in
//!   (`docs/architecture/object-model-state.md > Object model > Type and form`).
//! - **The work** ([`step`], the Modes step): the unit's state goes toward its type, a tick at a time. A switch that
//!   hasn't begun waits while the unit is Firing or in Cooldown (`combat::mid_attack`, [`toward`]): it is deferred,
//!   not rejected. Pressed again mid-switch, a [`MidSwitch::Reverse`] toggle goes back from the point it has reached,
//!   and a [`MidSwitch::FinishThenBack`] one runs its switch to the end and then switches back.
//! - **The effects** (`Between`, `FormAllows`): a unit all the way in its type's form has what that form allows
//!   ([`ModeToggleDef::at`]); otherwise what the def allows between forms ([`ModeToggleDef::between`]): its speed
//!   ([`speed_factor`], [`holds_still`]), the damage it takes ([`damage_factor`]) and whether it engages
//!   ([`allows_attack`]). Which orders it takes follows its type at once ([`takes_attack_orders`]).
//! - **The Tech gate** (`core/tech_and_research.md > Tech Gates`; [`ModeToggleDef::gate`]): a press toward the second
//!   form needs the gate's technology, checked at each press by the command gate ([`gate`], `Sim::check_ability`),
//!   with no state of its own, so a technology completed later lets the next press of every unit through.
//!
//! What only one kind of toggle has, it has from its `MidSwitch`, as the design's parameter gives it:
//! - a reversible switch is a point on one way between the two forms (`ModeToggle::done` from `forms[0]`), whose
//!   new form's effects apply in the tick it gets there; it keeps its weapon, which both forms share, so its form is
//!   its type ([`form`]);
//! - a switch that runs to its end changes the weapon: it starts with the new weapon's attack sequence ready
//!   (`start`), and the unit has its new form, and fights with it, from the Modes step after the switch's last tick.
//!   With [`ModeToggleDef::keeps_reloads`], each weapon keeps its own reload instead (`crate::kept_reloads`): the old
//!   weapon's reload under way as the switch starts runs on while it is away, and the new weapon, in hand at the
//!   switch's end, reloads for what is left of its own, if any.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::combat;
use crate::command::Ability;
use crate::conversion::Conversion;
use crate::defs::{BetweenSpeed, MidSwitch, ModeToggleDef, ObjectKind, Tech, ToggleCommand};
use crate::ids::ObjectId;
use crate::kept_reloads::{self, Clock, Weapon};
use crate::object::Object;
use crate::riot_shield::RiotShield;
use crate::sim::capabilities as cap;

/// What a press asks of a unit with two forms (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// The other form: a Convert.
    Flip,
    /// This form: a raise of the Riot Shield (its raised type) or a lowering (its lowered type).
    To(ObjectKind),
}

/// The other one of a unit's two `forms`, for one of type `kind`; `None` if `kind` is neither.
pub fn other(forms: [ObjectKind; 2], kind: ObjectKind) -> Option<ObjectKind> {
    let [a, b] = forms;
    if kind == a {
        Some(b)
    } else if kind == b {
        Some(a)
    } else {
        None
    }
}

/// The type a unit of type `kind`, whose two forms are `forms`, switches to at `press` (module docs): `None` when it is
/// that type already, so that the press changes nothing, and for a type that is neither form.
pub fn pressed(forms: [ObjectKind; 2], kind: ObjectKind, press: Press) -> Option<ObjectKind> {
    let other = other(forms, kind)?;
    let target = match press {
        Press::Flip => other,
        Press::To(form) => form,
    };
    (target != kind).then_some(target)
}

/// Where a unit's own state stands toward its type in a Modes step (module docs, [`toward`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Toward {
    /// It is at the type: the change is over.
    There,
    /// A change that hasn't begun, held back by the unit's shot: it begins in the first Modes step after the
    /// Cooldown's last tick.
    Waits,
    /// It goes on toward the type, or begins to.
    Goes,
}

/// Where `o`'s own state stands toward its type (module docs): `there` if it is at the type; else it waits if its
/// change hasn't `begun` and `o` is Firing or in Cooldown, and goes on otherwise.
pub fn toward(o: &Object, there: bool, begun: bool) -> Toward {
    if there {
        Toward::There
    } else if !begun && combat::mid_attack(o) {
        Toward::Waits
    } else {
        Toward::Goes
    }
}

/// A unit's mode toggle (module docs): the form it is in, as a switch from `from`, `done` ticks along toward the other
/// form. The form it works toward is its type.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeToggle {
    /// The form at `done` 0: always `ModeToggleDef::forms[0]` for a reversible switch, whose state is a point between
    /// the two forms; the form the unit is in, whose weapon it fights with, for one that runs to its end.
    pub from: ObjectKind,
    /// The ticks of the switch done from `from`, up to `ModeToggleDef::ticks`: a reversible switch is all the way in
    /// the other form there; one that runs to its end is in its last tick there, and in the other form from the next
    /// Modes step on. 0 while none has begun.
    pub done: u32,
}

impl ModeToggle {
    /// The state of a unit of `kind`, whose type carries `def`, all the way in its type's form: what it starts with
    /// when it comes into the game.
    pub fn at_rest(kind: ObjectKind, def: &ModeToggleDef) -> Self {
        match def.mid_switch {
            MidSwitch::Reverse => ModeToggle {
                from: def.forms[0],
                done: if kind == def.forms[1] { def.ticks } else { 0 },
            },
            MidSwitch::FinishThenBack => ModeToggle { from: kind, done: 0 },
        }
    }
}

/// The mode toggle of `o`'s type, if it has one.
pub fn def_of(o: &Object) -> Option<&'static ModeToggleDef> {
    def_of_kind(o.kind)
}

/// The mode toggle of type `kind`, if it has one.
pub fn def_of_kind(kind: ObjectKind) -> Option<&'static ModeToggleDef> {
    kind.def().unit.as_ref()?.mode_toggle.as_ref()
}

/// `o`'s toggle and its def, if its type has one: one without a state of its own (an object built by hand) is all
/// the way in its type's form.
fn state(o: &Object) -> Option<(ModeToggle, &'static ModeToggleDef)> {
    let def = def_of(o)?;
    Some((o.mode_toggle.unwrap_or_else(|| ModeToggle::at_rest(o.kind, def)), def))
}

/// Where a toggle is in the world (module docs): all the way in a form, or between the two.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Place {
    At(ObjectKind),
    Between,
}

fn place(toggle: ModeToggle, def: &ModeToggleDef) -> Place {
    let ModeToggle { from, done } = toggle;
    match def.mid_switch {
        MidSwitch::Reverse if done == 0 => Place::At(from),
        MidSwitch::Reverse if done >= def.ticks => Place::At(other(def.forms, from).unwrap_or(from)),
        MidSwitch::Reverse => Place::Between,
        MidSwitch::FinishThenBack if done > 0 => Place::Between,
        MidSwitch::FinishThenBack => Place::At(from),
    }
}

/// What `form` allows all the way in it, if it is one of `def`'s forms.
fn allows_at(def: &ModeToggleDef, form: ObjectKind) -> Option<crate::defs::FormAllows> {
    let at = def.forms.iter().position(|&f| f == form)?;
    Some(def.at[at])
}

/// What `o`'s form allows if it is all the way in its type's form (module docs); `None` between forms, and while a
/// switch that hasn't begun waits.
fn settled(o: &Object, toggle: ModeToggle, def: &ModeToggleDef) -> Option<crate::defs::FormAllows> {
    match place(toggle, def) {
        Place::At(form) if form == o.kind => allows_at(def, form),
        _ => None,
    }
}

/// The form `o` has in the world now (module docs): the one whose weapon it fights with, and that the client draws:
/// for a switch that runs to its end, the one it switches from until it is over; else its type.
pub fn form(o: &Object) -> ObjectKind {
    form_of(o.kind, o.mode_toggle.as_ref())
}

/// The form of a unit of type `kind` whose toggle is `toggle` ([`form`]).
pub fn form_of(kind: ObjectKind, toggle: Option<&ModeToggle>) -> ObjectKind {
    match (def_of_kind(kind), toggle) {
        (Some(def), Some(toggle)) if def.mid_switch == MidSwitch::FinishThenBack => toggle.from,
        _ => kind,
    }
}

/// Whether `o` holds still between its forms (`BetweenSpeed::Still`): it neither moves nor turns nor fires; it stays
/// fully attackable. A switch that waits for its attack hasn't begun.
pub fn holds_still(o: &Object) -> bool {
    state(o)
        .is_some_and(|(toggle, def)| place(toggle, def) == Place::Between && def.between.speed == BetweenSpeed::Still)
}

/// Whether `o` has a switch to its type that hasn't begun: it is all the way in its other form.
pub fn waits(o: &Object) -> bool {
    state(o).is_some_and(|(toggle, def)| matches!(place(toggle, def), Place::At(form) if form != o.kind))
}

/// Whether `o`'s toggle lets it engage now (module docs): what its form allows all the way in its type's form, what
/// the def allows otherwise (`Between::engages`); true for objects without one. What the unit does in the world asks
/// it: the behaviours, auto-targeting and phase 5e. Which orders it takes is its type's ([`takes_attack_orders`]).
pub fn allows_attack(o: &Object) -> bool {
    state(o).is_none_or(|(toggle, def)| settled(o, toggle, def).map_or(def.between.engages, |at| at.attacks))
}

/// Whether a unit of type `kind` takes Attack orders (module docs): every type but a form that doesn't attack, the
/// Peacekeeper (Shielded). The gate (`Sim::validate`), the default command (`orders::resolution::Abilities`) and the
/// client's panel and right-click ask it, through `combat::takes_attack_orders`, which also wants a weapon.
pub fn takes_attack_orders(kind: ObjectKind) -> bool {
    def_of_kind(kind).is_none_or(|def| allows_at(def, kind).is_none_or(|at| at.attacks))
}

/// The pre-armor multiplier `o`'s toggle gives the hits against it (`combat::pre_armor_multiplier`): its form's all the
/// way in its type's form, the def's between forms (`Between::damage_factor`); 1 for objects without one.
pub fn damage_factor(o: &Object) -> f32 {
    match state(o) {
        Some((toggle, def)) => settled(o, toggle, def).map_or(def.between.damage_factor, |at| at.damage_factor),
        None => 1.0,
    }
}

/// The `Mover::speed_factor` `o`'s toggle gives it (module docs): it moves at the MaxSpeed of the form it is in, or
/// at the def's between forms (`Between::speed`), whatever its type: the factor is the ratio of that MaxSpeed to its
/// type's, 0 for one that holds still. 1 for an object without one.
pub fn speed_factor(o: &Object) -> f32 {
    let Some((toggle, def)) = state(o) else {
        return 1.0;
    };
    let max_speed = |kind: ObjectKind| kind.def().unit.as_ref().map_or(0.0, |unit| unit.movement.max_speed());
    let moves_as = match (place(toggle, def), def.between.speed) {
        (Place::At(form), _) => form,
        (Place::Between, BetweenSpeed::Of(kind)) => kind,
        (Place::Between, BetweenSpeed::Still) => return 0.0,
    };
    let own = max_speed(o.kind);
    if own > 0.0 && moves_as != o.kind {
        max_speed(moves_as) / own
    } else {
        1.0
    }
}

/// The type a unit of type `kind` becomes at a Convert (`ToggleCommand::Flip`): its other form, if it has one
/// (`factions/colonists/units/legionnaire_sabre.md > ObjectInterfaceState`;
/// `factions/colonists/units/legionnaire_rifle.md > ObjectInterfaceState`).
pub fn converts_to(kind: ObjectKind) -> Option<ObjectKind> {
    let def = def_of_kind(kind).filter(|def| def.command == ToggleCommand::Flip)?;
    pressed(def.forms, kind, Press::Flip)
}

/// The technology a press of `ability` by a unit of type `kind` needs (module docs): its toggle's gate, for a press
/// toward the second form (a raise of the shield, whatever the shield is doing; a Convert from the first form).
/// `None` for a press toward the first form, which is never gated, and for an ungated toggle or another ability.
pub fn gate(kind: ObjectKind, ability: Ability) -> Option<Tech> {
    gate_of(def_of_kind(kind)?, kind, ability)
}

/// [`gate`], of toggle `def` on a unit of type `kind`.
fn gate_of(def: &ModeToggleDef, kind: ObjectKind, ability: Ability) -> Option<Tech> {
    let tech = def.gate?;
    let toward = match (ability, def.command) {
        (Ability::RiotShield { raise }, ToggleCommand::PerForm) => def.forms[usize::from(raise)],
        (Ability::Convert, ToggleCommand::Flip) => other(def.forms, kind)?,
        _ => return None,
    };
    (toward == def.forms[1]).then_some(tech)
}

/// The type a unit of type `kind` becomes at a command per form (`ToggleCommand::PerForm`): the second form for a
/// raise (`raise`), the first for a lowering. `None` for a type without one, and when it is that type already: the
/// press changes nothing.
pub fn toggled_kind(kind: ObjectKind, raise: bool) -> Option<ObjectKind> {
    let def = def_of_kind(kind).filter(|def| def.command == ToggleCommand::PerForm)?;
    pressed(def.forms, kind, Press::To(def.forms[usize::from(raise)]))
}

/// A press is about to switch `o`'s type (`Sim::use_ability`, before `Sim::change_kind`): the state it is in stays,
/// now one its type may no longer be. Nothing for a unit that has a state of its own already.
pub(crate) fn hold(o: &mut Object) {
    if o.mode_toggle.is_none() {
        o.mode_toggle = state(o).map(|(toggle, _)| toggle);
    }
}

/// `o`'s speed follows its type and its toggle ([`speed_factor`]), after a press or a tick of the switch. The toggle is
/// the only mode that sets the speed of a unit that carries one. Nothing for an object without one.
pub(crate) fn settle(o: &mut Object) {
    if o.mode_toggle.is_none() {
        return;
    }
    let factor = speed_factor(o);
    if let Some(mover) = &mut o.mover {
        mover.speed_factor = factor;
    }
}

/// The toggles' part of the Modes step: on each object before `first_new`, in id order
/// (`docs/architecture/tick-pipeline.md > Tick pipeline`: one created this tick starts in the next), the switch goes a
/// tick further toward its unit's type (module docs, [`step_one`]).
/// `clock` times the weapons' kept reloads.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, first_new: ObjectId, clock: Clock) {
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        step_one(o, clock);
    }
}

/// [`step`]'s tick for one object, `o`, if it has a toggle: a reversible switch goes one tick toward its type's form,
/// but for one that waits for the unit's shot; one that runs to its end takes its next tick, or, its ticks done,
/// gives the unit its other form; then, if that isn't its type's, it starts toward it, unless it waits. The unit's
/// speed follows.
pub(crate) fn step_one(o: &mut Object, clock: Clock) {
    let (Some(toggle), Some(def)) = (o.mode_toggle, def_of(o)) else {
        return;
    };
    // A switch in stasis holds where it is (`crate::stasis`).
    if crate::stasis::holds(o) {
        return;
    }
    match def.mid_switch {
        MidSwitch::Reverse => {
            let done = toggle.done;
            let raising = o.kind == other(def.forms, toggle.from).unwrap_or(toggle.from);
            let there = if raising { done >= def.ticks } else { done == 0 };
            let next = match toward(o, there, done > 0) {
                Toward::Waits => return,
                Toward::There | Toward::Goes if raising => done.saturating_add(1).min(def.ticks),
                Toward::There | Toward::Goes => done.min(def.ticks).saturating_sub(1),
            };
            if next != done {
                o.mode_toggle = Some(ModeToggle { done: next, ..toggle });
                settle(o);
            }
        }
        MidSwitch::FinishThenBack => {
            let ModeToggle { mut from, done } = toggle;
            if done == 0 && from == o.kind {
                return;
            }
            if done > 0 {
                if done < def.ticks {
                    o.mode_toggle = Some(ModeToggle { from, done: done + 1 });
                    return;
                }
                // `factions/colonists/units/weapon_conversion.md > Completion`: its ticks are done.
                from = other(def.forms, from).unwrap_or(from);
                o.mode_toggle = Some(ModeToggle { from, done: 0 });
                if def.keeps_reloads {
                    kept_reloads::resume(o, Weapon::of(from), clock);
                }
            }
            // A type that is neither the form nor its other one (a hand-edited save) has nothing to switch to: as good
            // as there. A switch that ends here hasn't begun: one under way went on above.
            let there = from == o.kind || other(def.forms, from) != Some(o.kind);
            match toward(o, there, false) {
                Toward::There => finish(o),
                Toward::Waits => {}
                Toward::Goes => start(o, clock),
            }
        }
    }
}

/// `o` starts a switch that runs to its end from its form, this tick its first: an aim or a reload under way ends
/// (a Firing or a Cooldown never is: the switch waited for its end), the new weapon to start ready, and its speed
/// follows (`BetweenSpeed::Still`: it can't move in this mode, so it makes way for no one, `Mover::can_move`). With
/// [`ModeToggleDef::keeps_reloads`], the old weapon keeps its reload under way, timed by `clock` (module docs).
pub(crate) fn start(o: &mut Object, clock: Clock) {
    if let (Some(toggle), Some(def)) = (o.mode_toggle, def_of(o))
        && def.keeps_reloads
    {
        kept_reloads::stash(o, Weapon::of(toggle.from), clock);
    }
    if let Some(toggle) = &mut o.mode_toggle {
        toggle.done = 1;
    }
    if let Some(attack) = &mut o.attack {
        attack.phase = None;
        attack.elapsed = 0;
    }
    settle(o);
}

/// `o` is all the way in its type's form: its switch is over, and its speed follows.
pub(crate) fn finish(o: &mut Object) {
    if let Some(toggle) = &mut o.mode_toggle {
        *toggle = ModeToggle { from: o.kind, done: 0 };
    }
    settle(o);
}

/// Whether a change of kind from `from` to `to` keeps the toggle: both units carry the same one, or neither.
pub(crate) fn kept_through_change(from: ObjectKind, to: ObjectKind) -> bool {
    let toggle_of = |kind: ObjectKind| kind.def().unit.as_ref().map(|unit| unit.mode_toggle);
    toggle_of(from) == toggle_of(to)
}

impl Object {
    /// `o`'s toggle as a Riot Shield ([`MidSwitch::Reverse`]): how far up it is. What the state hash writes for it.
    pub fn riot_shield(&self) -> Option<RiotShield> {
        let toggle = self.mode_toggle?;
        (def_of(self)?.mid_switch == MidSwitch::Reverse).then_some(RiotShield { up: toggle.done })
    }

    /// Sets `o`'s toggle, a Riot Shield, to `shield` (for tests and tools).
    pub fn set_riot_shield(&mut self, shield: Option<RiotShield>) {
        let from = def_of(self).map_or(self.kind, |def| def.forms[0]);
        self.mode_toggle = shield.map(|RiotShield { up }| ModeToggle { from, done: up });
    }

    /// `o`'s toggle as a pending Weapon Conversion ([`MidSwitch::FinishThenBack`]): `None` all the way in its type's
    /// form. What the state hash writes for it.
    pub fn conversion(&self) -> Option<Conversion> {
        let (ModeToggle { from, done }, def) = (self.mode_toggle?, def_of(self)?);
        let pending = def.mid_switch == MidSwitch::FinishThenBack && (from != self.kind || done > 0);
        let left = (done > 0).then(|| def.ticks.saturating_sub(done));
        pending.then_some(Conversion { form: from, left })
    }

    /// Sets `o`'s toggle, a Weapon Conversion, to `conversion`, `None` all the way in its type's form (for tests and
    /// tools).
    pub fn set_conversion(&mut self, conversion: Option<Conversion>) {
        let ticks = def_of(self).map_or(0, |def| def.ticks);
        self.mode_toggle = Some(match conversion {
            None => ModeToggle {
                from: self.kind,
                done: 0,
            },
            Some(Conversion { form, left }) => ModeToggle {
                from: form,
                done: left.map_or(0, |left| ticks.saturating_sub(left)),
            },
        });
    }
}

/// `Object::mode_toggle` as a capability (`crate::sim::capabilities`), in the state hash where a Riot Shield is
/// written (`Object::riot_shield`; [`ConversionHash`] writes a Weapon Conversion): units that carry one start all the
/// way in their type's form.
pub(crate) struct ModeToggleCapability;

impl cap::Capability for ModeToggleCapability {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::StateHash::hash(&o.riot_shield(), h);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.mode_toggle = def_of(o).map(|def| ModeToggle::at_rest(o.kind, def));
    }

    /// A toggle that the new kind shares keeps its state, whose speed the caller settles.
    fn on_change_kind(&self, o: &mut cap::Object, fresh: &mut cap::Object, change: &cap::KindChange) {
        let keep = kept_through_change(change.from, change.to);
        o.mode_toggle = cap::rebuilt(o.mode_toggle.take(), fresh.mode_toggle.take(), keep);
    }
}

/// `Object::mode_toggle` in the state hash where a Weapon Conversion is written (`Object::conversion`).
pub(crate) struct ConversionHash;

impl cap::Capability for ConversionHash {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::StateHash::hash(&o.conversion(), h);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::AttackPhase;
    use crate::ids::{ObjectId, PlayerId};
    use crate::scenarios;
    use crate::testing::TestSim;

    use ObjectKind::{Guard, Peacekeeper, PeacekeeperShielded, RifleLegionnaire, SabreLegionnaire};

    const LEGIONNAIRE: [ObjectKind; 2] = [SabreLegionnaire, RifleLegionnaire];
    const PEACEKEEPER: [ObjectKind; 2] = [Peacekeeper, PeacekeeperShielded];

    /// A Tech gate asks for its technology at a press toward the second form only: a raise, whatever the type (on a
    /// raised unit it changes nothing, but is the same press), and a Convert from the first form; never a lowering, a
    /// Convert back, another toggle's command or another ability. An ungated toggle asks for none.
    #[test]
    fn a_gate_asks_for_its_technology_toward_the_second_form_only() {
        let tech = Tech::MissileWeaponsL1;
        let shield = ModeToggleDef {
            gate: Some(tech),
            ..*def_of_kind(Peacekeeper).expect("a toggle")
        };
        let conversion = ModeToggleDef {
            gate: Some(tech),
            ..*def_of_kind(SabreLegionnaire).expect("a toggle")
        };
        let (raise, lower) = (
            Ability::RiotShield { raise: true },
            Ability::RiotShield { raise: false },
        );
        for kind in PEACEKEEPER {
            assert_eq!(gate_of(&shield, kind, raise), Some(tech), "{kind:?}");
            assert_eq!(gate_of(&shield, kind, lower), None, "{kind:?}");
            assert_eq!(gate_of(&shield, kind, Ability::Convert), None, "{kind:?}");
            assert_eq!(gate_of(&shield, kind, Ability::Amplify), None, "{kind:?}");
        }
        assert_eq!(conversion.forms, LEGIONNAIRE);
        assert_eq!(gate_of(&conversion, SabreLegionnaire, Ability::Convert), Some(tech));
        assert_eq!(gate_of(&conversion, RifleLegionnaire, Ability::Convert), None);
        assert_eq!(gate_of(&conversion, SabreLegionnaire, raise), None);
        // The built-in gates: the Riot Shield's raise (`factions/gdo/units/peacekeeper.md > Riot Shield`); the
        // Legionnaires' conversion has none.
        for kind in PEACEKEEPER {
            assert_eq!(gate(kind, raise), Some(Tech::ShieldTraining), "{kind:?}");
            assert_eq!(gate(kind, lower), None, "{kind:?}");
        }
        for kind in LEGIONNAIRE {
            assert_eq!(gate(kind, Ability::Convert), None, "{kind:?}: no built-in gate");
        }
    }

    /// A Convert flips the type to the other form; a raise or a lowering makes the type the one it asks for, and
    /// changes nothing on a unit of that type already; a type with neither form has none to switch to.
    #[test]
    fn a_press_sets_the_type_to_the_form_it_asks_for() {
        assert_eq!(
            pressed(LEGIONNAIRE, SabreLegionnaire, Press::Flip),
            Some(RifleLegionnaire)
        );
        assert_eq!(
            pressed(LEGIONNAIRE, RifleLegionnaire, Press::Flip),
            Some(SabreLegionnaire)
        );
        let raise = Press::To(PeacekeeperShielded);
        let lower = Press::To(Peacekeeper);
        assert_eq!(pressed(PEACEKEEPER, Peacekeeper, raise), Some(PeacekeeperShielded));
        assert_eq!(pressed(PEACEKEEPER, PeacekeeperShielded, raise), None);
        assert_eq!(pressed(PEACEKEEPER, PeacekeeperShielded, lower), Some(Peacekeeper));
        assert_eq!(pressed(PEACEKEEPER, Peacekeeper, lower), None);
        assert_eq!(pressed(LEGIONNAIRE, Guard, Press::Flip), None);
        assert_eq!(
            (other(PEACEKEEPER, Peacekeeper), other(PEACEKEEPER, Guard)),
            (Some(PeacekeeperShielded), None)
        );
    }

    /// A change that is over is there, and one under way goes on whatever its unit does; one that hasn't begun waits
    /// while its unit is Firing or in Cooldown, the phases that can't be interrupted, and begins in any other.
    #[test]
    fn a_change_that_has_not_begun_waits_for_the_shot() {
        let mut t = TestSim::new(scenarios::empty(8, 6));
        t.spawn_unit_at(1, RifleLegionnaire, PlayerId(1), Vec2::splat(100.0))
            .step();
        let mut o = t.sim().object(ObjectId(1)).expect("the Rifle Legionnaire").clone();
        let phases = [
            (None, false),
            (Some(AttackPhase::Aiming { target: ObjectId(9) }), false),
            (Some(AttackPhase::Firing { target: None }), true),
            (Some(AttackPhase::Cooldown), true),
            (Some(AttackPhase::Reloading), false),
        ];
        for (phase, waits) in phases {
            o.attack.as_mut().expect("it attacks").phase = phase;
            let not_begun = if waits { Toward::Waits } else { Toward::Goes };
            assert_eq!(
                [
                    toward(&o, true, false),
                    toward(&o, false, true),
                    toward(&o, false, false)
                ],
                [Toward::There, Toward::Goes, not_begun],
                "{phase:?}"
            );
        }
    }
}
