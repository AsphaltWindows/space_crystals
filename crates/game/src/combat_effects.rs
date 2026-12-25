//! Placeholder combat feedback (`systems/combat.md`): a short tracer from the attacker to its target for each attack
//! that takes effect (`SimEvent::Attacked`), a Syndicate laser's red ([`ShotStyle`]); a TailDisjointed shot's to the
//! spot it locked, whether it struck something there or missed (`SimEvent::Missed`: the Gunner's); HP bars over damaged
//! and selected objects, with a shield bar above the HP bar of an object that has Shields (`systems/combat.md >
//! Shields > Display`; its styling waits for the HUD pass) and an energy bar under it of an object that has an energy
//! pool (a Disciple's, [`hp_bars`]), an aircraft's ammo pips under that (a Hornet's missiles left, [`HpBar::ammo`]), a
//! tank bar under them for each tank of a unit that has tanks (a Shadebringer's Sludge, [`HpBar::tanks`]), a Supply
//! Chopper's carried Supplies as pips under those ([`HpBar::supplies`]), a carrier's passenger pips over its bars, to
//! its owner (a Subterranean Transport's, [`HpBar::passengers`]), and a fading marker where an object died
//! (`SimEvent::Died`; or was crushed, `SimEvent::Crushed`). The projectiles in flight ([`projectiles`], from
//! `SimEvent::ProjectileLaunched`), each in its thrower's style (the Grenadier's grenade), and the blasts where they
//! land ([`blasts`], `SimEvent::Blast`). The shots of the units inside a Garrison leave from its footprint's edge
//! nearest their targets, where the sim says they do (`SimEvent::Attacked::from`), each in the style of the weapon it
//! fires there ([`occupant_form`]). Beside the HP bar's place of each unit with a buff, a mark of each of its buffs
//! ([`buffs`]). A missile flies flat from its shooter's muzzle to its target's body, nose first
//! ([`ShotStyle::Missile`]), a homing one along the path the sim steers it ([`projectiles::homing_missiles`]), and
//! where a single-target projectile lands an impact puff shows ([`blasts`]), where a missile bursts a ring of its
//! radius in its shooter's colour; on the target of each Target Lock of the player's own units, a reticle ([`locks`]).
//! Where a Prayer-mobile casts, its Inspire's circle or its Suppress's arc, fading ([`casts`]); the units they took in
//! carry their buffs' marks ([`buffs`]). A Laser Battery's constant thin beam to its target while it fires
//! ([`beams`]), its surges the tracers. Where a bomb of the player's own falls, a marker on its landing spot, theirs
//! alone ([`bomb_marks`]).
//!
//! Everything is one vertex-coloured, alpha-blended mesh in the overlays layer, rebuilt every frame while anything
//! shows. Effects age by the sim's ticks plus the render alpha, so a QA screenshot of a tick (alpha 1) always shows
//! them alike. HP bars follow the units' interpolated positions.
//!
//! The fog of war hides what the local player doesn't see (`crate::fog`). Whom each effect reaches, and how, is the
//! filter of the sim's events' (`crate::viewer_events`: each effect keeps its event's [`Sighting`]); what is left to
//! the drawing code here is where a path crosses the viewer's Visible tiles ([`visible_spans`]) and how long each
//! effect lasts:
//! - **A shot** shows only along the parts of its path over tiles Visible to the player ([`visible_spans`],
//!   [`shot_spans`]; `core/vision.md > Attacks from outside vision`). The attacker itself is the sim's to reveal
//!   (`sc_sim::vision::reveal`): revealed, it shows like any object the player sees, and its shots still come out of
//!   the fog edge.
//! - **A death marker** only on a Visible tile or for one of the player's own objects, and **an HP bar** only over an
//!   object the player sees (`Sight::sees`): placeholder rules, the design is silent. Neither ever shows for an object
//!   hidden from the player (`sc_sim::vision::Hiding`: a Hideout under a blast; the `Hiding` its death carries,
//!   `SimEvent::Died::hiding`), and no hit is drawn for any victim.
//! - **A projectile** only while its point on the ground is over a Visible tile, whoever threw it ([`shows_flight`]);
//!   **a blast** only while the tile under its centre is Visible ([`shows_blast`]).
//!
//! A tracer's glow and a projectile's body are in the colour of their shooter's owner, even one the viewer doesn't see
//! (`core/vision.md > Attacks from outside vision`). Placeholder (the art): the look.

#[cfg(test)]
mod ammo_tests;
pub mod anchors;
pub mod beams;
pub mod blasts;
#[cfg(test)]
mod blight_mark_tests;
pub mod bomb_marks;
pub mod buffs;
pub mod burrowing;
#[cfg(test)]
mod burrowing_tests;
pub mod casts;
pub mod disables;
mod draw;
#[cfg(test)]
mod grenade_looks_tests;
pub mod locks;
pub mod projectiles;
#[cfg(test)]
mod psion_looks_tests;
pub mod shimmers;
pub mod stasis_looks;
#[cfg(test)]
mod stasis_looks_tests;

use bevy::prelude::*;
use sc_sim::network::{Held, Place};
use sc_sim::{Map, Object, ObjectId, ObjectKind, PlayerId, SU_PER_GU, Sim, SimEvent, Tick, VisibilityState};

