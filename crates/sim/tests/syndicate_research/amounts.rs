//! Each Syndicate unit's and the Laser Turret's own amounts on the five research lines (each object's Upgrades per
//! level line in `factions/syndicate/units/*.md` and `factions/syndicate/structures/laser_turret.md`; the lines:
//! `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`,
//! `factions/syndicate/structures/chemical_plant.md > Research > Explosive Weapons`,
//! `factions/syndicate/structures/forge.md > Research`).

use sc_sim::{Armor, OrderKind, ResearchLine, Vec2};

use super::*;

const LASER: ResearchLine = ResearchLine::LaserWeapons;
const EXPLOSIVE: ResearchLine = ResearchLine::ExplosiveWeapons;
const SUITS: ResearchLine = ResearchLine::CombatSuits;
const CHASSIS: ResearchLine = ResearchLine::ArmoredChassis;
const FUSELAGES: ResearchLine = ResearchLine::HardenedFuselages;

type WeaponLine = Option<(ResearchLine, f32)>;
type ArmourLine = Option<(ResearchLine, Armor)>;

/// An object's weapon line and its amount a level (`None`: it follows none, or has no weapon of its own).
fn weapon(kind: ObjectKind) -> WeaponLine {
    let def = kind.def();
    let attack = match (&def.unit, &def.structure) {
        (Some(unit), _) => unit.attack.as_ref(),
        (_, Some(structure)) => structure.attack.as_ref(),
        _ => None,
    };
    attack
        .and_then(|attack| attack.upgrade)
        .map(|upgrade| (upgrade.line, upgrade.per_level))
}

/// An object's armour line and its amounts a level (`None`: it follows none).
fn armour(kind: ObjectKind) -> ArmourLine {
    kind.def()
        .armor_upgrade
        .map(|upgrade| (upgrade.line, upgrade.per_level))
}

fn plus(point: f32, full: f32) -> Armor {
    Armor { point, full }
}

#[test]
fn each_objects_own_line_and_amounts_are_as_its_design_has_them() {
    use ObjectKind as K;
    let rows: [(ObjectKind, WeaponLine, ArmourLine); 12] = [
        (K::Agent, None, Some((SUITS, plus(1.0, 1.0)))),
        (K::Guard, Some((LASER, 2.0)), Some((SUITS, plus(1.0, 1.0)))),
        (K::Grenadier, Some((EXPLOSIVE, 10.0)), Some((SUITS, plus(1.0, 1.0)))),
        (K::AssaultBike, Some((EXPLOSIVE, 12.0)), Some((CHASSIS, plus(1.0, 1.0)))),
        (K::Shadebringer, None, Some((CHASSIS, plus(1.0, 1.0)))),
        // The Laser Battery's on its base damage (`laser_battery.rs`, beside this file).
        (K::LaserBattery, Some((LASER, 2.0)), Some((CHASSIS, plus(1.0, 2.0)))),
        (
            K::LaserBatteryDeployed,
            Some((LASER, 2.0)),
            Some((CHASSIS, plus(1.0, 2.0))),
        ),
        (K::SubterraneanTransport, None, Some((CHASSIS, plus(1.0, 2.0)))),
        (K::Phantom, Some((LASER, 1.0)), Some((FUSELAGES, plus(1.0, 1.0)))),
        (K::Specter, Some((EXPLOSIVE, 40.0)), Some((FUSELAGES, plus(1.0, 2.0)))),
        (K::Prism, None, Some((FUSELAGES, plus(1.0, 1.0)))),
        (K::LaserTurret, Some((LASER, 2.0)), None),
    ];
    for (kind, weapon_line, armour_line) in rows {
        assert_eq!(weapon(kind), weapon_line, "{kind:?}'s weapon line");
        assert_eq!(armour(kind), armour_line, "{kind:?}'s armour line");
    }
}

/// A started game: the Tunnels only.
fn started() -> TestSim {
    game(&[], 3)
}

