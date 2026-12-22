//! In-fight purchases are free (`core/arena.md > Setup`, In-fight purchases are free): they cost nothing and take
//! their normal time, each side keeps what theirs would have cost, and a side builds only what the Arena lets it place.

use super::*;
use sc_sim::economy::Price;
use sc_sim::units::secs;
use sc_sim::{Ability, BuildingOrientation, Command, DebugCommand, OrderKind, PlayerCommand, Reject};

/// Where the engineer stands, and the origin of the site, east of it.
const ENGINEER_AT: (f32, f32) = (30.5 * 64.0, 30.5 * 64.0);
const ORIGIN: TilePos = TilePos::new(33, 30);

fn engineer_fight() -> Scenario {
    fight(
        side(
            Faction::Gdo,
            vec![
                unit(ObjectKind::FieldEngineer, ENGINEER_AT.0, ENGINEER_AT.1),
                unit(ObjectKind::Twister, 20.5 * 64.0, 20.5 * 64.0),
            ],
        ),
        side(
            Faction::Cults,
            vec![unit(ObjectKind::Recruit, 50.5 * 64.0, 50.5 * 64.0)],
        ),
    )
}

/// `builder`'s order to build a `kind` at [`ORIGIN`].
fn build(sim: &Sim, builder: ObjectKind, kind: ObjectKind) -> Command {
    Command::Order {
        units: vec![id_of(sim, builder)],
        kind: OrderKind::Build {
            kind,
            origin: ORIGIN,
            orientation: BuildingOrientation::default(),
        },
        queue: false,
    }
}

fn gate(sim: &Sim, player: PlayerId, command: Command) -> Result<(), Reject> {
    sim.validate(&PlayerCommand { player, command })
}

fn spent(sim: &Sim, player: PlayerId) -> Option<Price> {
    sim.player(player).expect("in the game").would_have_spent
}

fn crystals(sim: &Sim, player: PlayerId) -> u32 {
    sim.player(player).expect("in the game").crystals
}

fn twister(sim: &Sim, ability: Ability) -> Command {
    Command::Ability {
        units: vec![id_of(sim, ObjectKind::Twister)],
        ability,
    }
}

/// A Twister starts with its stock full: one mine laid, a purchase fits. Run on until it is laid.
fn lay_one(t: &mut TestSim) {
    let twister = of_kind(t.sim(), ObjectKind::Twister);
    let (id, at) = (twister.id, twister.pos);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[id], OrderKind::LayMine(at), false);
    t.run(120);
    assert_eq!(of_kind(t.sim(), ObjectKind::Twister).stock.expect("a stock").count, 2);
}

fn bank(player: PlayerId) -> Command {
    Command::Debug(DebugCommand::SetResources {
        player,
        crystals: 1000,
        supplies: 1000,
        alloys: 0,
        essence: 0,
        flux: 0,
    })
}

/// Runs until a Bunker is in the game, then until it is complete; the ticks it took as a site.
fn ticks_to_finish(t: &mut TestSim) -> u32 {
    while !t.sim().objects().any(|o| o.kind == ObjectKind::Bunker) {
        assert!(t.sim().tick() < 1200, "a site by tick 1200");
        t.step();
    }
    let start = t.sim().tick();
    while t.sim().objects().any(|o| o.kind == ObjectKind::Bunker && o.is_site()) {
        assert!(t.sim().tick() < 4000, "a Bunker by tick 4000");
        t.step();
    }
    t.sim().tick() - start
}

#[test]
fn a_bunker_is_built_for_nothing_in_its_normal_time() {
    let mut t = started(engineer_fight());
    let command = build(t.sim(), ObjectKind::FieldEngineer, ObjectKind::Bunker);
    t.at(1, P1, command);
    let took = ticks_to_finish(&mut t);
    assert_eq!(took, secs(20.0));
    assert_eq!(crystals(t.sim(), P1), 0);
    assert_eq!(spent(t.sim(), P1), Some(Price::of_crystals(100)));
}

#[test]
fn a_twister_buys_a_mine_in_five_seconds_for_nothing() {
    let mut t = started(engineer_fight());
    lay_one(&mut t);
    let command = twister(t.sim(), Ability::Buy);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run(secs(5.0) + 2);
    assert_eq!(crystals(t.sim(), P1), 0);
    assert_eq!(spent(t.sim(), P1), Some(Price::of_crystals(25)));
    let stock = of_kind(t.sim(), ObjectKind::Twister).stock.expect("a stock");
    assert_eq!(stock.count, 3);
}

#[test]
fn the_would_be_spending_lists_the_bunker_and_the_mine() {
    let mut t = started(engineer_fight());
    let (bunker, mine) = (
        build(t.sim(), ObjectKind::FieldEngineer, ObjectKind::Bunker),
        twister(t.sim(), Ability::Buy),
    );
    t.at(1, P1, bunker);
    lay_one(&mut t);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, mine);
    ticks_to_finish(&mut t);
    t.run(secs(5.0));
    assert_eq!(spent(t.sim(), P1), Some(Price::of_crystals(125)));
    assert_eq!(spent(t.sim(), P2), Some(Price::default()));
}

