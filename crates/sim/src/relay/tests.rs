use super::*;
use crate::defs::UnitDef;
use crate::ruleset::{RuleField, Ruleset};

fn unit(rules: &mut Ruleset, kind: ObjectKind) -> &mut UnitDef {
    rules.defs.get_mut(kind).unit.as_mut().unwrap()
}

/// X1: the relay parts' numbers apply live (a reach, a link range, the armed attack's Range); having either part is
/// structure, the Battery's and the Prism's as another type's.
#[test]
fn the_relay_parts_are_structure_and_their_numbers_live() {
    let builtin = Ruleset::builtin();
    let changed = |change: &dyn Fn(&mut Ruleset)| {
        let mut rules = Ruleset::builtin();
        change(&mut rules);
        builtin.structural_diff(&rules)
    };
    let change = |entry, field| Some(RuleField { entry, field });
    let deployed = ObjectKind::LaserBatteryDeployed;
    assert_eq!(
        changed(&|r| unit(r, deployed).relaying = Some(RelayingDef { reach: 3.0 })),
        None
    );
    assert_eq!(
        changed(&|r| {
            let relay = unit(r, ObjectKind::Prism).relay.as_mut().unwrap();
            relay.link_range = 2.0;
            relay.attack.range = 9.0;
        }),
        None,
        "its numbers"
    );
    assert_eq!(
        changed(&|r| unit(r, deployed).relaying = None),
        change("LaserBatteryDeployed", "relaying")
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Prism).relay = None),
        change("Prism", "relay")
    );
    assert_eq!(
        changed(&|r| unit(r, ObjectKind::Phantom).relaying = Some(RelayingDef { reach: 8.0 })),
        change("Phantom", "relaying")
    );
}

/// X2: the parts are in a ruleset's data, and read back from it.
#[test]
fn the_relay_parts_are_data() {
    let builtin = Ruleset::builtin();
    let mut json = serde_json::to_value(&builtin).unwrap();
    assert_eq!(json["defs"]["LaserBatteryDeployed"]["unit"]["relaying"]["reach"], 8.0);
    assert_eq!(json["defs"]["Prism"]["unit"]["relay"]["link_range"], 8.0);
    assert_eq!(json["defs"]["Prism"]["unit"]["relay"]["attack"]["range"], 6.0);
    json["defs"]["Prism"]["unit"]["relay"]["link_range"] = 5.0.into();
    let mut back: Ruleset = serde_json::from_value(json).unwrap();
    assert_eq!(builtin.structural_diff(&back), None);
    assert_eq!(unit(&mut back, ObjectKind::Prism).relay.unwrap().link_range, 5.0);
}

/// The search: a chain of links within range, one link too long breaking it, and the start's own reach.
#[test]
fn the_search_follows_links_within_range() {
    let node = |id, x: f32| Node {
        id: ObjectId(id),
        pos: Vec2::new(x, 0.0),
        link: gu(8.0),
    };
    let nodes = [node(1, 0.0), node(2, gu(8.0)), node(3, gu(16.0)), node(4, gu(24.5))];
    let reached = search(&nodes, std::iter::once(0));
    assert_eq!(
        reached,
        vec![Some(0), Some(0), Some(1), None],
        "8 GU links; 8.5 GU is too far"
    );
    let reached = search(&nodes, std::iter::once(3));
    assert_eq!(reached, vec![None, None, None, Some(3)]);
}
