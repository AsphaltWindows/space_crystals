# Task M12-O4: the Chemical Plant's one-offs: Pressurized Tanks (the Shadebringer's tank) and Concussive Charges (both ability grenades' radius)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1a2034dfa7e5eca4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
**Pressurized Tanks** raises the Shadebringer's tank from 200 to 250: existing Shadebringers gain the capacity with the extra empty (it refills in the network with a Vault, as the tank does), new ones start at 250. **Concussive Charges** raises both ability grenades' blast radius (the Sonic Grenade's and the EMP Grenade's, not the Grenadier's normal grenade) from 64 to 96 su, a grenade using the radius in force when it bursts. Both techs, their costs and requirements (Pressurized Tanks a Vehicle Assembly and a Vault; Concussive Charges a Vault) and the Chemical Plant's panel are built already (`Tech::PressurizedTanks`, `Tech::ConcussiveCharges`); they do nothing yet. Two later phases raise a pool's capacity the same way: the Laser Battery's High-Density Batteries (its energy, +20) and the Cults' Fervor (the energy of the Disciple, the Prayer-mobile and the Shrine, a structure: 200 to 250). Build the capacity raise as one research effect that serves any object's pool, energy or tank, unit or structure, the existing objects' extra empty at completion, new ones as their pool starts.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/structures/chemical_plant.md > Research` (Pressurized Tanks, Concussive Charges); `factions/syndicate/units/shadebringer.md` (its tank, its toggles, Placeholder stats); `factions/syndicate/units/guard.md > EMP Grenade (ability)`, `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `core/tech_and_research.md > Research > Shared Rules`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0625-pressurized-tanks.md`, `0626-concussive-charges.md`.

## The map (on master)
- **The tank:** `TankDef { pool: PoolDef, toggles }` in `crates/sim/src/defs/units/tanks.rs`, the pools in `crates/sim/src/pool.rs`, the Vault's refill (`crates/sim/src/network/services.rs`), the Shadebringer's def `crates/sim/src/defs/syndicate/units/shadebringer.rs`.
- **The grenades:** `crates/sim/src/grenades.rs` (`burst`: its radius from the ability's def), the abilities' numbers in `defs/syndicate.rs` (`SyndicateRules`), `defs/syndicate/units/{guard,grenadier}.rs`.
- **Research effects:** `Effect` in `crates/sim/src/defs/research.rs`, read in `crates/sim/src/tech_effects.rs` (`Effect::Range` the model of a per-kind effect); the techs in `crates/sim/src/defs/syndicate/research.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **Pressurized Tanks:** the Shadebringer's tank capacity +50 for its researcher, the existing tanks' extra empty at completion, new Shadebringers full at 250 (if the tank starts full: check its PoolDef).
2. **Concussive Charges:** both ability grenades burst with a 96 su radius when their thrower's owner has completed it at the burst; the normal grenade unchanged.
3. **Tests** per the two entries' Verification: after Pressurized Tanks a refilled Shadebringer with one toggle on lays its trail 25 s before its tank empties (20 s before); an existing Shadebringer's tank reads 200 of 250 at completion and refills to 250 in the network with a Vault; after Concussive Charges a Sonic Grenade slows an infantry unit whose centre is 90 su from the burst (not before), an EMP Grenade disables a vehicle at 90 su; a grenade thrown before completion and bursting after uses 96.
4. **Goldens:** none may move (no computer player researches); if one does, find why and report it.
5. **Docs:** `docs/architecture/` where the tanks and the grenades are described: the two one-offs. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-W** (the Cults' Grease Pit research): `Tech`'s new variants at the end of `crates/sim/src/defs/research.rs` (keep your `Effect` changes apart from them), `defs/cults/`, `crates/sim/tests/cults_research/`, the client's `commands/table.rs`, `kinds/cults/`, the panels' snapshot and `docs/playtest/controls.md`.
- **M12-F1** (Refract), being merged by the Director: `crates/sim/src/{refract.rs,defs/spells.rs,combat/phases.rs,combat/step.rs,vision/hidden.rs,sim/modes.rs,sim/cast_self.rs,sim/network.rs,sim/phase.rs,ability_cooldown.rs}`, Refract's lines in the Assault Bike's and the Shadebringer's defs (keep to your own lines there), `docs/architecture/{combat,vision}.md`.
- **M12-R3** (the Laser Battery's base damage), being merged by the Director: `crates/sim/src/{surge.rs,relay.rs,ruleset/check.rs}`, `defs/syndicate/units/laser_battery.rs`, `docs/architecture/combat.md`.

## Commit
One commit, `M12-O4: Pressurized Tanks and Concussive Charges`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other buildings' one-offs** (other phases), the client.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- where each effect applies, and how running buffs or existing units take it;
- the tests (names), each with what it shows;
- any golden re-blessed, with its trace;
- the checks (each, green or not).