#[test]
fn a_cancelled_purchase_comes_off_the_would_be_spending_and_credits_nothing() {
    let mut t = started(engineer_fight());
    lay_one(&mut t);
    let command = twister(t.sim(), Ability::Buy);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run(3);
    assert_eq!(spent(t.sim(), P1), Some(Price::of_crystals(25)));
    let command = twister(t.sim(), Ability::CancelPurchase);
    t.at(t.sim().tick() + 1, P1, command);
    t.run(2);
    assert_eq!(spent(t.sim(), P1), Some(Price::default()));
    assert_eq!(crystals(t.sim(), P1), 0);
}

#[test]
fn a_game_with_the_flag_off_pays_from_its_banks() {
    let mut t = started_without(engineer_fight(), |c| c.purchases_free = false);
    t.at(1, P1, bank(P1));
    t.run(1);
    lay_one(&mut t);
    let command = twister(t.sim(), Ability::Buy);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run(2);
    assert_eq!(crystals(t.sim(), P1), 975);
    assert_eq!(spent(t.sim(), P1), None);
}

#[test]
fn a_field_engineer_builds_a_bunker_and_a_first_aid_tent_but_not_a_barracks() {
    let t = started(engineer_fight());
    let try_build = |kind| gate(t.sim(), P1, build(t.sim(), ObjectKind::FieldEngineer, kind));
    assert_eq!(try_build(ObjectKind::Bunker), Ok(()));
    assert_eq!(try_build(ObjectKind::FirstAidTent), Ok(()));
    assert_eq!(
        try_build(ObjectKind::Barracks),
        Err(Reject::NotInArena(ObjectKind::Barracks))
    );
}

#[test]
fn a_recruits_recruitment_hall_is_refused_in_a_fight_and_allowed_in_a_game() {
    let try_build = |t: &TestSim| {
        let command = build(t.sim(), ObjectKind::Recruit, ObjectKind::RecruitmentHall);
        gate(t.sim(), P2, command)
    };
    let fight = started(engineer_fight());
    assert_eq!(try_build(&fight), Err(Reject::NotInArena(ObjectKind::RecruitmentHall)));
    let mut game = started_without(engineer_fight(), |c| c.purchases_free = false);
    game.at(1, P2, bank(P2));
    game.run(1);
    assert_eq!(try_build(&game), Ok(()));
}

/// A Field Engineer's repair of a damaged Bunker in a fight progresses, and its cost counts in what its side would have
/// spent, the bank staying empty (`core/arena.md > Setup`, In-fight purchases are free).
#[test]
fn a_repair_in_a_fight_is_free_and_counted() {
    let mut t = started(fight(
        side(
            Faction::Gdo,
            vec![
                unit(ObjectKind::FieldEngineer, ENGINEER_AT.0, ENGINEER_AT.1),
                structure(ObjectKind::Bunker, 33, 30),
            ],
        ),
        side(
            Faction::Gdo,
            vec![
                unit(ObjectKind::Rocketman, 38.5 * 64.0, 31.0 * 64.0),
                unit(ObjectKind::Rocketman, 55.5 * 64.0, 55.5 * 64.0),
            ],
        ),
    ));
    let (bunker, raider) = (
        id_of(t.sim(), ObjectKind::Bunker),
        id_of(t.sim(), ObjectKind::Rocketman),
    );
    let full = t.sim().object(bunker).and_then(|o| o.hp);
    t.order_at(1, P2, &[raider], OrderKind::Attack(bunker), false);
    while t.sim().object(bunker).and_then(|o| o.hp) == full {
        assert!(t.sim().tick() < 600, "the raider hits the Bunker");
        t.run(1);
    }
    let gone = t.sim().tick() + 1;
    t.debug_at(gone, DebugCommand::Remove { id: raider });
    t.run(2);
    let hurt = t.sim().object(bunker).and_then(|o| o.hp);
    assert!(hurt < full, "damaged");
    assert_eq!(spent(t.sim(), P1), Some(Price::default()));
    let engineer = id_of(t.sim(), ObjectKind::FieldEngineer);
    let order = Command::Order {
        units: vec![engineer],
        kind: OrderKind::Repair(bunker),
        queue: false,
    };
    assert_eq!(gate(t.sim(), P1, order.clone()), Ok(()), "the gate takes the repair");
    t.at(t.sim().tick() + 1, P1, order);
    let end = t.sim().tick() + 1200;
    while t.sim().object(bunker).and_then(|o| o.hp) <= hurt {
        assert!(t.sim().tick() < end, "the repair progresses by tick {end}");
        t.run(1);
    }
    t.run(30);
    assert!(spent(t.sim(), P1).expect("tally").crystals > 0, "its cost is counted");
    assert_eq!(crystals(t.sim(), P1), 0, "and the bank is untouched");
}
