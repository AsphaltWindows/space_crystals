//! The guard on the accessors (`docs/architecture/object-model-state.md > Object model > Augmented stats`): a unit's
//! MaxHP, its speed and its weapon are read through those that apply its Augmentations (`Object::max_hp_with`,
//! `Object::movement` or `movement_ref`, `Object::max_speed`, `combat::weapons` or `cycling_weapon`), never past them. This
//! test scans the sim's and the client's code for the reads past them, outside the definitions (`defs/`), the accessors
//! (`augmentation/`) and the tests:
//! - `.max_hp()`: `Object::max_hp`, the MaxHP before the Augmentations (and `LastKnown::max_hp`, a record's);
//! - `.movement` that isn't a call: a `UnitDef`'s movement numbers, before them (not the ruleset's movement tunables,
//!   `rules().tuning.movement`);
//! - `weapon_of(`: a kind's weapon (`combat::weapon_of`), before them;
//! - `weapons_of(`: a kind's weapons (`combat::weapons_of`), before them.
//!
//! Each read the list below doesn't allow, with the reason it isn't a unit's augmented stat, fails it: a new read goes
//! through the accessor, or joins the list with its reason. Comments are left out; a file's tests are left out from
//! its `#[cfg(test)] mod tests {` on.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const MAX_HP: &str = ".max_hp()";
const MOVEMENT: &str = ".movement";
const WEAPON_OF: &str = "weapon_of(";
const WEAPONS_OF: &str = "weapons_of(";

/// The reads past the accessors that stay: file, pattern, how many, and why.
const ALLOWED: &[(&str, &str, usize, &str)] = &[
    (
        "crates/game/src/hud/info_panel.rs",
        MAX_HP,
        1,
        "a remembered structure's record (`LastKnown`)",
    ),
    (
        "crates/sim/src/combat.rs",
        WEAPON_OF,
        2,
        "the accessor's own: its definition; whether a kind has a weapon (`AttackCapability`)",
    ),
    (
        "crates/game/src/combat_effects/bomb_marks.rs",
        WEAPONS_OF,
        1,
        "whether a kind's weapons drop bombs (a fixed fall), which no Augmentation changes",
    ),
    (
        "crates/game/src/command_ui/interface/templates.rs",
        WEAPONS_OF,
        1,
        "whether a kind is armed, for its panel's attack commands",
    ),
    (
        "crates/game/src/command_ui/interface/templates/offers.rs",
        WEAPONS_OF,
        1,
        "whether one of a kind's weapons can target the ground (its AttackType), for Attack Ground",
    ),
    (
        "crates/game/src/command_ui/resolution.rs",
        WEAPONS_OF,
        1,
        "the domains a kind's weapons hit (their TargetDomains), which no Augmentation changes",
    ),
    (
        "crates/game/src/sprites.rs",
        MOVEMENT,
        1,
        "a kind's StridePattern, which no Augmentation changes, for a walk's sheet on the stride's clock when it loads",
    ),
    (
        "crates/sim/src/combat.rs",
        WEAPONS_OF,
        6,
        "the accessor's own: its definition, the weapons in hand and the first; a kind's weapon types (`base_is_free`), \
         and whether a kind keeps its weapons through a change (`AttackCapability`)",
    ),
    (
        "crates/sim/src/orders/resolution.rs",
        WEAPONS_OF,
        1,
        "the domains a kind's weapons hit (their TargetDomains), which no Augmentation changes",
    ),
    (
        "crates/sim/src/relay.rs",
        WEAPONS_OF,
        1,
        "whether a Prism's type has a weapon of its own",
    ),
    (
        "crates/sim/src/ruleset/check.rs",
        MOVEMENT,
        2,
        "a ruleset check of a kind's movement model (an acceleration effect's kinds, a stride's pattern): no stat",
    ),
    (
        "crates/sim/src/combat/occupants.rs",
        WEAPON_OF,
        1,
        "a stand-in's attack, which an occupant borrows and no Augmentation changes (`garrison.md`)",
    ),
    (
        "crates/sim/src/combat/phases.rs",
        MOVEMENT,
        1,
        "the TurnRate, which no Augmentation changes",
    ),
    (
        "crates/sim/src/orders/aim.rs",
        MOVEMENT,
        1,
        "the MinimumTurnRadius of a kind that can't turn in place, which no Augmentation changes",
    ),
    (
        "crates/sim/src/orders/engage.rs",
        MOVEMENT,
        1,
        "whether a kind can turn in place (its movement model) and its Deceleration, which no Augmentation changes",
    ),
    (
        "crates/sim/src/hp_restoration/repair.rs",
        MOVEMENT,
        1,
        "whether a kind is a vehicle: its movement model, a glider's or not",
    ),
    (
        "crates/sim/src/toggle.rs",
        MOVEMENT,
        1,
        "a toggle's speed ratio of its two forms' types (the Peacekeeper's shield)",
    ),
    (
        "crates/sim/src/sim/builds/shared.rs",
        MAX_HP,
        1,
        "a structure's, complete",
    ),
    (
        "crates/sim/src/sim/expansions.rs",
        MAX_HP,
        1,
        "an expansion's, a structure",
    ),
    ("crates/sim/src/sim/sites.rs", MAX_HP, 3, "a site's, a structure"),
    (
        "crates/sim/src/sim/transform.rs",
        MAX_HP,
        3,
        "a transformation's, between kinds that can't be augmented",
    ),
    ("crates/sim/src/sim/tunnels.rs", MAX_HP, 1, "a Tunnel's"),
    (
        "crates/sim/src/testing/invariants.rs",
        MOVEMENT,
        4,
        "the movement model and a stride's pattern and grain, which no Augmentation changes (it changes the cycle)",
    ),
    (
        "crates/sim/src/paths/serve.rs",
        MOVEMENT,
        1,
        "a kind's movement model, which no Augmentation changes",
    ),
    (
        "crates/sim/src/testing/invariants/reloads.rs",
        WEAPONS_OF,
        1,
        "R2's check of a kept reload: a weapon of a form the unit may be out of, which `combat::weapons` doesn't read, \
         and its type's Reload, the floor of its bound (the effects on it are read through `combat::weapons`)",
    ),
    (
        "crates/sim/src/testing/reach.rs",
        WEAPON_OF,
        1,
        "the tests' acquisition reach of a type (`testing::acquisition_reach`), from its def's weapon, before any unit's \
         Augmentations",
    ),
    (
        "crates/sim/src/vehicle_deploy.rs",
        MOVEMENT,
        1,
        "whether a type can move at all, by its def, a deployed vehicle's top speed of 0",
    ),
];

