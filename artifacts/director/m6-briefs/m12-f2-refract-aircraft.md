# Task M12-F2: Refract for the Phantom and the Specter (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0c3169c23a0acd95/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Refract is built for the Assault Bike and the Shadebringer (the commit `29bb6237a`, `M12-F1: Refract ...`: `git show --stat 29bb6237a`, then the parts you need). The design gives it to the two Syndicate aircraft too, with the same rules, numbers (80 frames, cooldown 480) and gate (`Tech::Refract`): the **Phantom**, whose laser's Firing ends it, and the **Specter**, whose bomb drop ends it (the drop is its attack's Firing, so the bomb falls from a visible Specter). The Specter can't cast it while descending into or rising out of a Tier 3 Tunnel's air door. Entering the network ends any Refract (built in F1: `RefractEnd::Entered`), and cooldowns run on inside.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/units/phantom.md > Refract (ability)` and its Placeholder stats (At the air doors); `factions/syndicate/units/specter.md > Refract (ability)` and its Placeholder stats; `systems/mechanics/refract.md`; `systems/mechanics/aircraft_landing.md > Network base`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0636-refract-for-aircraft.md`. **An open question** (Q0263): whether the Phantom may cast it at the air doors. Build it as the docs say today: **only the Specter** is refused there.

## The map (on master)
- **Refract:** F1's commit is the model: the Assault Bike's `OnSelfDef` (`crates/sim/src/defs/syndicate/units/assault_bike.rs`), `crate::refract`, the self-cast gate (`crates/sim/src/sim/cast_self.rs`, `Sim::has_gate`), what ends it (`Volley::fired` in `combat/phases.rs`; `Sim::take_off_map`), its tests `crates/sim/tests/refract/{main,gate,network}.rs` (their helpers; `network.rs` sets a Tunnel's tier with `DebugCommand::SetTier`).
- **The aircraft:** `crates/sim/src/defs/syndicate/units/{phantom,specter}.rs` (the Specter's bomb is a DoublyDisjointed attack with a fall); the air doors: `crates/sim/src/sim/network/entries.rs` (an aircraft's descent, `UnitDef::air_door_ticks`, `network::uses_air_doors`), `crates/sim/src/mover.rs` (`Mover::rises`, the rise out of the exit door).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The defs:** Refract on both aircraft, as the Assault Bike's (the same numbers and gate).
2. **The Specter's refusal** at the air doors: the gate refuses its cast while it descends into an entry door or rises out of an exit door (a new `Reject` variant at the enum's end if none fits; say which you used).
3. **Tests** in `crates/sim/tests/refract/` (a new `aircraft.rs`), per the Verification: after the research a Phantom's Refract hides it from enemies; its first laser shot ends it at the Firing; a refracted Specter flying over an enemy anti-air unit (a deployed Laser Battery targets air only) is not attacked, becomes visible the moment it drops its bomb, and an enemy Prism reveals it within its detection range; the Specter's cast refused while it descends and while it rises, allowed once it flies; a refracted Phantom landing into a Tier 3 Tunnel comes out visible.
4. **Goldens:** none may move (no computer player researches Refract); if one does, find why and report it.
5. **Docs:** `docs/architecture/` where Refract's users are listed (`grep -rn Refract docs/architecture`): the aircraft and the Specter's refusal. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O4b** (the Chemical Plant's one-offs): `crates/sim/src/{patches/tank.rs,grenades.rs,buffs.rs,tech_effects.rs,sim.rs,sim/producers/research.rs,sim/phase.rs,sim/casts.rs,sim/throws.rs,combat/step.rs,ruleset/check.rs}`, `Effect` in `defs/research.rs`, `defs/syndicate/research.rs`, `crates/sim/tests/{sludge,sonic_grenade,emp_grenade}/`, the tank and grenade docs in `docs/architecture/`.
- **M13-W**, being merged by the Director (the Cults' Grease Pit research): `Tech`'s new variants at the end of `crates/sim/src/defs/research.rs`, `defs/cults/`, the client's `commands/table.rs` and `kinds/cults/`, the panels' snapshot and `docs/playtest/controls.md`.

## Commit
One commit, `M12-F2: Refract for the Phantom and the Specter`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The client** (D on the panels, the shimmer: a later phase), **the computer player**, the Prism (it has no Refract).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the defs and the refusal (its `Reject`);
- the tests (names), each with what it shows;
- anything found (a gap in the design, with its location);
- the checks (each, green or not).