use crate::ClientSystems;
use crate::coords::drawn_at_height;
use crate::fog::Sight;
use crate::object_render::{body_height, flies, flight_lift};
use crate::sim_driver::SimRes;
use crate::sprites::Muzzles;
use crate::tuning::ClientTuning;
use crate::tuning::look::LookTuning;
use crate::viewer_events::{FilterEvents, Perception, Sighting, ViewerEvents};
use draw::{draw_effects, spawn_effects_mesh};

pub use blasts::{Blast, shows_blast};
pub use casts::{CastFlash, shows_cast};
pub use projectiles::{Flight, shows_flight};

/// An attack that took effect in `tick` (`SimEvent::Attacked`), from and to the ground points of both
/// units then; a TailDisjointed one's to the spot it locked, where it struck or missed
/// (`SimEvent::Missed`).
#[derive(Clone, Debug, PartialEq)]
pub struct Tracer {
    pub tick: Tick,
    /// The attacker: revealed to the player or not, its shot shows only over the player's Visible tiles
    /// ([`shot_spans`]).
    pub attacker: ObjectId,
    /// The form the attacker fired in (`sc_sim::toggle::form`; its type if it died by the time the client saw the
    /// shot), whose weapon the shot is drawn as ([`ShotStyle::of`]).
    pub weapon: Option<ObjectKind>,
    pub owner: Option<PlayerId>,
    /// The object hit; none for a shot that hit nothing.
    pub target: Option<ObjectId>,
    pub from: Vec2,
    pub to: Vec2,
    /// How far above the ground its two ends are drawn, terrain levels: an air unit's flight, the attacker's
    /// and the target's (`crate::object_render::flight_lift`), so that the shot leaves and reaches the bodies drawn.
    pub lift: (f32, f32),
    /// Where it leaves the attacker, su in view axes from the attacker's drawn ground point: its sprites' muzzle
    /// (`crate::sprites::Muzzles`); none for an attacker without, whose shots leave [`draw::MUZZLE_LIFT`] up.
    pub muzzle: Option<Vec2>,
    /// Whom it reaches, and how: along its path, over each viewer's Visible tiles (`crate::viewer_events`,
    /// [`shot_spans`]).
    pub seen: Sighting,
}

/// How a shot or a projectile is drawn, by the weapon that fired it: each shooting kind's style is in its module
/// (`crate::kinds::ClientKind::shot`), which says which weapons are lasers of which colour, and which throw grenades.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ShotStyle {
    /// A pale tracer inside a glow in the shooter's colour: every shot but a Syndicate laser's (placeholder).
    Tracer,
    /// A red laser, for every Syndicate laser-shooting unit and structure (`factions/syndicate/units/README.md`),
    /// whoever owns it.
    RedLaser,
    /// A grenade (`factions/syndicate/units/grenadier.md`): no laser, and no shot either: a projectile, drawn
    /// in flight as a lobbed grenade, its fuse lit ([`projectiles`]), that takes effect by its blast, never
    /// as a `SimEvent::Attacked`). Placeholder look.
    Grenade,
    /// A missile (`factions/gdo/units/rocketman.md`): no tracer either, a projectile, drawn in flight nose first
    /// with its exhaust lit, flying flat from its shooter's muzzle to its target's body ([`projectiles`]), and up to an
    /// aircraft's flight; a homing one along the path the sim steers it ([`projectiles::homing_missiles`]). It takes
    /// effect where it lands, its burst showing there: the grenade's blast at its radius, its ring in its
    /// shooter's colour ([`blasts::ring_color`]), in the air if it was fired at an aircraft. Placeholder look.
    Missile,
    /// A ballistic missile (`factions/cults/units/hand_of_heaven.md`): a projectile drawn in flight as a missile, nose
    /// first along a parabola of its own from its shooter's launcher to the ground it lands on, as high halfway at
    /// every distance ([`projectiles::BALLISTIC_PEAK`]). It takes effect where it lands, by its blast. Placeholder
    /// look.
    Ballistic,
    /// A beam held on the target while the shooter attacks it, from the end of its aim ([`beams`]), in its colour; each
    /// hit flashes along it as a tracer, brighter. Placeholder look.
    HeldBeam,
    /// A short, bright streak travelling from the shooter to the target within the shot's few frames
    /// ([`draw::streak_window`]), not a held line. Placeholder look.
    Streak,
}

impl ShotStyle {
    /// The style of a shot or a projectile fired in the form `weapon`, its kind's: the Guard's laser rifle and the
    /// Laser Turret's laser are red lasers (the Laser Battery's will be when it exists), the Grenadier's
    /// grenade a grenade; every other weapon, the Agent's pistol included, a tracer, as is a shot whose shooter the
    /// client no longer knows.
    pub fn of(weapon: Option<ObjectKind>) -> Self {
        weapon
            .and_then(|kind| crate::kinds::of(kind).shot)
            .unwrap_or(ShotStyle::Tracer)
    }
}

impl ShotStyle {
    /// The style of a non-homing projectile in flight, fired in the form `weapon`: its kind's `slow_shot`, else its `shot`.
    pub fn of_flight(weapon: Option<ObjectKind>) -> Self {
        let kind = weapon.map(crate::kinds::of);
        kind.and_then(|k| k.slow_shot.or(k.shot)).unwrap_or(ShotStyle::Tracer)
    }
}