/// A debug spawn of `kind` for `owner` at `at` in the next tick, which runs: its id.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: SpawnAt) -> ObjectId {
    let now = t.sim().tick() + 1;
    let spawn = DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at,
        orientation: sc_sim::BuildingOrientation::default(),
    };
    t.at(now, owner, Command::Debug(spawn));
    t.run_until(now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

/// The armour every hit on `id` meets now, its research's included.
fn armor(t: &TestSim, id: ObjectId) -> Armor {
    t.sim().object(id).expect("the object").armor_with(t.sim().research())
}

/// The damage of each hit on `target` so far.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<f32> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == target => Some(damage),
            _ => None,
        })
        .collect()
}

/// The target of the damage tests: player 2's Field Engineer, without armour, on open ground.
fn victim(t: &mut TestSim) -> ObjectId {
    spawn(
        t,
        ObjectKind::FieldEngineer,
        P2,
        SpawnAt::Point(Vec2::new(1000.0, 300.0)),
    )
}

/// Player 1's `kind` 150 su west of `victim` (or at `at`, if given), ordered to attack it: runs until it has hit it
/// once more, within 400 ticks, and removes it: the damage of that hit.
fn next_hit(t: &mut TestSim, kind: ObjectKind, victim: ObjectId, at: Option<SpawnAt>) -> f32 {
    let seen = hits_on(t, victim).len();
    let pos = t.sim().object(victim).expect("the victim").pos;
    let at = at.unwrap_or(SpawnAt::Point(Vec2::new(pos.x - 150.0, pos.y)));
    let shooter = spawn(t, kind, P1, at);
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[shooter], OrderKind::Attack(victim), false);
    t.run_until(now);
    while hits_on(t, victim).len() == seen {
        assert!(t.sim().tick() < now + 400, "{kind:?} never hit {victim:?}");
        t.step();
    }
    let damage = hits_on(t, victim)[seen];
    let now = t.sim().tick() + 1;
    t.at(now, P1, Command::Debug(DebugCommand::Remove { id: shooter }));
    t.run_until(now);
    // Let what it launched land, so that the next call counts its own hit.
    t.run_until(now + 120);
    damage
}

/// A shot of `kind` on the victim before research and after `tech`: the two damages.
fn before_and_after(kind: ObjectKind, tech: Tech) -> (f32, f32) {
    let mut t = started();
    let target = victim(&mut t);
    assert_eq!(armor(&t, target), plus(0.0, 0.0), "a target without armour");
    let before = next_hit(&mut t, kind, target, None);
    grant(&mut t, tech);
    (before, next_hit(&mut t, kind, target, None))
}

#[test]
fn laser_weapons_1_raises_a_guards_shot_from_18_to_20() {
    assert_eq!(before_and_after(ObjectKind::Guard, Tech::LaserWeaponsL1), (18.0, 20.0));
}

/// A full Laser Battery's normal surge, its base damage, on a target without armour: 18.6 before research, its bits as
/// they were, and 2 more a level of Laser Weapons (`factions/syndicate/units/laser_battery.md > Placeholder stats`),
/// each Battery and victim fresh.
#[test]
fn laser_weapons_raises_a_laser_batterys_normal_surge_by_2_a_level() {
    let mut t = started();
    let mut dealt = Vec::new();
    for tech in [
        None,
        Some(Tech::LaserWeaponsL1),
        Some(Tech::LaserWeaponsL2),
        Some(Tech::LaserWeaponsL3),
    ] {
        if let Some(tech) = tech {
            grant(&mut t, tech);
        }
        let target = victim(&mut t);
        dealt.push(next_hit(&mut t, ObjectKind::LaserBattery, target, None));
        let now = t.sim().tick() + 1;
        t.at(now, P2, Command::Debug(DebugCommand::Remove { id: target }));
        t.run_until(now);
    }
    assert_eq!(dealt[0], 18.566_355, "without research, as it was");
    let shown: Vec<_> = dealt.iter().map(|damage| format!("{damage:.1}")).collect();
    assert_eq!(shown, ["18.6", "20.6", "22.6", "24.6"]);
}

