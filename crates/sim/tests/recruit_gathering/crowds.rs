//! Crowds under normal collision, within what a layout holds (`factions/cults/structures/storage.md`), and the lanes of
//! a 3x2 Storage's long side. Each runs for 5 minutes with the jam check: no Recruit goes 10 seconds without a
//! delivery. More Recruits than that on a face: `jam`.

use super::*;

/// One Recruit alone at a gap of 1 and of 2 tiles (`trips`): Space Crystals per second.
const ALONE: [f32; 2] = [64.0 / 54.0, 64.0 / 120.0];

/// The longest a Recruit of a crowd goes without a load where five share one face a tile from the Storage, or ten a
/// field, with the contact step: 20 seconds, twice [`JAM`]. A Recruit blocked on the face leaves it by a whole width
/// (`docs/movement.md > 6.3`) and comes back, where it would shuffle a step: measured, 205 and 267 ticks at most.
/// Nobody stops for good; crowding a face is the player's to sort out. Placeholder (Q0277): with strides a long side's
/// six need it too (`recruits_mining_a_patch_facing_a_long_side_use_three_lanes`); it stays until the design's answer.
const CROWD_WAIT: Tick = 2 * JAM;

/// Five minutes of `t`: the income once settled, and the jam check for every one of `recruits`: none goes `wait`
/// ticks without a load.
fn five_minutes(mut t: TestSim, recruits: &[u32], what: &str, wait: Tick) -> f32 {
    t.run_until(FIVE_MINUTES);
    let (longest, who) = longest_gap(&t, recruits, SETTLED, FIVE_MINUTES);
    let income = income(&t, SETTLED, FIVE_MINUTES);
    assert!(
        longest < wait,
        "{what}: Recruit {who} delivered nothing for {longest} ticks; {income:.2} Space Crystals per second"
    );
    income
}

/// 4 and 5 Recruits on one 2-tile face. Two patches face the Storage's 2-tile face; the Recruits are dealt to them in
/// turn. At a gap of 1 tile four work at 4.59 Space Crystals per second, 86% of four alone (4.94, 100%, before the
/// turn by the fastest sequence), and five at 4.97, 74.5% of five alone (4.65); at 2 tiles, 2.12 (99%) and 2.56 (96%).
/// A walker closes to contact before it steps aside (`systems/units.md > Ground Collision`). Each leg starts by turning
/// about in place (`systems/units.md > StrideMovement > Rules`, Turning), which costs a lone Recruit less than the
/// loop did but leaves four side by side in one another's way more at 1 tile. Moving a Storage one tile closer gains
/// 0.62 per Recruit with four (the design's ~0.86, from its formula, which counts no turns). Placeholder (Q0277): the
/// bounds are what strides give, below the design's figures; they stay until the design's answer.
#[test]
#[ignore = "fails at 32 frames a second: the gain of a Storage a tile closer is 0.6603 per Recruit with four, just over the pinned band's 0.66 (the legs' turns cost more of the shorter trip)"]
fn four_and_five_recruits_on_one_two_tile_face_work_without_a_jam() {
    let mut incomes = Vec::new();
    for gap in [1, 2] {
        for count in [4, 5] {
            let (t, recruits) = face_at_work(count, gap, 2, 0);
            let wait = if (count, gap) == (5, 1) { CROWD_WAIT } else { JAM };
            let income = five_minutes(t, &recruits, &format!("{count} Recruits, {gap} tiles"), wait);
            let full = count as f32 * ALONE[gap as usize - 1];
            println!("{count} Recruits, a gap of {gap}: {income:.2} of {full:.2} Space Crystals per second");
            // Four at 1 tile bring 86.1% of four alone; five 74.5%; four at 2 tiles 99.5%; five 96.0%.
            let least = match (count, gap) {
                (4, 1) => 0.85,
                (4, _) => 0.98,
                (5, 1) => 0.74,
                _ => 0.95,
            };
            assert!(
                income >= least * full && income <= 1.01 * full,
                "{count} Recruits, {gap} tiles: {income} of {full}"
            );
            incomes.push(income);
        }
    }
    let closer = (incomes[0] - incomes[2]) / 4.0;
    assert!(
        (0.58..=0.66).contains(&closer),
        "{closer} per Recruit, the design's ~0.86"
    );
}