/// An object that died in `tick`, where it stood (`SimEvent::Died`, `SimEvent::Crushed`).
#[derive(Clone, Debug, PartialEq)]
pub struct DeathMarker {
    pub tick: Tick,
    pub kind: ObjectKind,
    pub owner: Option<PlayerId>,
    pub pos: Vec2,
    /// Whom it reaches, and how (`crate::viewer_events`, [`shows_death`]): its owner, and the others while `pos` is on
    /// a Visible tile of theirs, none of those it was hidden from.
    pub seen: Sighting,
}

/// The tracers, death markers, projectiles and blasts on screen, from the sim's events, dropped once they have faded
/// or landed.
#[derive(Resource, Default, Debug)]
pub struct CombatEffects {
    pub tracers: Vec<Tracer>,
    pub deaths: Vec<DeathMarker>,
    /// The projectiles in flight, in launch order.
    pub flights: Vec<Flight>,
    pub blasts: Vec<Blast>,
    /// The casts round a caster or ahead of it ([`casts`]).
    pub casts: Vec<CastFlash>,
    /// The targets the surges' beams hold between surges ([`beams::HeldBeams`]).
    pub held: beams::HeldBeams,
    /// The muzzles the homing missiles in flight left ([`projectiles::HomingMuzzles`]).
    pub homing: projectiles::HomingMuzzles,
    /// The `SimRes::generation` they belong to.
    generation: Option<u32>,
}

/// An HP bar: centred on `center` (view space), `width` su wide, `fraction` of it full; with a shield bar above it,
/// `shields` of it full, for an object that has Shields, and an energy bar under it, `energy` of it full, for one that
/// has an energy pool.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HpBar {
    pub center: Vec2,
    pub width: f32,
    pub fraction: f32,
    /// The share of its MaxShields its Shields fill (`Object::shields`), if it has Shields.
    pub shields: Option<f32>,
    /// The share of its maximum its energy fills (`sc_sim::energy::of`), if it has an energy pool: a
    /// Disciple's; an illusion's parent's, live (`sc_sim::Sim::energy_shown`).
    pub energy: Option<f32>,
    /// An aircraft's ammo, the rounds it has left and the most it carries (`sc_sim::aircraft`): a Hornet's missiles
    /// (`factions/gdo/units/hornet.md > AttackAttributes`), shown as pips under its bars, one a round. Placeholder (not
    /// in the design: the art direction).
    pub ammo: Option<(u32, u32)>,
    /// A unit's tank (`sc_sim::patches::Tank`), if its type has one: the share of its capacity left and whether any
    /// of its toggles is on (`factions/syndicate/units/shadebringer.md > Charges and recharging`). Shown as a bar under
    /// the others, brighter while a toggle is on. Placeholder (not in the design: the art direction).
    pub tank: Option<(f32, bool)>,
    /// The Supplies a Supply Chopper carries, if any (`sc_sim::supply_run::carried`;
    /// `factions/gdo/units/supply_chopper.md > SupplyChopperInstanceState`), shown as pips under its bars,
    /// one a Supply, at most [`SUPPLY_PIPS`]. Placeholder (not in the design: the art direction).
    pub supplies: Option<u32>,
    /// A carrier's places taken and its capacity (`sc_sim::carry`, `Sim::room`): the Subterranean Transport's
    /// passengers of its 4 (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`), shown to its
    /// owner as pips over its bars, one a place (`systems/mechanics/carrying.md > Passengers`). Placeholder (not in the
    /// design: the art direction).
    pub passengers: Option<(u32, u32)>,
    /// A Hangar carrier's passengers, each shown in its pip with its health ([`Aboard`]), with its `passengers`, to
    /// whom those show (`factions/colonists/units/carrier.md > Charging`). Placeholder (not in the design: the art
    /// direction).
    pub aboard: Option<Aboard>,
    /// A set-off mine's fuse left, the share of its delay still to burn (`sc_sim::combat::mines`,
    /// `factions/gdo/units/twister.md > Mines`), shown to the mine's owner alone as a bar under it. Placeholder (not
    /// in the design: the art direction).
    pub fuse_left: Option<f32>,
    /// A unit burrowing or surfacing, the share of that done ([`burrowing::burrow_done`]), shown as a bar under the
    /// others to whoever sees the unit (`factions/syndicate/units/subterranean_transport.md > Looks`). Placeholder
    /// (not in the design: the art direction).
    pub burrow_done: Option<f32>,
    /// Whether this bar is only a unit's ammo pips, with no HP bar: the owner's aircraft with ammo, undamaged and not
    /// selected (`systems/controls/hud.md > Ammo display`).
    pub pips_only: bool,
}

/// The most pips a chopper's Supplies show ([`HpBar::supplies`]): placeholder, a station's delivery of 4 twice
/// over.
pub const SUPPLY_PIPS: u32 = 8;

/// The entity holding the effects mesh.
#[derive(Component)]
pub struct CombatEffectsMesh;

pub struct CombatEffectsPlugin;

impl Plugin for CombatEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientTuning>();
        app.init_resource::<CombatEffects>()
            .add_systems(Startup, spawn_effects_mesh)
            .add_systems(
                Update,
                collect_effects.in_set(ClientSystems::SyncSim).after(FilterEvents),
            )
            .add_systems(Update, draw_effects.in_set(ClientSystems::Present));
    }
}

/// How long ago `tick` was, in ticks, as drawn now: the sim's tick shows at alpha 1, so an effect of the latest tick
/// is 0 ticks old then. The minimap's pings age by it too (`crate::hud::minimap::alerts`).
pub(crate) fn age(sim: &Sim, alpha: f32, tick: Tick) -> f32 {
    (sim.tick().saturating_sub(tick) as f32 + alpha - 1.0).max(0.0)
}

