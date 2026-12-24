//! The cast (`factions/cults/units/disciple.md > Spells > Mirage`; `> Placeholder stats > Mirage numbers`), where its
//! illusions go, what they start with, what the gate asks of it, and a recast.

use super::*;
use sc_sim::{Augmentation, DebugCommand, secs};

/// Select a Disciple with at least the Mirage's energy and press F: four illusions appear north, east, south and west
/// of it, and its energy drops by the cost, as far as the sim goes. The Disciple starts at its energy (`> Placeholder
/// stats`) and casts in
/// tick 1. Its illusions (2 to 5) come in that tick, each after its `Spawned` and before the `SimEvent::Mirage`, a grid
/// unit away (centre to centre) north, east, south and west, while the Disciple stays where it is: Disciples of its
/// player's, facing its way, linked to it, idle, with no energy of their own. Its energy is the cost below a game without
/// the cast, and a second cast at once is refused, `Reject::NotEnoughEnergy`, if what is left is less than the cost.
#[test]
fn f_makes_four_illusions_north_east_south_and_west_1_gu_off_for_the_mirage_cost() {
    let mut without = lone();
    without.step();
    let mut t = lone();
    assert_eq!(energy(&t, 1), start(), "it starts with its energy");
    cast(&mut t, 1, &[1]);
    step_checked(&mut t);
    assert_eq!(illusions(&t, 1), [2, 3, 4, 5]);
    let compass = [
        AT - Vec2::Y * GU,
        AT + Vec2::X * GU,
        AT + Vec2::Y * GU,
        AT - Vec2::X * GU,
    ];
    assert_eq!([2, 3, 4, 5].map(|id| t.pos(id)), compass, "north, east, south, west");
    assert_eq!(t.pos(1), AT, "the Disciple stays where it is");
    let parent = t.sim().object(ObjectId(1)).cloned().expect("the Disciple");
    for id in [2, 3, 4, 5] {
        let o = t.sim().object(ObjectId(id)).expect("an illusion");
        assert_eq!(
            (o.kind, o.owner, o.illusion_of, o.facing),
            (DISCIPLE, Some(P1), Some(ObjectId(1)), parent.facing),
            "#{id}"
        );
        assert!(o.energy.is_none(), "#{id}: no energy of its own");
        let idle = (o.orders.as_ref()).is_none_or(|orders| orders.current.is_none() && orders.queue.is_empty());
        assert!(idle, "#{id}: idle");
    }
    assert_eq!(energy(&without, 1) - energy(&t, 1), cost(), "the cost spent");
    let left = start() - cost() + A_TICK;
    assert_eq!(energy(&t, 1), left, "the rest and the tick's regeneration left");
    let tick_1: Vec<SimEvent> = (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::Spawned(_) | SimEvent::Mirage { .. }))
        .map(|(_, e)| e.clone())
        .collect();
    let mut expected: Vec<SimEvent> = (2..=5).map(|id| SimEvent::Spawned(ObjectId(id))).collect();
    expected.push(SimEvent::Mirage {
        disciple: ObjectId(1),
        illusions: ids(&[2, 3, 4, 5]),
    });
    assert_eq!(tick_1, expected);
    let second = if left >= cost() {
        Ok(())
    } else {
        Err(Reject::NotEnoughEnergy)
    };
    assert_eq!(validate(&t, P1, mirage(&[1])), second);
}

