# Task M12-R3: Laser Weapons raises the Laser Battery's base damage, every surge in proportion, relayed hits with it

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5e533dfde74d53c6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Syndicate now researches Laser Weapons at the Optics Lab, three levels (`ResearchLine::LaserWeapons`; its techs in `crates/sim/src/defs/syndicate/research.rs`); the other laser weapons already carry their amounts. The Laser Battery's is different: the line raises its **base damage**, the damage of a normal surge (one with enough power), by 2 a level (18.6 to 20.6, 22.6, 24.6), and every other surge (an empty battery's, an Amplify's) is worked out from the base damage by the ^(2/3) rule, so it rises in proportion. A Prism armed by a relay deals the sum of the relaying Batteries' surges, so it carries their upgrades.

## The design (cite locations, never quote)
`factions/syndicate/units/laser_battery.md > Attack: constant beam with surges` (Base damage), its Placeholder stats (Base damage, Upgrades per level), `> Relay`; `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`; the change entry `/home/iv/dev/space_crystals/artifacts/designer/changes/0617-laser-battery-base-damage.md` (its Verification: with Laser Weapons 1, a full Battery's normal surge on a 0-armour target does about 20.6, an empty-battery surge about 13.0, Amplify from full about 95). Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## The map (line numbers on master, approximate)
- **The surge:** `crates/sim/src/surge.rs`: module docs (line 1-20), `damage(def, used)` (line 48: `constant × used^(2/3)` through `math::cbrt`), the surge a unit fires now (line 55 on). `SurgeDef { draw, constant }` in `crates/sim/src/defs/units/attack.rs` line 175. The Battery's: `crates/sim/src/defs/syndicate/units/laser_battery.rs` line 89 (`surge: Some(SURGE)`), both modes.
- **A weapon's upgrade:** `WeaponUpgrade { line, per_level }` (`AttackAttrs::upgrade`), read through `combat::weapons` with the owner's research levels: find how the other weapons get their amount, and give the surge the same, as its base damage.
- **The relay:** `crates/sim/src/relay.rs` (the armed Prism's damage: the relaying Batteries' surges summed).
- **The previous phase's notes** (M12-R2, which put every other unit's amounts on the lines): the Battery's weapon is the shared `LASER` const in `defs/syndicate/units/laser_battery.rs`, both forms; the places to look are the armed Prism's relay attack and the surge-attack check in `Ruleset::check`; `crates/sim/tests/syndicate_research/amounts.rs` asserts that the Battery's weapon has no line: update that assertion, and put your tests beside it.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The base damage:** the Battery's surge stated by its base damage (a normal surge's), its upgrade on the Laser Weapons line at +2 a level, and every surge's damage `base × (used ÷ draw)^(2/3)` with the owner's level in it. **An un-researched Battery deals bit-for-bit the damage it deals today** (scale today's result by the upgrade's ratio only when the line has a level, or an equivalent that keeps the bits): no golden may move.
2. **Tests** (beside `crates/sim/src/surge/tests.rs`, or in `crates/sim/tests/syndicate_research/` with `TestSim::grant_at`): with Laser Weapons 1, a full Battery's normal surge on a 0-armour target does about 20.6 (18.6 before), an empty-battery surge about 13.0, Amplify from full about 95; levels 2 and 3 about 22.6 and 24.6; a Prism armed by two researched Batteries deals the sum of their upgraded surges; the other player's Batteries, unresearched, deal as before.
3. **Docs:** where the surge is described in `docs/architecture/` (grep `surge` in `combat.md`): the base damage and the line. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name, and `cargo test -p sc_sim --lib surge`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-F1b** (Refract for the Assault Bike and the Shadebringer): `crates/sim/src/{refract.rs,defs/spells.rs,combat/phases.rs,combat/step.rs,vision/hidden.rs,sim/modes.rs,sim/cast_self.rs,ability_cooldown.rs}`, the network's entry, the two units' defs, the client's `commands/table.rs`.
- **M13-G**, being merged by the Director (the Cults' Gunworks research): `Tech`'s new variants at the end of `crates/sim/src/defs/research.rs`, `defs/cults/`, `combat/occupants.rs`, the client's snapshot and `docs/playtest/controls.md`.

## Commit
One commit, `M12-R3: Laser Weapons raises the Laser Battery's base damage, every surge in proportion`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **High-Density Batteries** (the capacity) and the relay's ranges: a later phase.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- where the base damage and its upgrade live, and how an un-researched surge keeps its bits;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