/// Whether something that happened in `tick` and lasts `ticks` still shows.
fn shows(sim: &Sim, tick: Tick, ticks: u32) -> bool {
    tick <= sim.tick() && sim.tick() - tick < ticks
}

/// The HP bars to draw: one over each object that is damaged (its HP or its Shields short of their maximum) or
/// `selected`, at its interpolated position, among those `sight` sees. Out of its MaxHP and MaxShields now: a
/// transforming object's interpolated ones (`Object::max_hp`, `Object::max_shields`), an augmented
/// unit's with its Augmentations (`Object::max_hp_with`). An object with an energy pool has its energy bar
/// with its HP bar: Placeholder (not in the design, which says nothing of energy's display), so shown when the HP bar
/// is, energy short of its maximum not counting as damage. An
/// aircraft's ammo pips alike: shown with its HP bar, ammo short of its maximum not counting as damage. An
/// illusion, which has no energy of its own, shows its parent's, live, to every player who sees it
/// (`sc_sim::Sim::energy_shown`), as a Disciple's bar would. A unit's tank bars alike, as the energy
/// bar, a tank short of full not counting as damage.
/// A Supply Chopper's Supplies alike, while it carries some.
/// An aircraft's ammo pips are the owner's alone, shown whenever it has ammo, with the HP bar or without it. A unit
/// burrowing or surfacing has its progress bar, to whoever sees it.
/// A carrier's passenger pips alike, shown with its HP bar, but to its owner alone, and to everyone while the
/// fog doesn't apply (Placeholder, not in the design: who sees who is aboard).
///
/// Their sizes and the air units' lift are `tuning`'s (`LookTuning::bar_height` and the next).
pub fn hp_bars(
    sim: &Sim,
    sight: &Sight,
    alpha: f32,
    tuning: &ClientTuning,
    selected: impl Fn(ObjectId) -> bool,
) -> Vec<HpBar> {
    let research = sim.research();
    sim.objects()
        .filter(|o| sight.sees(o))
        .filter_map(|o| {
            let (hp, max_hp) = (o.hp?, o.max_hp_with(research)?);
            let shields = o.shields.zip(o.max_shields()).filter(|&(_, max)| max > 0.0);
            let damaged = hp < max_hp || shields.is_some_and(|(shields, max)| shields < max);
            let shields = shields.map(|(shields, max)| shields / max);
            let energy = sim.energy_shown(o).map(|(energy, max)| energy / max);
            let bars = (hp / max_hp, (shields, energy));
            let ammo = o.aircraft.zip(sc_sim::aircraft::def_of(o.kind));
            // Ammo shows to its owner alone (`systems/controls/hud.md > Ammo display`).
            let ammo = ammo
                .filter(|_| o.owner == Some(sight.player()))
                .map(|(state, def)| (state.ammo.min(def.max), def.max));
            let supplies = o
                .chopper
                .as_ref()
                .map(|_| sc_sim::supply_run::carried(o))
                .filter(|&n| n > 0);
            let fuse = fuse_left(sim, sight, o);
            let burrow_done = burrowing::burrow_done(o);
            let passengers = passenger_pips(sim, sight, o);
            let shown = damaged || selected(o.id) || fuse.is_some() || burrow_done.is_some();
            (shown || ammo.is_some()).then(|| HpBar {
                fuse_left: fuse,
                burrow_done,
                pips_only: !shown,
                ammo,
                tank: tank_bar(o),
                supplies,
                passengers,
                aboard: passengers.and_then(|_| aboard(sim, o)),
                ..hp_bar(sim.map(), o, alpha, bars, &tuning.look)
            })
        })
        .collect()
}

/// The parts of the straight path from `from` to `to` (ground points, su) that lie over tiles `sight`
/// shows Visible, as fractions of the path, 0 at `from` and 1 at `to`, in order (`core/vision.md >
/// Attacks from outside vision`). The path is cut where it crosses a tile's edge, and each piece shows
/// with its tile: one span `(0, 1)` over Visible tiles only, none over no Visible tile. A shot's whole
/// path, its tiles looked up once each: no cost beyond the few tiles a shot crosses.
pub fn visible_spans(sight: &Sight, from: Vec2, to: Vec2) -> Vec<(f32, f32)> {
    let mut cuts = vec![0.0, 1.0];
    for (a, b) in [(from.x, to.x), (from.y, to.y)] {
        if a == b {
            continue;
        }
        // Each tile edge strictly between the two, along this axis.
        let mut edge = ((a.min(b) / SU_PER_GU).floor() + 1.0) * SU_PER_GU;
        while edge < a.max(b) {
            cuts.push((edge - a) / (b - a));
            edge += SU_PER_GU;
        }
    }
    cuts.sort_by(f32::total_cmp);
    let mut spans: Vec<(f32, f32)> = Vec::new();
    for piece in cuts.windows(2) {
        let (start, end) = (piece[0], piece[1]);
        if end <= start || sight.at(from.lerp(to, (start + end) / 2.0)) != VisibilityState::Visible {
            continue;
        }
        match spans.last_mut() {
            Some(last) if last.1 == start => last.1 = end,
            _ => spans.push((start, end)),
        }
    }
    spans
}