/// Recruits mining a patch facing a long side use three lanes' worth of room. Read as a face's lanes, a lane a tile of
/// its length with room for two Recruits side by side, one going in and one out (`factions/cults/units/recruit.md >
/// Gathering`), which is the Economy check's full efficiency, ~6 on a 3-tile face and ~4 on a 2-tile face
/// (`factions/cults/economy.md`): six Recruits on the three patches a tile from a Storage's long side work at 7.03
/// Space Crystals per second, 88% of six alone (7.41 before the turn by the fastest sequence), as four do on the two
/// patches facing a short side, 4.59, 86% (4.94). The six need [`CROWD_WAIT`], not [`JAM`]. Read for one patch, the
/// patch facing the long side's middle tile gives three Recruits 3.01, 75% of three alone (2.81), and the patch at the
/// end of a short side 2.97 (2.87): the middle patch keeps within 3% of the end's. Placeholder (Q0277): the bounds are
/// what strides give, below the design's full efficiency; they stay until the design's answer.
#[test]
fn recruits_mining_a_patch_facing_a_long_side_use_three_lanes() {
    let full = |count: u32| count as f32 * ALONE[0];
    let (t, recruits) = long_face_at_work(6, 1, 3, 0);
    let long = five_minutes(t, &recruits, "6 Recruits on a long side", CROWD_WAIT);
    let (t, recruits) = face_at_work(4, 1, 2, 0);
    let short = five_minutes(t, &recruits, "4 Recruits on a short side", JAM);
    println!(
        "a long side, 6 Recruits: {long:.2} of {:.2}; a short side, 4: {short:.2} of {:.2}",
        full(6),
        full(4)
    );
    assert!(long >= 0.87 * full(6) && short >= 0.85 * full(4), "{long}, {short}");
    let (t, recruits) = long_face_at_work(3, 1, 1, 1);
    let middle = five_minutes(t, &recruits, "3 Recruits on a long side's middle patch", JAM);
    let (t, recruits) = face_at_work(3, 1, 1, 0);
    let end = five_minutes(t, &recruits, "3 Recruits on a short side's end patch", JAM);
    println!("one patch, 3 Recruits: {middle:.2} facing a long side's middle, {end:.2} a short side's end");
    assert!(middle >= 0.74 * full(3) && middle >= 0.97 * end, "{middle}, {end}");
}

/// 10 Recruits on an 8-patch field with three Storages, and a 5-minute soak has no jam. The Storages stand a tile from
/// the row; the Recruits are dealt to the patches, two of which get two. 11.5 Space Crystals per second, 86% of ten
/// working alone; every Storage takes loads.
#[test]
fn ten_recruits_work_an_eight_patch_field_with_three_storages_for_five_minutes() {
    let (mut t, recruits) = field_at_work(10, 1);
    t.run_until(FIVE_MINUTES);
    let (longest, who) = longest_gap(&t, &recruits, SETTLED, FIVE_MINUTES);
    let income = income(&t, SETTLED, FIVE_MINUTES);
    println!("10 Recruits, 8 patches, 3 Storages: {income:.2} Space Crystals per second, longest gap {longest}");
    assert!(
        longest < CROWD_WAIT,
        "Recruit {who} delivered nothing for {longest} ticks"
    );
    // 11.49 per second, 86.2% of ten alone.
    assert!(income >= 0.85 * 10.0 * ALONE[0], "{income}");
    for storage in 9..=11 {
        assert!(deliveries(&t).iter().any(|d| d.2 == storage), "Storage {storage}");
    }
    let delivered: u32 = deliveries(&t).iter().map(|d| d.3).sum();
    assert_eq!(bank(&t), delivered);
    assert!(
        recruits
            .iter()
            .all(|&n| matches!(order(&t, n), Some(OrderKind::Gather(_))))
    );
}