/// The illusions' stats at creation (`factions/cults/units/disciple.md > Spells > Mirage`): a Disciple with both
/// Augmentations (a debug command: EnhancedConstitution's MaxHP, ImprovedMetabolism's speed,
/// `factions/cults/augmentation.md`), shot by player 2's Militant to 8 HP under its MaxHP, casts: each illusion has its
/// HP, its MaxHP and its top speed, all above a plain Disciple's but the HP.
#[test]
fn an_illusion_starts_with_its_parent_s_hp_max_hp_and_speed_augmentations_included() {
    let mut t = quiet(
        flat(20, 20)
            .spawn(DISCIPLE, Some(P1), point(AT.x, AT.y))
            .spawn(MILITANT, Some(P2), point(AT.x, AT.y + 3.5 * GU))
            .start(),
    );
    let both = Augmentation {
        constitution: true,
        metabolism: true,
    };
    t.debug_at(
        1,
        DebugCommand::SetAugmentation {
            id: ObjectId(1),
            augmentation: both,
        },
    );
    order(&mut t, 2, P2, &[2], OrderKind::Attack(ObjectId(1)));
    let max_hp = |t: &TestSim, id: u32| (t.sim().object(ObjectId(id))).and_then(|o| o.max_hp_with(t.sim().research()));
    let speed = |t: &TestSim, id: u32| t.sim().object(ObjectId(id)).map(|o| o.max_speed(t.sim().research()));
    t.run(1);
    let full = max_hp(&t, 1).expect("destructible");
    assert!(full > 40.0, "EnhancedConstitution's MaxHP: {full}");
    step_until(&mut t, 200, "two hits", |t| hits_on(t, 1).len() == 2);
    let now = t.sim().tick();
    order(&mut t, now + 1, P2, &[2], OrderKind::Stop);
    cast(&mut t, now + 2, &[1]);
    t.run(2);
    let wounded = hp(&t, 1);
    assert_eq!(wounded, full - 8.0, "two hits of 4");
    let plain_speed = DISCIPLE.def().unit.as_ref().expect("a unit").movement.max_speed();
    assert!(
        speed(&t, 1).expect("a unit") > plain_speed,
        "ImprovedMetabolism's speed"
    );
    assert_eq!(illusions(&t, 1), [3, 4, 5, 6]);
    for id in [3, 4, 5, 6] {
        assert_eq!(
            (hp(&t, id), max_hp(&t, id), speed(&t, id)),
            (wounded, Some(full), speed(&t, 1)),
            "#{id}"
        );
        let o = t.sim().object(ObjectId(id)).expect("an illusion");
        assert_eq!(o.augmentation, both, "#{id}");
    }
}

/// The nearest free spot for a blocked one (`sc_sim::mirage`; a placeholder, as the design doesn't say how finely and
/// how far it looks: rings 8 su apart round the spot, out to 3 grid units, each from the point straight on from the
/// Disciple). A Mountain on tile (11, 10), east of the Disciple, covers the east spot: no point within 45.5 su of it
/// fits an illusion's round Silhouette (light infantry, 27 su across), so the first ring with a free point is the
/// sixth, 48 su out, and its first point, straight on east, is free. The others take their spots.
#[test]
fn a_blocked_spot_puts_its_illusion_at_the_nearest_free_one() {
    let mut rows = vec![".".repeat(20); 20];
    rows[10].replace_range(11..12, "M");
    let mut t = quiet(
        cults(&rows.join("\n"))
            .spawn(DISCIPLE, Some(P1), point(AT.x, AT.y))
            .start(),
    );
    cast(&mut t, 1, &[1]);
    step_checked(&mut t);
    assert_eq!(illusions(&t, 1), [2, 3, 4, 5]);
    let east = t.pos(3);
    let expected = AT + Vec2::new(GU + 48.0, 0.0);
    assert!(east.distance(expected) < 1e-3, "east, past the Mountain: {east}");
    assert_eq!(
        [2, 4, 5].map(|id| t.pos(id)),
        [AT - Vec2::Y * GU, AT + Vec2::Y * GU, AT - Vec2::X * GU]
    );
}

/// The gate (`sc_sim::mirage`): Mirage wants its energy (`Reject::NotEnoughEnergy`), and illusions can't cast
/// (`Reject::IllusionsCantCast`), neither Mirage nor Shroud. Of a selection of a Disciple and its illusions the
/// Disciple alone casts, once it has the energy again: one `SimEvent::Mirage`, its new set in place of the old.
#[test]
fn the_gate_wants_the_mirage_cost_and_no_illusion_casts() {
    let mut t = lone();
    // Casts until what is left of the energy is less than the cost; each replaces the set before it.
    let mut set = Vec::new();
    while energy(&t, 1) >= cost() {
        let tick = t.sim().tick() + 1;
        cast(&mut t, tick, &[1]);
        step_checked(&mut t);
        set = illusions(&t, 1);
    }
    let casts = mirages(&t).len();
    assert_eq!(set.len(), 4);
    assert_eq!(validate(&t, P1, mirage(&[1])), Err(Reject::NotEnoughEnergy));
    for id in set.iter().copied() {
        assert_eq!(validate(&t, P1, mirage(&[id])), Err(Reject::IllusionsCantCast), "#{id}");
        assert_eq!(validate(&t, P1, shroud(&[id])), Err(Reject::IllusionsCantCast), "#{id}");
    }
    regenerate(&mut t, 1, cost());
    assert_eq!(validate(&t, P1, mirage(&[set[0]])), Err(Reject::IllusionsCantCast));
    let all = [1, set[0], set[1], set[2], set[3]];
    assert_eq!(validate(&t, P1, mirage(&all)), Ok(()));
    let now = t.sim().tick() + 1;
    cast(&mut t, now, &all);
    step_checked(&mut t);
    let fresh: Vec<u32> = (set[3] + 1..=set[3] + 4).collect();
    assert_eq!(mirages(&t).len(), casts + 1, "one cast more: {:?}", mirages(&t));
    assert_eq!(mirages(&t)[casts], (now, 1, fresh.clone()));
    assert_eq!(illusions(&t, 1), fresh, "the new set alone");
}