/// How `sight` shows the shot of `tracer` now: for `tuning`'s `FeedbackTuning::tracer_ticks`, as
/// its sighting reaches the player (`crate::viewer_events`): the [`visible_spans`] of its path, all of it while the fog
/// doesn't apply; none once it has faded. The same for every shot, a revealed attacker's at the player's own objects
/// included.
pub fn shot_spans(sim: &Sim, sight: &Sight, tracer: &Tracer, tuning: &ClientTuning) -> Vec<(f32, f32)> {
    if !shows(sim, tracer.tick, tuning.feedback.tracer_ticks) {
        return Vec::new();
    }
    match tracer.seen.perceived_by(sight) {
        Perception::Whole => vec![(0.0, 1.0)],
        Perception::Clipped { from, to } => visible_spans(sight, from, to),
        Perception::Nothing => Vec::new(),
    }
}

/// Whether `sight` shows `death`, as its sighting reaches the player (`crate::viewer_events`): one of the
/// player's own objects, or on a Visible tile; and, while the fog applies, never one that was hidden from
/// the player as it died (`SimEvent::Died::hiding`: a Hideout that a blast killed unseen).
pub fn shows_death(sight: &Sight, death: &DeathMarker) -> bool {
    death.seen.perceived_by(sight) == Perception::Whole
}

/// The bars of `o`, its HP `fraction` full and its Shields and its energy as `(shields, energy)` have
/// them: over a unit, clear of its silhouette's corners however it turns, as wide as the silhouette; over
/// a tile-based object, along the top edge of its footprint, as wide as the footprint (before, a
/// structure's bars were a unit's, inside it). As `look` sizes them: `bar_gap` over the corners or the
/// footprint, at least `bar_min_width` wide, `bar_height` high; a shield bar as high, right above the HP
/// bar, their frames shared.
fn hp_bar(map: &Map, o: &Object, alpha: f32, bars: (f32, (Option<f32>, Option<f32>)), look: &LookTuning) -> HpBar {
    let (fraction, (shields, energy)) = bars;
    let pos = o.prev_pos.lerp(o.pos, alpha);
    let (half, above) = match (o.def().half_extents(), o.placement.as_ref()) {
        (Some(half), _) => (half, half.length()),
        (None, Some(p)) => {
            let half = Vec2::new(p.w as f32, p.h as f32) * (SU_PER_GU / 2.0);
            (half, half.y)
        }
        (None, None) => {
            let half = Vec2::splat(look.bar_min_width / 2.0);
            (half, half.length())
        }
    };
    let drawn = drawn_at_height(pos, body_height(map, o, pos, look));
    HpBar {
        center: drawn - Vec2::new(0.0, above + look.bar_gap + look.bar_height / 2.0),
        width: (half.x * 2.0).max(look.bar_min_width),
        fraction: fraction.clamp(0.0, 1.0),
        shields: shields.map(|shields| shields.clamp(0.0, 1.0)),
        energy: energy.map(|energy| energy.clamp(0.0, 1.0)),
        ammo: None,
        tank: None,
        supplies: None,
        passengers: None,
        aboard: None,
        fuse_left: None,
        burrow_done: None,
        pips_only: false,
    }
}

/// The share of its fuse that a mine `o` of `sight`'s player still has to burn ([`HpBar::fuse_left`]); none for any other
/// object, a mine not set off, or another player's mine.
fn fuse_left(sim: &Sim, sight: &Sight, o: &Object) -> Option<f32> {
    let (at, def) = o.fuse.zip(sc_sim::combat::mines::def_of(o.kind))?;
    if o.owner != Some(sight.player()) || def.delay == 0 {
        return None;
    }
    Some((at.saturating_sub(sim.tick()) as f32 / def.delay as f32).clamp(0.0, 1.0))
}

/// The passenger pips of `o` as `sight` shows them ([`HpBar::passengers`]): a carrier's places taken and its
/// capacity with its owner's research's extra places (`sc_sim::carry::capacity`; a Supply Chopper's after Expanded
/// Cargo Bay, `factions/gdo/units/supply_chopper.md > Cargo`), to its owner, or to anyone while the fog doesn't apply;
/// none for an object that carries no one, or that carries Supplies.
fn passenger_pips(sim: &Sim, sight: &Sight, o: &Object) -> Option<(u32, u32)> {
    let def = sc_sim::carry::def_of(o)?;
    let capacity = sc_sim::carry::capacity(def, sim.extra_places(o));
    // A chopper with Supplies aboard carries no unit: its Supplies pips show instead.
    let shown = pips_shown(
        sc_sim::supply_run::carried(o),
        sight.is_fogged(),
        o.owner == Some(sight.player()),
    );
    shown.then(|| (capacity.saturating_sub(sim.room(o.id)), capacity))
}

/// The most passengers a Hangar carrier's pips show the health of ([`Aboard`]): more than any hold's capacity.
pub const ABOARD_PIPS: usize = 8;

/// A Hangar carrier's passengers as its pips show them (`factions/colonists/units/carrier.md > Charging`): passengers
/// can't be selected, so each pip shows its Talon's health and whether it is Charged (`sc_sim::service_aboard::Charge`),
/// longest aboard first (`Sim::passengers`).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Aboard {
    /// How many of `health` are passengers'.
    pub count: usize,
    /// Each passenger's share of its MaxHP left, in its pip's order.
    pub health: [f32; ABOARD_PIPS],
    /// Whether each passenger is Charged, in its pip's order.
    pub charged: [bool; ABOARD_PIPS],
}

