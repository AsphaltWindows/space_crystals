//! A fight's sides among the objects a game starts with (`core/arena.md > Setup`): each side against its player, its
//! research against its faction's, and each object it places, with its occupants, energy and Augmentations, each
//! problem tied to its object ([`ScenarioProblem::ArenaObject`]) as the setup shows them.

use std::collections::BTreeSet;

use super::{Source, StartObject};
use crate::augmentation::{Augmentation, is_augmentable};
use crate::defs::{ObjectKind, PoolUse, Tech};
use crate::energy::{ONE, units};
use crate::ids::PlayerId;
use crate::nav::TileRect;
use crate::player::Faction;
use crate::scenario::Scenario;
use crate::scenario::arena::{ArenaSide, ArenaStart, placeable, tunnel_needed};
use crate::scenario::problems::{ArenaProblem, ScenarioProblem};
use crate::scenario::validate::occupied::Occupied;
use crate::scenario::validate::place_layout_object;
use crate::tunnel;
use crate::units::TilePos;

/// `core/arena.md > Setup`, Two sides.
const SIDES: usize = 2;

/// Adds the objects of each side of `start` to the start objects, in order, side `n`'s owned by player `n`, and lists
/// every problem of the sides: their number and factions against the setup's players, their research, and each
/// object (one off the map or its ground isn't added). `occupied` holds the map's objects' tiles, and takes each
/// structure's: the units are checked with all the start objects (`Scenario::start_objects`).
pub(super) fn add_sides(
    scenario: &Scenario,
    start: &ArenaStart,
    objects: &mut Vec<StartObject>,
    from: &mut Vec<Source>,
    occupied: &mut Occupied<()>,
    problems: &mut Vec<ScenarioProblem>,
) {
    let (sides, players) = (start.sides.len(), scenario.setup.players.len());
    if sides != SIDES || sides != players {
        problems.push(ScenarioProblem::ArenaSides { sides, players });
    }
    let players = scenario.setup.player_ids().zip(&scenario.setup.players);
    for ((side, player), s) in players.zip(&start.sides) {
        if s.faction != player.faction {
            problems.push(ScenarioProblem::ArenaFaction {
                side,
                faction: s.faction,
                player: player.faction,
            });
        }
        check_research(side, s, problems);
        let areas = tunnel_areas(scenario, s);
        for (index, o) in s.objects.iter().enumerate() {
            let mut report = |occupant, kind, problem| {
                problems.push(ScenarioProblem::ArenaObject {
                    side,
                    index,
                    occupant,
                    kind,
                    problem,
                });
            };
            if !placeable(o.kind) {
                report(None, o.kind, ArenaProblem::NotPlaceable);
            }
            for problem in check_unit(o.kind, o.energy, o.augmentation, s) {
                report(None, o.kind, problem);
            }
            if let Some(tier) = o.tier {
                match tunnel::def_of(o.kind) {
                    None => report(None, o.kind, ArenaProblem::NoTiers),
                    Some(def) if def.tier(tier).is_none() => {
                        let tiers = u8::try_from(def.tiers.len()).unwrap_or(u8::MAX);
                        report(None, o.kind, ArenaProblem::NoSuchTier { tiers });
                    }
                    Some(_) => {}
                }
            }
            let holds = o.kind.def().doors();
            let network = o.tunnel_tier().is_some();
            let mut inside = 0;
            for (n, occupant) in o.occupants.iter().enumerate() {
                // As the sim lets a unit in (`Sim::occupy`): a Tunnel's into its side's Network by any of its side's
                // Tunnels, without a limit; a structure's by `holding::admits` and `Sim::room`, taken in, then counted.
                match holds {
                    _ if network && occupant.kind.def().unit.is_none() => {
                        report(Some(n), occupant.kind, ArenaProblem::NotAdmitted);
                    }
                    _ if network && !s.network_admits(occupant.kind) => {
                        report(Some(n), occupant.kind, ArenaProblem::NoTransit);
                    }
                    _ if network => {}
                    Some(holds) if holds.accepts.contains(&occupant.kind) && inside < holds.capacity => inside += 1,
                    Some(holds) if holds.accepts.contains(&occupant.kind) => {
                        let capacity = holds.capacity;
                        report(Some(n), occupant.kind, ArenaProblem::NoRoom { capacity });
                    }
                    _ => report(Some(n), occupant.kind, ArenaProblem::NotAdmitted),
                }
                for problem in check_unit(occupant.kind, occupant.energy, occupant.augmentation, s) {
                    report(Some(n), occupant.kind, problem);
                }
            }
            let (pos, placement) = match place_layout_object(&scenario.map.terrain, o.kind, o.at, o.orientation) {
                Ok(spot) => spot,
                Err(problem) => {
                    report(None, o.kind, ArenaProblem::Spawn(problem));
                    continue;
                }
            };
            if let (Some(tier), Some(placement)) = (tunnel_needed(o.kind), &placement)
                && let Some(problem) =
                    check_area(tier, TileRect::new(placement.origin, placement.w, placement.h), &areas)
            {
                report(None, o.kind, problem);
            }
            if let Some(placement) = &placement
                && let Some(((), tile)) = occupied.take(o.kind, placement, ())
            {
                report(None, o.kind, ArenaProblem::Overlap(tile));
            }
            objects.push(StartObject {
                kind: o.kind,
                owner: Some(side),
                pos,
                placement,
                settings: None,
                lineage: Vec::new(),
                arena: Some(o.clone()),
            });
            from.push(Source::Arena(side, index));
        }
    }
}