#[test]
fn laser_weapons_1_raises_a_phantoms_shot_by_1() {
    let (before, after) = before_and_after(ObjectKind::Phantom, Tech::LaserWeaponsL1);
    assert_eq!(after - before, 1.0, "{before} then {after}");
}

#[test]
fn laser_weapons_1_raises_a_laser_turrets_shot_by_2() {
    // The Turret stands in the Tunnel T1's Tier 1 area (tile (10, 8)); its target three tiles south of it.
    let mut t = game(&[ObjectKind::LaserTurret], 3);
    // A pop-up turret fires by its own auto-targeting, which the game turned off.
    next(&mut t, Command::Debug(DebugCommand::SetAutoTargeting { on: true }));
    // A Prism, without armour and with 100 HP, which takes a few hits.
    let target = spawn(&mut t, ObjectKind::Prism, P2, SpawnAt::Point(Vec2::new(672.0, 736.0)));
    let hit = |t: &mut TestSim| {
        let seen = hits_on(t, target).len();
        let now = t.sim().tick();
        while hits_on(t, target).len() == seen {
            assert!(t.sim().tick() < now + 400, "the Turret never hit");
            t.step();
        }
        hits_on(t, target)[seen]
    };
    let before = hit(&mut t);
    grant(&mut t, Tech::LaserWeaponsL1);
    let after = hit(&mut t);
    assert_eq!(after - before, 2.0, "{before} then {after}");
}

#[test]
fn explosive_weapons_1_raises_a_grenadiers_grenade_to_110_in_total() {
    let (before, after) = before_and_after(ObjectKind::Grenadier, Tech::ExplosiveWeaponsL1);
    assert!(before > 0.0, "{before}");
    let ratio = after / before;
    assert!((ratio - 1.1).abs() < 0.01, "{before} then {after}: {ratio}");
}

#[test]
fn combat_suits_1_raises_a_guards_armour_to_2_and_2() {
    let mut t = started();
    let guard = spawn(&mut t, ObjectKind::Guard, P1, SpawnAt::Point(Vec2::new(1000.0, 300.0)));
    assert_eq!(armor(&t, guard), plus(1.0, 1.0));
    grant(&mut t, Tech::CombatSuitsL1);
    assert_eq!(armor(&t, guard), plus(2.0, 2.0));
}

#[test]
fn armored_chassis_1_raises_a_laser_batterys_armour_to_4_and_5_mobile_and_deployed() {
    let mut t = started();
    let at = |x| SpawnAt::Point(Vec2::new(x, 300.0));
    let mobile = spawn(&mut t, ObjectKind::LaserBattery, P1, at(1000.0));
    let deployed = spawn(&mut t, ObjectKind::LaserBatteryDeployed, P1, at(1300.0));
    assert_eq!(
        (armor(&t, mobile), armor(&t, deployed)),
        (plus(3.0, 3.0), plus(3.0, 3.0))
    );
    grant(&mut t, Tech::ArmoredChassisL1);
    assert_eq!(
        (armor(&t, mobile), armor(&t, deployed)),
        (plus(4.0, 5.0), plus(4.0, 5.0))
    );
}

#[test]
fn an_agents_pistol_deals_its_base_damage_at_laser_weapons_3_and_explosive_weapons_3() {
    let mut t = started();
    let target = victim(&mut t);
    let base = next_hit(&mut t, ObjectKind::Agent, target, None);
    assert_eq!(base, 5.0);
    for tech in [
        Tech::LaserWeaponsL1,
        Tech::LaserWeaponsL2,
        Tech::LaserWeaponsL3,
        Tech::ExplosiveWeaponsL1,
        Tech::ExplosiveWeaponsL2,
        Tech::ExplosiveWeaponsL3,
    ] {
        grant(&mut t, tech);
    }
    assert_eq!(next_hit(&mut t, ObjectKind::Agent, target, None), base);
}