impl Aboard {
    /// Each passenger's share of its MaxHP left, longest aboard first.
    pub fn health(&self) -> &[f32] {
        &self.health[..self.count]
    }

    /// Whether each passenger is Charged, longest aboard first.
    pub fn charged(&self) -> &[bool] {
        &self.charged[..self.count]
    }
}

/// The passengers of `o` as its pips show them ([`HpBar::aboard`]): a Hangar carrier's, whoever sees them; none for any
/// other object.
fn aboard(sim: &Sim, o: &Object) -> Option<Aboard> {
    sc_sim::carry::def_of(o).filter(|def| sc_sim::carry::hangar(def))?;
    let research = sim.research();
    let mut shown = Aboard::default();
    for held in sim.passengers(o.id).into_iter().take(ABOARD_PIPS) {
        let unit = &held.object;
        let max = unit.max_hp_with(research).filter(|&max| max > 0.0);
        shown.health[shown.count] = unit.hp.zip(max).map_or(1.0, |(hp, max)| (hp / max).clamp(0.0, 1.0));
        shown.charged[shown.count] = held.charge.is_charged();
        shown.count += 1;
    }
    Some(shown)
}

/// Whether a carrier's passenger pips show: never while it carries Supplies, else to its owner, or to anyone while the
/// fog doesn't apply.
fn pips_shown(carried: u32, fogged: bool, owner: bool) -> bool {
    carried == 0 && (!fogged || owner)
}

/// `o`'s tank bar ([`HpBar::tank`]): the share of its tank left (`sc_sim::patches::Tank::fraction`) and whether any
/// toggle of its is on; none for a unit without a tank.
fn tank_bar(o: &Object) -> Option<(f32, bool)> {
    let (tank, def) = o.tanks.zip(sc_sim::patches::tank_def(o.kind))?;
    Some((tank.fraction(def), tank.any_on()))
}

/// The form whose weapon unit `held` fires from inside its building: in a building whose occupants fire, the
/// one it fires there (`sc_sim::defs::OccupantFire::weapon_kind`: the Garrison's Recruits and Disciples fire the
/// Militant's), else its own.
pub fn occupant_form(sim: &Sim, held: &Held) -> ObjectKind {
    let Place::Building(building) = held.place else {
        return held.object.kind;
    };
    let fire = sim.object(building).and_then(|b| b.def().occupants_fire());
    fire.map_or(held.object.kind, |fire| fire.weapon_kind(held.object.kind))
}

