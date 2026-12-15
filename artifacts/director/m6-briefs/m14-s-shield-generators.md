# Task M14-S: Shield Generators raise the Colonists' shield regeneration

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5ea8f438d0616a5f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Fusion Core's research line **Shield Generators** (three levels, the techs and the line done) raises **ShieldRegenRate**, 4 Shields a second for every object with Shields today, by a placeholder **+1 a second per level** (5, 6, 7), for **every object of the researching player that has Shields**: units and buildings, one bonus for all (only the Colonists' objects have Shields). MaxShields is unchanged. A Shield Regeneration Aura's bonus (the Shield Battery's Regeneration Field, the Carrier's aura) adds on top. Objects already on the map gain it when a level completes.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/fusion_core.md > Research` (its Shield Generators line); `systems/combat.md > ShieldRegenRate`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0660-colonists-upgrade-stats.md` (its Shield Generators line only).

## The map (on master)
- **The regeneration:** `crates/sim/src/shields.rs`: `regenerate` and `regenerate_by` (the base rate `rules().tuning.shields.shield_regen_per_tick`, 0.25 a tick, plus an aura's bonus), and `step`, called from `crates/sim/src/sim/phase.rs` (about line 297) without the players' research today. Its module docs end with a TODO naming this upgrade: replace it with what you build.
- **A player's line levels:** `Research::new(&players)` and its levels per owner (`crates/sim/src/augmentation/levels.rs`: `Research`, `LineLevels::level(line)`); the line is `ResearchLine::ShieldGenerators` (`crates/sim/src/defs/colonists/research.rs`).
- **The Director's choice of form:** the bonus per level is a tuning number beside the base rate (`rules().tuning.shields`: the struct that holds `shield_regen_per_tick`, its default and any check of it in the ruleset), 1 Shield a second per level, held per tick as the base rate is; an object's rate is the base + its owner's Shield Generators level × that bonus + an aura's bonus. A neutral object (a defeated player's) has no owner's research: the base rate (and an aura's, as today).
- **Tests to sit beside:** the Colonists' research tests, `crates/sim/tests/colonists_research/`; the shields tests (`grep -rln -E 'shield_regen|regenerat' crates/sim/tests | head`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The bonus**: the tuning number, `step` taking the players' research, the rate per object; its doc comments naming the design's locations; the TODO gone.
2. **Sim tests** per the Verification: after Shield Generators 2, an idle damaged Colonists building regenerates 6 Shields a second (5 after level 1, 7 after level 3); a unit too; one inside a Shield Battery's Regeneration Field gets the field's bonus on top; the other player's objects at 4; MaxShields unchanged.
3. **Goldens** (`cargo test -p sc_sim --test sim_golden`): none should move unless a computer player researches the line. If any moves, prove why before you re-bless: with a throwaway edit setting the bonus to 0, every golden must pass. Undo it by editing, then re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), naming each one's cause.
4. **The computer player:** say whether it researches Shield Generators; don't change it.
5. **Docs:** `docs/architecture/` where shields and research effects are described (`grep -rln -E 'shield_regen|ShieldRegenRate|shields::step' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-B1c**, writing game tests for the Cults' Blight Payload (`crates/sim/tests/cults_research/`) on a commit that adds a tick step of its own in `crates/sim/src/sim/phase.rs`: if you both touch that file, keep to your own lines (the Director merges).
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-S: Shield Generators raise shield regeneration`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **MaxShields**, **the auras' own bonus**, **the other Colonists lines** (Energy Weapons and the rest: done), **the one-offs**, **the panels**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the bonus (where it lives, how a rate is made); the tests (names), each with what it shows;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the docs; the checks (each, green or not).