/// What the scan leaves out: the definitions, the accessors and the tests.
fn skipped(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("crates/sim/src/defs/")
        || path.starts_with("crates/sim/src/augmentation")
        || path.split('/').any(|part| part == "tests")
        || matches!(name, "tests.rs" | "testing.rs")
}

/// How many times `pattern` occurs in `code`: for [`MOVEMENT`], only as a whole name that isn't called, nor the
/// ruleset's movement tunables (`tuning.movement`).
fn count(code: &str, pattern: &str) -> usize {
    let after = |i: usize| code[i + pattern.len()..].chars().next();
    let whole = |i: usize| !after(i).is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '(');
    let tunables = |i: usize| code[..i].ends_with("tuning");
    code.match_indices(pattern)
        .filter(|&(i, _)| pattern != MOVEMENT || (whole(i) && !tunables(i)))
        .count()
}

/// Every `.rs` file under `dir`, relative to `root`, with `/` between the parts.
fn rust_files(root: &Path, dir: &str, files: &mut Vec<String>) {
    let entries = fs::read_dir(root.join(dir)).unwrap_or_else(|e| panic!("{dir}: {e}"));
    for entry in entries {
        let entry = entry.expect("a directory entry");
        let name = entry.file_name().into_string().expect("a UTF-8 name");
        let path = format!("{dir}/{name}");
        if entry.file_type().expect("a file type").is_dir() {
            rust_files(root, &path, files);
        } else if name.ends_with(".rs") {
            files.push(path);
        }
    }
}

#[test]
fn no_code_reads_a_unit_s_stats_past_the_accessors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["crates/sim/src", "crates/game/src"] {
        rust_files(&root, dir, &mut files);
    }
    let mut found = BTreeMap::new();
    for path in files.iter().filter(|path| !skipped(path)) {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let text = text.split("#[cfg(test)]\nmod tests {").next().unwrap_or("");
        for pattern in [MAX_HP, MOVEMENT, WEAPON_OF, WEAPONS_OF] {
            let code = text.lines().map(|line| line.split("//").next().unwrap_or(""));
            let n: usize = code.map(|line| count(line, pattern)).sum();
            if n > 0 {
                found.insert((path.clone(), pattern), n);
            }
        }
    }
    let allowed: BTreeMap<(String, &str), usize> = (ALLOWED.iter())
        .map(|&(path, pattern, n, _)| ((path.to_string(), pattern), n))
        .collect();
    let new: Vec<String> = (found.iter())
        .filter(|&(key, n)| allowed.get(key).is_none_or(|allowed| n > allowed))
        .map(|((path, pattern), n)| format!("{path}: {n} × `{pattern}`"))
        .collect();
    assert!(
        new.is_empty(),
        "reads past the accessors (`Object::max_hp_with`, `Object::movement`, `Object::max_speed`, \
         `combat::weapons`): read through them, or allow each read with its reason: {new:#?}"
    );
    let stale: Vec<&(String, &str)> = (allowed.iter())
        .filter(|&(key, n)| found.get(key) != Some(n))
        .map(|(key, _)| key)
        .collect();
    assert!(stale.is_empty(), "allowed reads gone: shorten the list: {stale:#?}");
}

/// The scan's own rules: a call of `Object::movement` isn't a read past it, nor is a longer name; comments don't count.
#[test]
fn the_scan_counts_reads_not_calls() {
    assert_eq!(count("unit.movement.max_speed()", MOVEMENT), 1);
    assert_eq!(count("(&unit.movement, x)", MOVEMENT), 1);
    assert_eq!(count("o.movement(research)", MOVEMENT), 0);
    assert_eq!(count("o.movement_of(x)", MOVEMENT), 0);
    assert_eq!(count("rules().tuning.movement.lean", MOVEMENT), 0);
    assert_eq!(count("a.max_hp() + b.max_hp()", MAX_HP), 2);
    assert_eq!(count("o.max_hp_with(research)", MAX_HP), 0);
    assert!(skipped("crates/sim/src/defs/cults/units/recruit.rs") && skipped("crates/sim/src/orders/tests.rs"));
    assert!(!skipped("crates/sim/src/testing/invariants.rs") && !skipped("crates/sim/src/movement.rs"));
}