/// Takes the new shots, deaths, projectiles, blasts and casts from the frame's events, each with its sighting
/// (`ViewerEvents::sightings`), and drops the effects that have faded and the projectiles that have landed. A replaced
/// sim starts from none. The air units' lift and how long each effect lasts are `tuning`'s.
fn collect_effects(
    sim: Res<SimRes>,
    events: Res<ViewerEvents>,
    tuning: Res<ClientTuning>,
    muzzles: Muzzles,
    mut effects: ResMut<CombatEffects>,
) {
    let (look, feedback) = (&tuning.look, &tuning.feedback);
    let lift = |kind: ObjectKind| flight_lift(kind, look);
    if effects.generation != Some(sim.generation()) {
        effects.tracers.clear();
        effects.deaths.clear();
        effects.flights.clear();
        effects.blasts.clear();
        effects.casts.clear();
        effects.held = beams::HeldBeams::default();
        effects.homing = projectiles::HomingMuzzles::default();
        effects.generation = Some(sim.generation());
    }
    // An attacker gone by now died in one of these ticks: its type and owner are its death's, or its crush's.
    let fallen = |id: ObjectId| {
        events.sightings().find_map(|(_, event, _)| match *event {
            SimEvent::Died {
                id: dead, kind, owner, ..
            }
            | SimEvent::Crushed {
                id: dead, kind, owner, ..
            } if dead == id => Some((kind, owner)),
            _ => None,
        })
    };
    // The kind of an object of the game, or one gone in these ticks.
    let kind_of = |id: ObjectId| sim.object(id).map(|o| o.kind).or_else(|| Some(fallen(id)?.0));
    // The form a shooter fired in (`sc_sim::toggle::form`), whose weapon it was, and its owner; a unit's
    // inside a building, from which it fires ([`occupant_form`]).
    let shooter_of = |id: ObjectId| match (sim.object(id), sim.held_unit(id)) {
        (Some(o), _) => Some((sc_sim::toggle::form(o), o.owner)),
        (None, Some(held)) => Some((occupant_form(&sim, held), held.object.owner)),
        (None, None) => fallen(id),
    };
    for (tick, event, seen) in events.sightings() {
        // A shot: a hit, or a TailDisjointed one's miss, drawn alike, to the spot.
        let shot = match *event {
            SimEvent::Attacked {
                attacker,
                target,
                from,
                to,
            } => Some((attacker, Some(target), from, to)),
            SimEvent::Missed { attacker, from, to, .. } => Some((attacker, None, from, to)),
            _ => None,
        };
        if let Some((attacker, target, from, to)) = shot {
            let shooter = shooter_of(attacker);
            let target_kind = target.and_then(kind_of);
            if let Some(target) = target {
                effects.held.shot(&sim, tick, attacker, target, beams::style_of);
            }
            effects.tracers.push(Tracer {
                tick,
                attacker,
                weapon: shooter.map(|(form, _)| form),
                owner: shooter.and_then(|(_, owner)| owner),
                target,
                from,
                to,
                lift: (
                    shooter.map_or(0.0, |(form, _)| lift(form)),
                    target_kind.map_or(0.0, lift),
                ),
                muzzle: muzzles.of(attacker, tick),
                seen,
            });
        }
        match *event {
            // Not a homing projectile, whose flight follows its target: its launch says only where it set off
            // for (`SimEvent::ProjectileLaunched::homing`).
            SimEvent::ProjectileLaunched {
                shooter,
                target,
                from,
                to,
                lands_at,
                homing: false,
            } => {
                let thrower = shooter_of(shooter);
                effects.flights.push(Flight {
                    tick,
                    shooter,
                    weapon: thrower.map(|(form, _)| form),
                    owner: thrower.and_then(|(_, owner)| owner),
                    target,
                    from,
                    to,
                    lands_at,
                    lift: (
                        thrower.map_or(0.0, |(form, _)| lift(form)),
                        target.and_then(kind_of).map_or(0.0, lift),
                    ),
                    muzzle: muzzles.of(shooter, tick),
                    seen,
                });
            }
            SimEvent::ProjectileLaunched {
                shooter,
                from,
                homing: true,
                ..
            } => effects.homing.launched(shooter, from, muzzles.of(shooter, tick)),
            SimEvent::Blast { at, radius, attacker } => {
                // The flight that landed here, if the client keeps one (not a homing missile's): its shooter's.
                let landed = (effects.flights.iter())
                    .find(|f| f.lands_at == tick && f.to == at && attacker.is_none_or(|a| f.shooter == a));
                // Its shooter, for its look: as its flight had it, else as the client knows it now.
                let (weapon, owner) = match landed {
                    Some(f) => (f.weapon, f.owner),
                    None => (attacker.and_then(shooter_of)).map_or((None, None), |(form, owner)| (Some(form), owner)),
                };
                // Where a single-target projectile struck, and where a missile burst: in the air, on an
                // aircraft. A missile that flew straight lands where its flight was aimed, at its target's flight
                // then; a homing one on its target, which stands, or fell, right there.
                let struck = || {
                    let aircraft =
                        |kind: ObjectKind, pos: Vec2| (flies(kind) && pos.distance(at) < 1.0).then_some(kind);
                    landed.map(|f| f.lift.1).or_else(|| {
                        (sim.objects().find_map(|o| aircraft(o.kind, o.pos)))
                            .or_else(|| {
                                events.sightings().find_map(|(_, event, _)| match *event {
                                    SimEvent::Died { kind, pos, .. } => aircraft(kind, pos),
                                    _ => None,
                                })
                            })
                            .map(lift)
                    })
                };
                let style = if landed.is_some() {
                    ShotStyle::of_flight(weapon)
                } else {
                    ShotStyle::of(weapon)
                };
                let missile = style == ShotStyle::Missile;
                let height = if radius > 0.0 && !missile {
                    0.0
                } else {
                    struck().unwrap_or(0.0)
                };
                effects.blasts.push(Blast {
                    tick,
                    at,
                    radius,
                    weapon,
                    owner,
                    lift: height,
                    seen,
                });
            }
            // A crush is a death, marked as any other (Placeholder (not in the design: no look of its own)).
            SimEvent::Died { kind, owner, pos, .. } | SimEvent::Crushed { kind, owner, pos, .. } => {
                effects.deaths.push(DeathMarker {
                    tick,
                    kind,
                    owner,
                    pos,
                    seen,
                })
            }
            SimEvent::Cast {
                ability, at, facing, ..
            } if CastFlash::shown_for(ability) => effects.casts.push(CastFlash {
                tick,
                ability,
                at,
                facing,
                seen,
            }),
            _ => {}
        }
    }
    effects.tracers.retain(|t| shows(&sim, t.tick, feedback.tracer_ticks));
    effects
        .deaths
        .retain(|d| shows(&sim, d.tick, feedback.death_marker_ticks));
    effects.flights.retain(|f| sim.tick() < f.lands_at);
    effects.blasts.retain(|b| shows(&sim, b.tick, feedback.blast_ticks));
    effects.casts.retain(|c| shows(&sim, c.tick, feedback.cast_ticks));
    effects.held.prune(&sim, beams::style_of);
    effects.homing.prune(&sim);
}

#[cfg(test)]
mod pips_tests {
    use super::pips_shown;

    /// A Chopper with Supplies aboard shows no passenger pips, even to its owner; an empty one shows them to its
    /// owner under the fog, and to anyone without it.
    #[test]
    fn supplies_hide_the_passenger_pips_from_everyone() {
        assert!(!pips_shown(5, false, true), "owner, carrying Supplies");
        assert!(!pips_shown(5, true, true));
        assert!(!pips_shown(5, false, false));
        assert!(pips_shown(0, true, true), "owner, empty, fogged");
        assert!(pips_shown(0, false, false), "anyone, empty, unfogged");
        assert!(!pips_shown(0, true, false), "a foe's, fogged");
    }
}

#[cfg(test)]
mod chopper_pips_tests {
    use bevy::prelude::Vec2;
    use sc_sim::testing::{ScenarioBuilder, TestSim};
    use sc_sim::{Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SpawnAt, Tech};

    use super::hp_bars;
    use crate::fog::Sight;
    use crate::tuning::ClientTuning;