/// A Tunnel Area of a side's Tunnel: its tier, the tile of its footprint's corner, and the area itself.
type Area = (u8, TilePos, TileRect);

/// The Tunnel Areas of the Tunnels placed for `side`, each at its tier (`tunnel::area::area`): one off the map or its
/// ground has none.
fn tunnel_areas(scenario: &Scenario, side: &ArenaSide) -> Vec<Area> {
    let terrain = &scenario.map.terrain;
    let tunnels = side.objects.iter().filter_map(|o| Some((o, o.tunnel_tier()?)));
    tunnels
        .filter_map(|(o, tier)| {
            let radius = tunnel::def_of(o.kind)?.tier(tier)?.area_radius;
            let (_, placement) = place_layout_object(terrain, o.kind, o.at, o.orientation).ok()?;
            let p = placement?;
            Some((
                tier,
                p.origin,
                tunnel::area::area(TileRect::new(p.origin, p.w, p.h), radius),
            ))
        })
        .collect()
}

/// `core/arena.md > Setup`, What can be placed: an expansion stands inside the Tunnel Area of a Tunnel of its side
/// whose tier is at its Tier Requirement, `tier`; any such Tunnel will do when two areas hold it. The problem if none
/// does, naming the highest Tunnel whose area holds it when they are all below the tier.
fn check_area(tier: u8, footprint: TileRect, areas: &[Area]) -> Option<ArenaProblem> {
    let holding = || {
        areas
            .iter()
            .filter(|(_, _, area)| tunnel::area::encloses(*area, footprint))
    };
    if holding().any(|&(has, ..)| has >= tier) {
        return None;
    }
    Some(match holding().max_by_key(|(has, ..)| *has) {
        None => ArenaProblem::NoTunnelArea,
        Some(&(has, at, _)) => ArenaProblem::TunnelTooLow { tier, has, at },
    })
}

/// The problems of a side's object or occupant of `kind` set to start with `energy` points (`None`: its kind's
/// start) and `augmentation`: of another faction than the side's, energy for a kind without a pool or above its
/// maximum after the side's research, Augmentations for a kind that can't take them.
fn check_unit(
    kind: ObjectKind,
    energy: Option<u32>,
    augmentation: Augmentation,
    side: &ArenaSide,
) -> Vec<ArenaProblem> {
    let mut problems = Vec::new();
    let faction = kind.def().faction;
    if faction != Some(side.faction) {
        problems.push(ArenaProblem::Faction(faction));
    }
    if let Some(energy) = energy {
        match crate::energy::max(kind) {
            None => problems.push(ArenaProblem::NoEnergyPool),
            Some(max) => {
                // The room the side's research gives the pool (`Effect::Capacity`), as a new object of its gets.
                let effects = side.techs.iter().flat_map(|tech| tech.def().effects.iter());
                let max = max.saturating_add(units(crate::tech_effects::capacity(effects, kind, PoolUse::Energy)));
                if u64::from(energy) * u64::from(ONE) > u64::from(max) {
                    problems.push(ArenaProblem::TooMuchEnergy { max: max / ONE });
                }
            }
        }
    }
    if !augmentation.is_none() && !is_augmentable(kind) {
        problems.push(ArenaProblem::NotAugmentable);
    }
    problems
}

/// `core/arena.md > Setup`, Research per side: each of the side's techs is of its faction's research (one its
/// structures research, `StructureDef::research`), with the tech it requires (`TechDef::requires`).
fn check_research(side: PlayerId, s: &ArenaSide, problems: &mut Vec<ScenarioProblem>) {
    let research = research_of(s.faction);
    for &tech in &s.techs {
        if !research.contains(&tech) {
            problems.push(ScenarioProblem::ArenaForeignTech { side, tech });
        }
        if let Some(requires) = tech.def().requires
            && !s.techs.contains(&requires)
        {
            problems.push(ScenarioProblem::ArenaTechMissing { side, tech, requires });
        }
    }
}

/// Every tech a structure of `faction` researches: techs have no faction of their own.
fn research_of(faction: Faction) -> BTreeSet<Tech> {
    (ObjectKind::ALL.iter().map(|kind| kind.def()))
        .filter(|def| def.faction == Some(faction))
        .filter_map(|def| def.structure.as_ref()?.research.as_ref())
        .flat_map(|research| research.techs.iter().copied())
        .collect()
}
