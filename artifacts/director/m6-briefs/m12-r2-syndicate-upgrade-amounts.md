# Task M12-R2: each Syndicate unit's and the Laser Turret's own amounts on the five research lines

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a094cabdcbbffac4e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The previous phase (M12-R1) gave the Syndicate its research: five level lines (Laser Weapons at the Optics Lab, Explosive Weapons at the Chemical Plant, Combat Suits, Armored Chassis and Hardened Fuselages at the Forge), their levels queueable and completing, but changing no unit yet. Each unit's design doc lists what each line gives it per level (its **Upgrades per level** line, `core/tech_and_research.md > Research > Upgrade stats (every unit)`). This phase puts those amounts on the units, as the GDO's units have theirs.

## The design (cite locations, never quote)
Each object's own Upgrades per level line, in its Placeholder stats or its header (the design root is `/home/iv/dev/space_crystals/artifacts/designer/design/`):

| Object (`factions/syndicate/…`) | Weapon line, per level | Armour line, per level (PointArmor / FullArmor) |
|---|---|---|
| `units/agent.md` | none: its pistol gets no upgrade (`overview.md > Research`) | Combat Suits +1 / +1 |
| `units/guard.md` | Laser Weapons +2 Damage | Combat Suits +1 / +1 |
| `units/grenadier.md` (its grenade, total area Damage) | Explosive Weapons +10 | Combat Suits +1 / +1 |
| `units/assault_bike.md` (its mortar, total area Damage) | Explosive Weapons +12 | Armored Chassis +1 / +1 |
| `units/shadebringer.md` | none | Armored Chassis +1 / +1 |
| `units/laser_battery.md` (both modes) | **not in this phase** (its base damage is M12-R3's) | Armored Chassis +1 / +2 |
| `units/subterranean_transport.md` | none | Armored Chassis +1 / +2 |
| `units/phantom.md` | Laser Weapons +1 Damage | Hardened Fuselages +1 / +1 |
| `units/specter.md` (its bomb, total area Damage) | Explosive Weapons +40 | Hardened Fuselages +1 / +2 |
| `units/prism.md` | none | Hardened Fuselages +1 / +1 |
| `structures/laser_turret.md` | Laser Weapons +2 Damage | none (no structure has an armour line) |

Check each row against its doc's line as you write it; a difference goes in your report. The lines' buildings: `structures/optics_lab.md > Research > Laser Weapons`, `structures/chemical_plant.md > Research > Explosive Weapons`, `structures/forge.md > Research`. The Sonic and EMP Grenades do no damage and get nothing.

## The map
- **The lines:** `ResearchLine` in `crates/sim/src/defs/research.rs` (M12-R1's new variants at its end) and their techs in `crates/sim/src/defs/syndicate/research.rs`.
- **A weapon's upgrade:** `upgrade: Some(WeaponUpgrade { line, per_level })` in a unit's `AttackAttrs` (model: `crates/sim/src/defs/gdo/units/rocketman.rs` line 63). Area weapons add `per_level` to their total Damage: check how `combat::weapons` reads it for an area weapon.
- **Armour:** `ArmorUpgrade { line, per_level }` on `ObjectDef::armor_upgrade` (models: the GDO's `plating(point, full)` helper in `crates/sim/src/defs/gdo/units.rs`, and the per-aircraft amounts in `defs/gdo/units/{hornet,dragonfly}.rs`). A unit with two forms (the Laser Battery's mobile and deployed, the Prism's) needs it on each form its design says.
- **The objects:** `crates/sim/src/defs/syndicate/units/*.rs`, `crates/sim/src/defs/syndicate/structures/laser_turret.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. The weapon amounts, then the armour amounts, as the table gives them.
2. **Tests** in M12-R1's `crates/sim/tests/syndicate_research/` (a new `amounts.rs`), granting levels with `TestSim::grant_at(tick, player, tech)`:
   - a def test of every row above (each object's line and amounts, the Agent's weapon and the Laser Battery's weapon without one);
   - after Laser Weapons 1, a Guard's shot on a 0-armour target does 20 instead of 18; a Laser Turret's and a Phantom's likewise by their amounts;
   - after Explosive Weapons 1, a Grenadier's grenade deals 110 in total over its circle (a 36x36 infantry unit fully inside takes about 29 instead of about 26, before armour);
   - after Combat Suits 1, a Guard reads PointArmor 2, FullArmor 2; after Armored Chassis 1, a Laser Battery reads 4 / 5, mobile and deployed;
   - after Laser Weapons 3 and Explosive Weapons 3, an Agent's pistol shot deals its base damage.
3. **Docs:** `docs/architecture/combat.md`'s upgrade paragraph (grep `WeaponUpgrade`): the Syndicate's lines. Cite design locations; never quote them.

**Four tests fail on master** because the design renamed two Cults buildings, which the phase being merged renames in the code: `defs::cults::tests::the_construct_menus_follow_the_design`, `defs::cults::tests::the_cults_kinds_are_every_designed_one`, `design_citations::every_cited_design_path_exists`, `design_citations::copies::comments_quote_no_design_after_a_citation`. Don't fix them; list them in your report as failing for that reason.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate syndicate_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M12-E3** (the Guard's EMP Grenade, finishing): `crates/sim/src/grenades.rs`, `sim/throws.rs`, `sim/disabled.rs`, `defs/syndicate/units/guard.rs` (its EMP Grenade: keep to the Guard's attack and armour lines there), `crates/sim/tests/{sonic_grenade,emp_grenade}/`, `docs/architecture/combat.md` (its grenade paragraphs; yours is the upgrade paragraph) and `object-model-holding.md`. **M13-N**, being merged: the Cults' Chop Shop and Machine Shop renamed Junkyard and Grease Pit, names only.

## Commit
One commit, `M12-R2: the Syndicate's units' own amounts on the five research lines`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Laser Battery's weapon** (M12-R3), and any one-off's effect (later phases).
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** none may move (no computer player researches).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the amounts placed (any row that differed from its doc);
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
