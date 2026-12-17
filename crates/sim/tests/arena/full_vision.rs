//! Full vision (`core/arena.md > Vision and energy`, Vision): every player sees every tile from the start to the end,
//! and what hides by its own rule stays hidden until detected (`core/arena.md > The fight`, Hidden objects stay
//! hidden).

use super::*;
use sc_sim::{Command, OrderKind, PlayerCommand, Reject, VisibilityState};

fn two_recruits() -> Scenario {
    fight(
        side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, 500.0, 500.0)]),
        side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, 3500.0, 3500.0)]),
    )
}

/// Every tile of the map.
fn tiles(sim: &Sim) -> Vec<TilePos> {
    let (w, h) = (sim.map().width() as i32, sim.map().height() as i32);
    (0..h).flat_map(|y| (0..w).map(move |x| TilePos::new(x, y))).collect()
}

fn all_visible(sim: &Sim) -> bool {
    tiles(sim).into_iter().all(|tile| {
        [P1, P2]
            .iter()
            .all(|&p| sim.visibility(p, tile) == VisibilityState::Visible)
    })
}

fn attack(sim: &Sim, enemy: ObjectId) -> Result<(), Reject> {
    let mine = sim.objects().find(|o| o.owner == Some(P1)).unwrap().id;
    sim.validate(&PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![mine],
            kind: OrderKind::Attack(enemy),
            queue: false,
        },
    })
}

/// Both players see every tile at tick 0, and after a save and a load.
#[test]
fn every_tile_is_visible_to_both_players_from_the_start_and_after_a_load() {
    let t = started(two_recruits());
    assert!(all_visible(t.sim()));
    let saved = serde_json::to_string(t.sim()).unwrap();
    let loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert!(all_visible(&loaded));
}

#[test]
fn every_tile_stays_visible_as_the_game_runs() {
    let mut t = started(two_recruits());
    t.run_until(30);
    assert!(all_visible(t.sim()));
}

/// Without the flag, far tiles are not visible.
#[test]
fn without_the_flag_the_far_tiles_are_not_visible() {
    let t = started_without(two_recruits(), |c| c.full_vision = false);
    assert!(!all_visible(t.sim()));
}

/// The attack gate: an enemy far away can be ordered attacked with full vision; without it, it is not visible.
#[test]
fn an_enemy_far_away_can_be_ordered_attacked_only_with_the_flag() {
    let t = started(two_recruits());
    let enemy = t.sim().objects().find(|o| o.owner == Some(P2)).unwrap().id;
    assert_eq!(attack(t.sim(), enemy), Ok(()));
    let t = started_without(two_recruits(), |c| c.full_vision = false);
    assert_eq!(attack(t.sim(), enemy), Err(Reject::NotVisible(enemy)));
}

/// A burrowed Subterranean Transport hides by its own rule: full vision doesn't reveal it.
#[test]
fn a_burrowed_object_stays_hidden() {
    let t = started(fight(
        side(Faction::Gdo, vec![unit(ObjectKind::Peacekeeper, 500.0, 500.0)]),
        side(
            Faction::Syndicate,
            vec![unit(ObjectKind::SubterraneanTransportBurrowed, 3500.0, 3500.0)],
        ),
    ));
    let o = of_kind(t.sim(), ObjectKind::SubterraneanTransportBurrowed);
    assert!(t.sim().hidden_from(o, P1) && !t.sim().is_visible(P1, o));
    assert_eq!(attack(t.sim(), o.id), Err(Reject::NotVisible(o.id)));
}