    const P1: PlayerId = PlayerId(1);
    const CHOPPER: ObjectId = ObjectId(1);

    /// Player 1's Supply Chopper (1) hovering and six Peacekeepers (2 to 7) west of it, Expanded Cargo Bay granted if
    /// `researched`; tick 2 run.
    fn chopper(researched: bool) -> TestSim {
        let mut scenario = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
            .faction(P1, Faction::Gdo)
            .faction(PlayerId(2), Faction::Gdo)
            .spawn(
                ObjectKind::SupplyChopper,
                Some(P1),
                SpawnAt::Point(Vec2::new(600.0, 600.0)),
            );
        for k in 0..6 {
            let at = Vec2::new(400.0, 520.0 + 60.0 * k as f32);
            scenario = scenario.spawn(ObjectKind::Peacekeeper, Some(P1), SpawnAt::Point(at));
        }
        let mut t = scenario.start();
        t.without_auto_targeting();
        if researched {
            t.grant_at(1, P1, Tech::ExpandedCargoBay);
        }
        t.run_until(2);
        t
    }

    /// The passenger pips player 1 sees on its selected chopper: places taken and the capacity.
    fn pips(t: &TestSim) -> Option<(u32, u32)> {
        let sim = t.sim();
        let selected = |id| id == CHOPPER;
        let bars = hp_bars(sim, &Sight::new(sim, P1, false), 1.0, &ClientTuning::BUILTIN, selected);
        bars.iter().find_map(|bar| bar.passengers)
    }

    /// The Supply Chopper's pips (`factions/gdo/units/supply_chopper.md > Cargo`, `systems/controls/hud.md`): 0 of 4
    /// without Expanded Cargo Bay; with it, 0 of 8, and 6 of 8 with six Peacekeepers aboard.
    #[test]
    fn expanded_cargo_bay_gives_the_chopper_eight_pips() {
        assert_eq!(pips(&chopper(false)), Some((0, 4)));
        let mut t = chopper(true);
        assert_eq!(pips(&t), Some((0, 8)));
        let units: Vec<ObjectId> = (2..8).map(ObjectId).collect();
        let enter = Command::Order {
            units: units.clone(),
            kind: OrderKind::Enter(CHOPPER),
            queue: false,
        };
        t.at(3, P1, enter);
        for _ in 0..800 {
            if t.sim().passengers(CHOPPER).len() == units.len() {
                break;
            }
            t.step();
        }
        assert_eq!(
            t.sim().passengers(CHOPPER).len(),
            units.len(),
            "six aboard by 800 ticks"
        );
        assert_eq!(pips(&t), Some((6, 8)));
    }
}

#[cfg(test)]
mod fuse_tests {
    use bevy::prelude::Vec2;
    use sc_sim::testing::{ScenarioBuilder, TestSim};
    use sc_sim::{Faction, ObjectKind, PlayerId, SpawnAt};

    use super::hp_bars;
    use crate::fog::Sight;
    use crate::tuning::ClientTuning;

    const P1: PlayerId = PlayerId(1);
    const P2: PlayerId = PlayerId(2);
    const AT: Vec2 = Vec2::new(800.0, 800.0);

    /// Player 1's mine with player 2's Guard on its trigger.
    fn mined() -> TestSim {
        ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
            .faction(P1, Faction::Gdo)
            .faction(P2, Faction::Gdo)
            .spawn(ObjectKind::Mine, Some(P1), SpawnAt::Point(AT))
            .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(AT))
            .start()
    }

    fn fuse_bars(t: &TestSim, player: PlayerId) -> Vec<Option<f32>> {
        let sim = t.sim();
        let bars = hp_bars(
            sim,
            &Sight::new(sim, player, false),
            1.0,
            &ClientTuning::BUILTIN,
            |_| false,
        );
        bars.iter().map(|bar| bar.fuse_left).collect()
    }

    /// A set-off mine shows a fuse bar to its owner alone, its fraction following the fuse down; before it is set
    /// off it shows none.
    #[test]
    fn a_set_off_mine_shows_its_fuse_to_its_owner_alone() {
        let mut t = mined();
        assert!(fuse_bars(&t, P1).is_empty(), "not set off: no bar");
        let mut seen = Vec::new();
        for _ in 0..6 {
            t.step();
            let mine = t.sim().objects().find(|o| o.kind == ObjectKind::Mine);
            if mine.is_some_and(|m| m.fuse.is_some()) {
                seen.push(fuse_bars(&t, P1));
            }
        }
        let shares: Vec<f32> = seen
            .iter()
            .filter_map(|bars| bars.iter().flatten().next().copied())
            .collect();
        assert!(shares.len() >= 3, "{shares:?}");
        assert!(shares.windows(2).all(|pair| pair[1] < pair[0]), "falling: {shares:?}");
        assert!(shares[0] > 0.5 && shares[0] <= 1.0, "{shares:?}");
    }

    /// Another player sees no fuse bar over the mine.
    #[test]
    fn another_player_sees_no_fuse_bar() {
        let mut t = mined();
        t.run(2);
        let mine = t
            .sim()
            .objects()
            .find(|o| o.kind == ObjectKind::Mine)
            .expect("the mine");
        assert!(mine.fuse.is_some(), "set off");
        assert!(fuse_bars(&t, P1).iter().any(Option::is_some), "the owner's");
        assert!(fuse_bars(&t, P2).iter().all(Option::is_none));
    }
}