/// Press F while the parent channels (`factions/cults/units/disciple.md > Spells > Mirage`): the channel ends, the old
/// illusions vanish and four new ones appear. The Disciple, back to 51 energy, channels, its illusions mirroring it,
/// and casts again two ticks on: its channel ends in that tick (`SimEvent::ShroudEnded`) and its cloud lingers; its old
/// illusions leave the game with no death, before the new ones come to the same spots; it is idle.
#[test]
fn f_while_channelling_ends_the_channel_and_replaces_the_set() {
    let mut t = lone();
    cast(&mut t, 1, &[1]);
    step_checked(&mut t);
    regenerate(&mut t, 1, cost() + 1.0);
    let channel = t.sim().tick() + 1;
    order(&mut t, channel, P1, &[1], OrderKind::Shroud);
    cast(&mut t, channel + 2, &[1]);
    t.run(2);
    assert_eq!(clouds(&t), [vec![1]], "channelling");
    assert!(
        [1, 2, 3, 4, 5].iter().all(|&id| stands(&t, id)),
        "the illusions mirror it"
    );
    let before: Vec<Vec2> = [2, 3, 4, 5].map(|id| t.pos(id)).to_vec();
    step_checked(&mut t);
    let recast = channel + 2;
    assert_eq!(t.sim().tick(), recast);
    let ended = (recast, SimEvent::ShroudEnded { disciple: ObjectId(1) });
    assert!(t.events().contains(&ended), "the channel ends");
    let lingering = t.sim().clouds().list()[0].members[0];
    assert_eq!(
        (lingering.id, lingering.until),
        (ObjectId(1), Some(recast + secs(1.5))),
        "its cloud lingers"
    );
    assert!(!stands(&t, 1), "the Disciple idles");
    let gone: Vec<(Tick, u32)> = removed(&t);
    assert_eq!(gone, [2, 3, 4, 5].map(|id| (recast, id)), "the old set");
    assert_eq!(died(&t), [], "with no death");
    assert_eq!(mirages(&t).last(), Some(&(recast, 1, vec![6, 7, 8, 9])));
    assert_eq!(illusions(&t, 1), [6, 7, 8, 9], "one set");
    assert_eq!([6, 7, 8, 9].map(|id| t.pos(id)).to_vec(), before, "on the same spots");
    let events: Vec<&SimEvent> = (t.events().iter())
        .filter(|(tick, _)| *tick == recast)
        .map(|(_, e)| e)
        .collect();
    let at = |event: SimEvent| events.iter().position(|e| **e == event).expect("in the tick");
    assert!(
        at(SimEvent::Removed(ObjectId(5))) < at(SimEvent::Spawned(ObjectId(6))),
        "the old go before the new come: {events:?}"
    );
}

/// `factions/cults/units/disciple.md > Gameplay uses`, `> Mirage numbers`: a freshly trained Disciple, which starts with
/// the pool's start energy, casts Mirage for its cost and still has what Shroud needs to start. The numbers are the
/// def's: the energy it starts with less Mirage's cost is at least Shroud's threshold, and the Shroud order is then
/// accepted and, one tick later, drains the pool below what the cast left.
#[test]
fn a_fresh_disciple_casts_mirage_and_still_starts_a_shroud() {
    let unit = DISCIPLE.def().unit.as_ref().expect("a unit");
    let (mirage, needs) = (
        unit.mirage().expect("casts Mirage"),
        unit.shroud().expect("channels Shroud"),
    );
    let mut t = lone();
    let start = energy(&t, 1);
    assert!(
        start - mirage.cost >= needs.needs,
        "{start} - {} leaves less than {}",
        mirage.cost,
        needs.needs
    );
    cast(&mut t, 1, &[1]);
    t.step();
    let left = energy(&t, 1);
    assert!(
        (start - left - mirage.cost).abs() < 0.1,
        "the cast spent {} of {start}",
        start - left
    );
    assert_eq!(validate(&t, P1, shroud(&[1])), Ok(()));
    order(&mut t, 2, P1, &[1], OrderKind::Shroud);
    t.run(40);
    assert!(
        energy(&t, 1) < left,
        "the Shroud drains the {left} the cast left: {}",
        energy(&t, 1)
    );
}
